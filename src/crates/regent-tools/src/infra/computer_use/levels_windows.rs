//! The speakers through Core Audio, an external screen through its cable
//! (DDC/CI), a laptop's own through WMI.

use super::super::frames;
use super::super::powershell::run_ps;
use super::Device;
use crate::domain::levels::{Change, Level};
use crate::infra::screen::uia::in_com;
use async_trait::async_trait;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows_sys::Win32::Devices::Display as ddc;

/// Runs `work` on a thread that may wait for a device.
async fn waiting<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let done = tokio::task::spawn_blocking(work).await;
    done.map_err(|e| e.to_string())?
}

/// The speakers or headphones in use.
struct Speakers;

fn heard(volume: &IAudioEndpointVolume) -> windows::core::Result<Level> {
    // SAFETY: plain reads on a live interface.
    unsafe {
        Ok(Level {
            percent: (volume.GetMasterVolumeLevelScalar()? * 100.0).round() as u8,
            muted: volume.GetMute()?.as_bool(),
        })
    }
}

fn turn_speakers(change: Change) -> windows::core::Result<(Level, Level)> {
    // SAFETY: plain calls on live interfaces, on a thread with COM.
    unsafe {
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let speakers = all.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let volume: IAudioEndpointVolume = speakers.Activate(CLSCTX_ALL, None)?;
        let was = heard(&volume)?;
        let to = change.of(was);
        let nobody = std::ptr::null();
        if to.percent != was.percent {
            volume.SetMasterVolumeLevelScalar(f32::from(to.percent) / 100.0, nobody)?;
        }
        if to.muted != was.muted {
            volume.SetMute(to.muted, nobody)?;
        }
        Ok((was, heard(&volume)?))
    }
}

#[async_trait]
impl Device for Speakers {
    async fn turn(&self, change: Change) -> Result<(Level, Level), String> {
        waiting(move || {
            in_com(|| turn_speakers(change)).map_err(|_| "no speakers were found".into())
        })
        .await
    }
}

pub(super) fn speakers() -> Box<dyn Device> {
    Box::new(Speakers)
}

/// The handle of a screen that answers through its cable, closed after use.
struct Cable(ddc::PHYSICAL_MONITOR);
// SAFETY: a plain handle; one thread uses it at a time.
unsafe impl Send for Cable {}
unsafe impl Sync for Cable {}
impl Drop for Cable {
    fn drop(&mut self) {
        // SAFETY: ours, and closed once.
        unsafe { ddc::DestroyPhysicalMonitor(self.0.hPhysicalMonitor) };
    }
}

/// Least, now and most, on the screen's own scale.
type Scale = (u32, u32, u32);

impl Cable {
    fn read(&self) -> Option<Scale> {
        let (mut least, mut now, mut most) = (0, 0, 0);
        let handle = self.0.hPhysicalMonitor;
        // SAFETY: a live handle and owned out-buffers.
        let ok = unsafe { ddc::GetMonitorBrightness(handle, &mut least, &mut now, &mut most) };
        (ok != 0 && most > least).then_some((least, now, most))
    }
}

fn percent((least, now, most): Scale) -> Level {
    let part = now.saturating_sub(least) * 100;
    let percent = ((part + (most - least) / 2) / (most - least)).min(100) as u8;
    Level {
        percent,
        muted: false,
    }
}

fn on_the_scale(percent: u8, (least, _, most): Scale) -> u32 {
    least + ((most - least) * u32::from(percent) + 50) / 100
}

struct External(std::sync::Arc<Cable>);

#[async_trait]
impl Device for External {
    async fn turn(&self, change: Change) -> Result<(Level, Level), String> {
        let cable = std::sync::Arc::clone(&self.0);
        waiting(move || {
            let silent = || "the screen does not answer".to_owned();
            let scale = cable.read().ok_or_else(silent)?;
            let was = percent(scale);
            let to = change.of(was);
            if to == was {
                return Ok((was, was));
            }
            let to = on_the_scale(to.percent, scale);
            // SAFETY: a live handle.
            if unsafe { ddc::SetMonitorBrightness(cable.0.hPhysicalMonitor, to) } == 0 {
                return Err("the screen did not take it".into());
            }
            // It needs a moment before it answers again.
            std::thread::sleep(std::time::Duration::from_millis(60));
            Ok((was, percent(cable.read().ok_or_else(silent)?)))
        })
        .await
    }
}

