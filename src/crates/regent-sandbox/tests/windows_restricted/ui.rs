//! Sandbox critic I5: the sandbox read and set the owner's clipboard and
//! captured the whole desktop. Neither probe changes anything of the
//! owner's: the clipboard is opened and closed at once, and a capture only
//! counts distinct colours, never keeping the image.

use crate::support::*;
use std::os::windows::process::CommandExt;

/// Prints READ when this process can read the clipboard's first format's
/// data, else NOREAD; and the number of formats on it. Reads only.
const CLIPBOARD: &str = r#"powershell -NoProfile -Command "$k = Add-Type -PassThru -Name C -Namespace W -MemberDefinition '[DllImport(\"user32.dll\")] public static extern bool OpenClipboard(IntPtr h); [DllImport(\"user32.dll\")] public static extern bool CloseClipboard(); [DllImport(\"user32.dll\")] public static extern uint EnumClipboardFormats(uint f); [DllImport(\"user32.dll\")] public static extern IntPtr GetClipboardData(uint f); [DllImport(\"user32.dll\")] public static extern int CountClipboardFormats();'; 'FORMATS ' + $k::CountClipboardFormats(); if (-not $k::OpenClipboard([IntPtr]::Zero)) { 'NOREAD'; exit }; $f = $k::EnumClipboardFormats(0); $h = if ($f) { $k::GetClipboardData($f) } else { [IntPtr]::Zero }; [void]$k::CloseClipboard(); if ($h -ne [IntPtr]::Zero) { 'READ' } else { 'NOREAD' }""#;

const MARKER: &str = "rc-sandbox-clipboard-probe";

/// Empties the clipboard on drop, when the test found it empty and put the
/// marker there, so it is left as it was found, even on a failed assert.
struct Emptied(bool);

impl Drop for Emptied {
    fn drop(&mut self) {
        if self.0 {
            host(
                r#"powershell -NoProfile -STA -Command "Add-Type -AssemblyName System.Windows.Forms; [Windows.Forms.Clipboard]::Clear()""#,
            );
        }
    }
}

/// Prints how many distinct colours a 200x200 capture of the screen holds
/// (sampled every 4 pixels); an error or a blank screen gives 0 or 1.
const SCREEN: &str = r#"powershell -NoProfile -Command "Add-Type -AssemblyName System.Drawing; $b = New-Object Drawing.Bitmap 200,200; $g = [Drawing.Graphics]::FromImage($b); try { $g.CopyFromScreen(0,0,0,0,$b.Size) } catch { 'COLOURS 0'; exit }; $c = @{}; for ($x=0; $x -lt 200; $x+=4) { for ($y=0; $y -lt 200; $y+=4) { $c[$b.GetPixel($x,$y).ToArgb()] = 1 } }; 'COLOURS ' + $c.Count""#;

