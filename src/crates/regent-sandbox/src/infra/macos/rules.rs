//! The rules of a Seatbelt profile that are the same for every command. Split
//! from `profile.rs` (file-size rule).

/// The rules every command needs: start programs, look itself up, share memory,
/// make a socket and be a server (where it may connect is `network-outbound`'s
/// to say), ask the user database (`getpwuid`), and use the plain devices. Not
/// the Keychain (`securityd`), not the pasteboard.
///
/// - `sysctl-read` names what is open. `kern.procargs2` tells what any program of
///   this user was started with, the engine with its keys included, and a rule
///   for all but that name let it through (GitHub's Mac, 2027-01-02). The names
///   are those of Codex and sandbox-runtime, by their families.
/// - A server on every address can be reached from the same network, like one
///   that the person starts: macOS takes each address of its own for `localhost`.
/// - `dirhelper` and `opendirectoryd.membership` stay closed: with them, `mktemp`
///   makes its folder in the person's own temp folder, and that isn't writable.
/// - `FSEvents` stays closed: it tells the names of all files that change or
///   changed lately on this computer, also in the closed folders (the websites
///   a browser keeps something for).
pub(super) const BASE: &str = r#"(version 1)
(deny default)
(allow process-exec process-fork)
(allow signal (target same-sandbox))
(allow process-info* (target same-sandbox))
(allow sysctl-read
  (sysctl-name-prefix "hw.") (sysctl-name-prefix "machdep.") (sysctl-name-prefix "vm.")
  (sysctl-name-prefix "net.routetable.") (sysctl-name-prefix "net.inet.ip.")
  (sysctl-name-prefix "sysctl.") (sysctl-name "security.mac.lockdown_mode_state")
  (sysctl-name-prefix "kern.os") (sysctl-name-prefix "kern.max") (sysctl-name-prefix "kern.boot")
  (sysctl-name-prefix "kern.ipc.") (sysctl-name-prefix "kern.sysv.") (sysctl-name-prefix "kern.posix.")
  (sysctl-name-prefix "kern.num") (sysctl-name-prefix "kern.proc.") (sysctl-name-prefix "kern.usrstack")
  (sysctl-name-prefix "kern.tcsm_") (sysctl-name "kern.argmax") (sysctl-name "kern.hostname")
  (sysctl-name "kern.ngroups") (sysctl-name "kern.secure_kernel") (sysctl-name "kern.version")
  (sysctl-name "kern.willshutdown") (sysctl-name "kern.clockrate"))
(allow user-preference-read)
(allow ipc-posix-sem ipc-posix-shm*)
(allow pseudo-tty)
(allow system-socket)
(allow network-bind (local ip "*:*"))
(allow network-inbound (local ip "localhost:*"))
(allow mach-lookup (global-name "com.apple.system.opendirectoryd.libinfo"))
(allow file-read* file-write-data file-ioctl
  (literal "/dev/null") (literal "/dev/zero") (literal "/dev/tty") (literal "/dev/ptmx")
  (regex #"^/dev/fd/[0-9]+$"))
"#;

/// A terminal is only its maker's. A folder copied whole (`clonefile`) would
/// bring along what is closed in it. And two `fcntl`s change a file that is open
/// for reading only (80 and 110, after Codex).
pub(super) const LAST: &str = r#"(deny file-read-data (regex #"^/dev/tty[a-z][0-9a-f]+$"))
(allow file-read-data file-write* file-ioctl
  (require-all (regex #"^/dev/tty[a-z][0-9a-f]+$") (extension "com.apple.sandbox.pty")))
(if (defined? 'file-clone) (deny file-clone (vnode-type DIRECTORY)))
(if (defined? 'system-fcntl) (deny system-fcntl (fcntl-command 80 110)))
"#;
