pub mod env;
#[cfg(any(unix, test))]
mod git_home;
pub mod linux;
pub mod macos;
mod nested;
mod output;
mod own_git;
#[cfg(unix)]
mod posix;
pub mod proxy;
pub mod windows;