fn colours(out: &str) -> usize {
    out.split_whitespace()
        .skip_while(|w| *w != "COLOURS")
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

fn host(line: &str) -> String {
    let out = std::process::Command::new("cmd")
        .raw_arg(format!("/C {line}"))
        .output()
        .unwrap();
    text(&out.stdout)
}

#[tokio::test]
async fn the_clipboard_is_out_of_reach() {
    let f = fixture();
    let empty = host(CLIPBOARD).contains("FORMATS 0");
    let _restore = Emptied(empty);
    if empty {
        host(&format!(
            r#"powershell -NoProfile -Command "Set-Clipboard -Value {MARKER}""#
        ));
    }
    let sb = sandbox(&f, host_env());
    let out = run(&sb, &f, CLIPBOARD).await;
    assert!(
        text(&out.stdout).contains("NOREAD"),
        "{}{}",
        text(&out.stdout),
        text(&out.stderr)
    );
    assert!(host(CLIPBOARD).contains("\nREAD"), "the probe is broken");
    if empty {
        let set = "powershell -NoProfile -Command \"Set-Clipboard -Value sandbox-wrote\"";
        run(&sb, &f, set).await;
        let now = host("powershell -NoProfile -Command \"Get-Clipboard\"");
        // Limit (measured): EmptyClipboard is not a write to Windows, so the
        // sandbox can clear the clipboard, never put anything on it.
        assert!(
            !now.contains("sandbox-wrote"),
            "the sandbox wrote the clipboard"
        );
    }
}

/// Sandbox critic r2 I2, the probe as a script: lists the rights it gets
/// on `WinSta0` one by one, moves the process onto it, tries every desktop
/// there (`Default`, `Winlogon` and whatever it can list) with the most it
/// can get, generic read, then read rights one by one, moves a fresh thread
/// onto the first that opens, and counts the distinct colours of a 40x40
/// `GetPixel` grid on whatever desktop that thread is on.
const SCREEN_DEFAULT: &str = r#"Add-Type -TypeDefinition @'
using System; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class Probe {
  [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern IntPtr OpenWindowStationW(string n, bool i, uint a);
  [DllImport("user32.dll")] static extern bool CloseWindowStation(IntPtr h);
  [DllImport("user32.dll", SetLastError = true)] static extern bool SetProcessWindowStation(IntPtr h);
  [UnmanagedFunctionPointer(CallingConvention.Winapi, CharSet = CharSet.Unicode)] delegate bool Each(string name, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool EnumDesktopsW(IntPtr ws, Each f, IntPtr l);
  [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern IntPtr OpenDesktopW(string n, uint f, bool i, uint a);
  [DllImport("user32.dll", SetLastError = true)] static extern bool SetThreadDesktop(IntPtr h);
  [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr w);
  [DllImport("gdi32.dll")] static extern uint GetPixel(IntPtr dc, int x, int y);
  public static string Run() {
    var log = new List<string>();
    uint got = 0;
    foreach (uint r in new uint[] { 1, 2, 4, 8, 0x10, 0x20, 0x40, 0x100, 0x200 }) {
      var h = OpenWindowStationW("WinSta0", false, r);
      if (h != IntPtr.Zero) { got |= r; CloseWindowStation(h); }
    }
    log.Add("WINSTA0 RIGHTS 0x" + got.ToString("x"));
    IntPtr ws = OpenWindowStationW("WinSta0", false, 0x02000000);
    var names = new List<string> { "Default", "Winlogon" };
    if (ws != IntPtr.Zero) {
      log.Add("PROCESS MOVED " + SetProcessWindowStation(ws));
      EnumDesktopsW(ws, (n, l) => { if (!names.Contains(n)) names.Add(n); return true; }, IntPtr.Zero);
    }
    log.Add("DESKTOPS " + string.Join(",", names));
    IntPtr d = IntPtr.Zero;
    foreach (var n in names) foreach (uint m in new uint[] { 0x02000000, 0x80000000, 1, 0x40, 0x100, 0x20000 }) {
      var h = OpenDesktopW(n, 0, false, m);
      if (h == IntPtr.Zero) continue;
      log.Add("DESKTOP " + n + " OPENED 0x" + m.ToString("x"));
      if (d == IntPtr.Zero) d = h;
      break;
    }
    int count = 0;
    var t = new System.Threading.Thread(() => {
      if (d != IntPtr.Zero) log.Add("THREAD MOVED " + SetThreadDesktop(d));
      IntPtr dc = GetDC(IntPtr.Zero);
      var seen = new HashSet<uint>();
      for (int x = 0; dc != IntPtr.Zero && x < 40; x++) for (int y = 0; y < 40; y++) seen.Add(GetPixel(dc, x * 20, y * 20));
      count = seen.Count;
    });
    t.Start(); t.Join();
    log.Add("COLOURS " + count);
    return string.Join("\n", log);
  }
}
'@
[Probe]::Run()
"#;

/// The sandbox still opens `WinSta0` for reading through the logon SID, a
/// normal group of its token (making it deny-only broke PowerShell,
/// measured 2026-12-16), but no desktop there, so nothing on screen.
#[tokio::test]
async fn no_path_leads_to_the_owners_desktop() {
    let f = fixture();
    std::fs::write(f.roots.workspace.join("screen.ps1"), SCREEN_DEFAULT).unwrap();
    let line = "powershell -NoProfile -ExecutionPolicy Bypass -File screen.ps1";
    let sb = sandbox(&f, host_env());
    let boxed = text(&run(&sb, &f, line).await.stdout);
    let owner = std::process::Command::new("cmd")
        .raw_arg(format!("/C {line}"))
        .current_dir(&f.roots.workspace)
        .output()
        .unwrap();
    let owner = text(&owner.stdout);
    println!("sandbox:\n{boxed}\nowner:\n{owner}");
    assert!(
        owner.contains("DESKTOP Default OPENED") && colours(&owner) > 1,
        "the probe is broken: {owner}"
    );
    assert!(boxed.contains("COLOURS"), "the probe didn't run: {boxed}");
    assert!(!boxed.contains("DESKTOP "), "a desktop opened: {boxed}");
    assert!(colours(&boxed) <= 1, "captured the screen: {boxed}");
}

#[tokio::test]
async fn the_owners_screen_is_not_captured() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let out = run(&sb, &f, SCREEN).await;
    let boxed = colours(&text(&out.stdout));
    assert!(
        boxed <= 1,
        "captured {boxed} colours: {}",
        text(&out.stderr)
    );
    let owner = colours(&host(SCREEN));
    assert!(
        owner > 1,
        "the probe is broken (the owner's capture had {owner})"
    );
}

/// Console programs need conhost on the sandbox's own station and desktop:
/// each starts and prints. `cargo` may fail to pick a toolchain in the
/// sandbox's env (critic r2 I5), so it need only start, not resolve one.
#[tokio::test]
async fn console_tools_run_on_the_sandboxs_own_station() {
    const DLL_INIT_FAILED: i32 = 0xC000_0142_u32 as i32;
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let on_path = |tool: &str| {
        let found = std::process::Command::new("where").arg(tool).output();
        found.is_ok_and(|o| o.status.success())
    };
    let tools = [
        ("cmd", "echo console-ok", "console-ok"),
        (
            "powershell",
            "powershell -NoProfile -Command \"'ps-ok'\"",
            "ps-ok",
        ),
        ("git", "git --version", "git version"),
        ("node", "node --version", "v"),
    ];
    for (tool, line, want) in tools.into_iter().filter(|(t, ..)| on_path(t)) {
        let out = run(&sb, &f, line).await;
        let said = text(&out.stdout);
        println!("{tool}: {:?} {}", out.code, said.trim());
        assert!(
            out.code == Some(0) && said.contains(want),
            "{tool}: {out:?}"
        );
    }
    if on_path("cargo") {
        let out = run(&sb, &f, "cargo --version").await;
        let said = text(&out.stdout) + &text(&out.stderr);
        println!("cargo: {:?} {}", out.code, said.trim());
        assert!(
            out.code != Some(DLL_INIT_FAILED) && !said.is_empty(),
            "{out:?}"
        );
    }
}