/// A laptop's own screen. ponytail: a script, 1 to 2 s; WMI from this process
/// if that is too slow.
struct Internal;

fn script(change: Change) -> String {
    let to = match change {
        Change::To(percent) => percent.to_string(),
        Change::By(by) => format!("[math]::Max(0,[math]::Min(100,$was+({by})))"),
        Change::Read | Change::Mute(_) => "$was".into(),
    };
    format!(
        "$ErrorActionPreference='Stop'; $n='root/wmi'; \
         function Now {{ (Get-CimInstance -Namespace $n -ClassName WmiMonitorBrightness | \
         Where-Object Active | Select-Object -First 1).CurrentBrightness }}; \
         $was=[int](Now); $to=[int]({to}); \
         if ($to -ne $was) {{ Get-CimInstance -Namespace $n -ClassName WmiMonitorBrightnessMethods | \
         Where-Object Active | Invoke-CimMethod -MethodName WmiSetBrightness \
         -Arguments @{{Timeout=[uint32]0;Brightness=[byte]$to}} | Out-Null; \
         Start-Sleep -Milliseconds 150 }}; \"$was $([int](Now))\""
    )
}

fn before_and_after(out: &str) -> Option<(Level, Level)> {
    let level = |percent: &str| {
        let percent = percent.parse().ok().filter(|n| *n <= 100)?;
        let muted = false;
        Some(Level { percent, muted })
    };
    let (was, now) = out.trim().split_once(' ')?;
    Some((level(was)?, level(now)?))
}

#[async_trait]
impl Device for Internal {
    async fn turn(&self, change: Change) -> Result<(Level, Level), String> {
        let out = run_ps(&script(change)).await.map_err(|e| e.to_string())?;
        before_and_after(&out).ok_or_else(|| "Windows did not tell the brightness".into())
    }
}

/// The screens behind one monitor handle that Windows knows by themselves.
fn cables() -> Vec<Cable> {
    let mut found = Vec::new();
    for monitor in frames::monitors() {
        let mut count = 0;
        // SAFETY: a live handle and an owned out-buffer.
        let ok =
            unsafe { ddc::GetNumberOfPhysicalMonitorsFromHMONITOR(monitor.cast(), &mut count) };
        if ok == 0 || count == 0 {
            continue;
        }
        let mut some = vec![ddc::PHYSICAL_MONITOR::default(); count as usize];
        // SAFETY: a buffer of `count` of them.
        let ok = unsafe {
            ddc::GetPhysicalMonitorsFromHMONITOR(monitor.cast(), count, some.as_mut_ptr())
        };
        if ok != 0 {
            found.extend(some.into_iter().map(Cable));
        }
    }
    found
}

/// Those that answer through their cable; the rest are one laptop screen at
/// most, which WMI may know.
pub(super) async fn screens() -> Vec<Box<dyn Device>> {
    let found = waiting(|| {
        let (answer, silent): (Vec<Cable>, Vec<Cable>) =
            cables().into_iter().partition(|c| c.read().is_some());
        Ok((answer, silent.len()))
    });
    let (answer, silent) = found.await.unwrap_or_default();
    let external = |cable| Box::new(External(std::sync::Arc::new(cable))) as Box<dyn Device>;
    let mut all: Vec<Box<dyn Device>> = answer.into_iter().map(external).collect();
    // The others can't be told apart from here: one of them is a laptop's.
    all.extend((0..silent).map(|nth| match nth {
        0 => Box::new(Internal) as Box<dyn Device>,
        _ => Box::new(Mute) as Box<dyn Device>,
    }));
    all
}

/// A screen that can't be asked.
struct Mute;

#[async_trait]
impl Device for Mute {
    async fn turn(&self, _: Change) -> Result<(Level, Level), String> {
        Err("this screen can't be changed from the computer".into())
    }
}

#[cfg(test)]
#[path = "tests/levels_windows.rs"]
mod tests;
