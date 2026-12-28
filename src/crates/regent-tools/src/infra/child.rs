//! What every program this crate starts gets, whatever starts it: none of
//! Regent's keys (`regent_kernel::child_env`), and no console window flashing
//! up on Windows. `CREATE_NO_WINDOW` hides only the CONSOLE window: pipes
//! still work, and a GUI window the child opens (explorer, a browser) shows.

use regent_kernel::child_env::without_keys;

/// Apply before spawning. Returns the command for chaining.
pub(crate) fn prep_std(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    without_keys(cmd)
}

/// [`prep_std`] for a tokio command.
pub(crate) fn prep_tokio(cmd: &mut tokio::process::Command) -> &mut tokio::process::Command {
    prep_std(cmd.as_std_mut());
    cmd
}
