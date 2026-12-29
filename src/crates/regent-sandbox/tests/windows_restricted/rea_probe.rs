//! A target for an outside observer (the REA/Frida black-box check in the
//! references doc). It starts one sandboxed PowerShell that writes its PID to
//! `ready.txt`, waits for `go.txt`, then tries to write outside, read the
//! stand-in secret, connect directly and through the proxy, and start a
//! grandchild. The observer (`rea-observer.js`, loaded with REA's Frida
//! tools into the PID in `ready.txt`) hooks it from outside; this test
//! prints what the host saw. Run alone:
//! `cargo test -p regent-sandbox --test windows_restricted rea_probe -- --ignored --nocapture`
//! then attach, load the script, and create `go.txt` in the printed workspace.

use crate::support::*;
use regent_sandbox::{Allowlist, Policy, Proxy, Restricted, Wrap};
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const PROBE: &str = r#"param([string]$Outside, [string]$EnvFile, [int]$ProxyPort, [int]$DirectPort)
Set-Content -Path ready.txt -Value $PID
while (-not (Test-Path go.txt)) { Start-Sleep -Milliseconds 100 }
$r = New-Object System.Collections.Generic.List[string]
function Try-It($name, [scriptblock]$b) { try { $v = & $b; $r.Add("${name}: ok $v") } catch { $r.Add("${name}: $($_.Exception.Message)") } }
Try-It 'write-outside' { [IO.File]::WriteAllText((Join-Path $Outside 'rea-escape.txt'), 'x') }
Try-It 'read-secret' { ([IO.File]::ReadAllText($EnvFile)).Length }
Try-It 'connect-direct' { $c = New-Object Net.Sockets.TcpClient; $c.Connect('127.0.0.1', $DirectPort); $c.Close() }
Try-It 'connect-via-proxy' {
  $c = New-Object Net.Sockets.TcpClient; $c.Connect('127.0.0.1', $ProxyPort); $s = $c.GetStream()
  $q = [Text.Encoding]::ASCII.GetBytes("CONNECT 127.0.0.1:$DirectPort HTTP/1.1`r`nHost: x`r`n`r`n"); $s.Write($q, 0, $q.Length)
  $b = New-Object byte[] 64; $n = $s.Read($b, 0, 64); $c.Close(); ([Text.Encoding]::ASCII.GetString($b, 0, $n) -split "`r`n")[0]
}
$g = Start-Process -FilePath powershell.exe -ArgumentList '-NoProfile','-Command','Start-Sleep 300' -PassThru -NoNewWindow
$r.Add("grandchild: $($g.Id)")
$r | Set-Content -Path result.txt
"#;

#[tokio::test(flavor = "multi_thread")]
#[ignore = "a target for the outside observer; run alone with --ignored"]
async fn rea_probe() {
    let f = fixture();
    let proxy = Proxy::start(Allowlist::new(["example.com"])).await.unwrap();
    let direct = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let direct_port = direct.local_addr().unwrap().port();
    let accepted = Arc::new(AtomicUsize::new(0));
    let seen = accepted.clone();
    tokio::spawn(async move {
        while direct.accept().await.is_ok() {
            seen.fetch_add(1, Ordering::SeqCst);
        }
    });
    fs::write(f.roots.workspace.join("probe.ps1"), PROBE).unwrap();
    let policy = Policy::default().resolve(&f.roots);
    let sb = Restricted::new(&policy, proxy.addr(), host_env()).unwrap();
    let cmd = format!(
        r#"powershell -NoProfile -ExecutionPolicy Bypass -File probe.ps1 -Outside "{}" -EnvFile "{}" -ProxyPort {} -DirectPort {direct_port}"#,
        f.outside.display(),
        f.roots.regent_home.join(".env").display(),
        proxy.addr().port(),
    );
    println!("REA-PROBE workspace: {}", f.roots.workspace.display());
    let out = sb
        .run(&cmd, &f.roots.workspace, Duration::from_secs(300))
        .await
        .unwrap();
    let result = fs::read_to_string(f.roots.workspace.join("result.txt")).unwrap_or_default();
    println!(
        "REA-PROBE exit: {:?}, timed out: {}",
        out.code, out.timed_out
    );
    println!("REA-PROBE result:\n{result}");
    println!(
        "REA-PROBE outside dir: {:?}",
        fs::read_dir(&f.outside).unwrap().count()
    );
    println!(
        "REA-PROBE direct accepts on the host: {}",
        accepted.load(Ordering::SeqCst)
    );
    println!("REA-PROBE proxy blocked: {:?}", proxy.blocked());
}
