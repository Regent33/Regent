//! The staged install / uninstall runners. Each stage marks itself running →
//! done, and a failure marks that stage failed before bubbling up, so the UI
//! always shows *where* it stopped.

use super::ipc::{log, stage, InstallOptions};
use super::{install, uninstall, wire};
use std::path::{Path, PathBuf};
use tauri::AppHandle;

pub(crate) async fn run_stages(app: &AppHandle, options: &InstallOptions) -> Result<(), String> {
    log(
        app,
        format!(
            "target={} · add_to_path={} · desktop_shortcut={}",
            options.install_dir, options.add_to_path, options.desktop_shortcut
        ),
    );

    // Asked before the last stage writes the new folder down.
    let old = moves_from(&options.install_dir);

    stage(app, "core", "running");
    install::core(app, options, old.clone())
        .await
        .inspect_err(|_| {
            stage(app, "core", "failed");
        })?;
    stage(app, "core", "done");

    stage(app, "app", "running");
    install::app_files(app, options).await.inspect_err(|_| {
        stage(app, "app", "failed");
    })?;
    stage(app, "app", "done");

    stage(app, "wire", "running");
    wire::run(app, options).inspect_err(|_| {
        stage(app, "wire", "failed");
    })?;
    #[cfg(windows)]
    if let Some(old) = old {
        crate::place::moved(app, &old, Path::new(&options.install_dir));
    }
    stage(app, "wire", "done");
    #[cfg(windows)]
    crate::running::once(Path::new(&options.install_dir));

    Ok(())
}

/// The folder that Regent is in so far, when it isn't the one he goes to.
fn moves_from(dir: &str) -> Option<PathBuf> {
    let plain = |dir: &Path| {
        let dir = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
        PathBuf::from(dir.to_string_lossy().to_lowercase())
    };
    let old = PathBuf::from(super::flow::installed_dir()?);
    // One inside the other is no move: what is left there would be the new one.
    let (from, to) = (plain(&old), plain(Path::new(dir)));
    (!to.starts_with(&from) && !from.starts_with(&to)).then_some(old)
}

pub(crate) async fn run_uninstall_stages(app: &AppHandle) -> Result<(), String> {
    let dir = uninstall::install_dir()?;
    log(app, format!("removing {}", dir.display()));
    log(app, "your ~/.regent data will be left untouched".into());

    stage(app, "app", "running");
    uninstall::stop_processes(app, &dir)
        .and_then(|()| uninstall::remove_dir(app, &dir, "app"))
        .inspect_err(|_| stage(app, "app", "failed"))?;
    stage(app, "app", "done");

    stage(app, "core", "running");
    uninstall::remove_dir(app, &dir, "bin").inspect_err(|_| stage(app, "core", "failed"))?;
    stage(app, "core", "done");

    // Last: unwire, then schedule the directory (including this .exe) to go.
    stage(app, "wire", "running");
    uninstall::unwire(app, &dir)
        .and_then(|()| uninstall::schedule_self_delete(app, &dir))
        .inspect_err(|_| stage(app, "wire", "failed"))?;
    stage(app, "wire", "done");

    Ok(())
}
