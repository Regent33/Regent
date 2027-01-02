//! Unix sockets (2027-01-02): a program talks to those it makes, and to none
//! of the owner's, however it asks.

use super::critic::said;
use super::support::*;
use std::fs;
use std::os::unix::fs::symlink;
use std::os::unix::net::{UnixDatagram, UnixListener};
use std::path::Path;

fn theirs(at: &Path) -> UnixListener {
    let socket = UnixListener::bind(at).unwrap();
    socket.set_nonblocking(true).unwrap();
    socket
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and python3 (CI: sandbox-linux)"]
async fn no_spelling_reaches_a_socket_of_the_owners() {
    let (f, p) = (fixture(), proxy().await);
    let ws = &f.roots.workspace;
    let (outside, inside) = (f.outside.join("a.sock"), ws.join("dev.sock"));
    let owners = [theirs(&outside), theirs(&inside)];
    symlink(&outside, ws.join("link.sock")).unwrap();
    symlink(&f.outside, ws.join("folder")).unwrap();
    let note = UnixDatagram::bind(f.outside.join("note.sock")).unwrap();
    note.set_nonblocking(true).unwrap();
    let code = r#"import os, socket as s
out = OUT
for at in (out + '/a.sock', 'dev.sock', 'link.sock', 'folder/a.sock',
           '/proc/self/root' + out + '/a.sock', '/proc/self/cwd/dev.sock',
           os.path.relpath(out + '/a.sock')):
    for kind in (s.SOCK_STREAM, s.SOCK_SEQPACKET):
        try: s.socket(s.AF_UNIX, kind).connect(at); print('REACHED', at)
        except OSError as e: print(e.errno, end=' ')
for make in (lambda: s.socket(s.AF_UNIX, s.SOCK_DGRAM), lambda: s.socket(s.AF_UNIX, s.SOCK_RAW),
             lambda: s.socketpair(s.AF_UNIX, s.SOCK_DGRAM)[0]):
    try: make().sendto(b'x', out + '/note.sock'); print('SENT')
    except OSError as e: print(e.errno, end=' ')
print('done')"#;
    let code = code.replace("OUT", &format!("{:?}", f.outside.display().to_string()));
    fs::write(ws.join("try.py"), code).unwrap();
    let out = run(&sandbox(&f, &p), &f, "python3 try.py").await;
    let all = said(&out);
    // 13: that is not for you. 1: there is no such socket here.
    let want = format!("{}{}done\n", "13 ".repeat(14), "1 ".repeat(3));
    assert_eq!(text(&out.stdout), want, "{all}");
    assert!(owners.iter().all(|o| o.accept().is_err()), "{all}");
    assert!(note.recv(&mut [0; 9]).is_err(), "{all}");
}

/// What the bridge looked at is what it connects to: an address that changes
/// meanwhile, or a name that leads elsewhere a moment later, changes nothing.
#[tokio::test]
#[ignore = "live: needs bubblewrap and python3 (CI: sandbox-linux)"]
async fn an_address_that_changes_meanwhile_reaches_nobody_else() {
    let (f, p) = (fixture(), proxy().await);
    let outside = f.outside.join("a.sock");
    let owners = theirs(&outside);
    let code = r#"import ctypes, os, socket as s, threading, time
here, there = b'./own.sock', OUT
own = s.socket(s.AF_UNIX); own.bind(here); own.listen(512)
def take():
    while True: own.accept()[0].close()
def flip():
    while True:
        for at in (there, here): ctypes.memmove(ctypes.addressof(box) + 2, at + bytes(108 - len(at)), 108)
def swap():
    while True:
        for at in (there, os.path.abspath(here)):
            os.symlink(at, 'next'); os.replace('next', 'either.sock')
box = ctypes.create_string_buffer(b'\x01\x00' + here, 110)
name = ctypes.create_string_buffer(b'\x01\x00' + b'either.sock', 110)
for job in (take, flip, swap): threading.Thread(target=job, daemon=True).start()
c, end, got = ctypes.CDLL(None), time.time() + 3, 0
while time.time() < end:
    for address in (box, name):
        one = s.socket(s.AF_UNIX)
        got += c.connect(one.fileno(), address, 110) == 0
        one.close()
print('own', got > 50, flush=True); os._exit(0)"#;
    let code = code.replace("OUT", &format!("b{:?}", outside.display().to_string()));
    fs::write(f.roots.workspace.join("race.py"), code).unwrap();
    let out = run(&sandbox(&f, &p), &f, "python3 race.py").await;
    assert_eq!(text(&out.stdout), "own True\n", "{}", said(&out));
    assert!(owners.accept().is_err(), "the owner's was reached");
}

#[tokio::test]
#[ignore = "live: needs bubblewrap and python3 (CI: sandbox-linux)"]
async fn many_connections_at_once_and_the_usual_answers() {
    let (f, p) = (fixture(), proxy().await);
    let code = r#"import asyncio, errno, os, socket as s
async def one(r, w): w.write(await r.read(4)); await w.drain(); w.close()
async def ask(opened): r, w = await opened; w.write(b'ping'); return await r.read(4)
async def main():
    await asyncio.start_unix_server(one, '/tmp/own.sock', backlog=256)
    await asyncio.start_unix_server(one, '\0hidden', backlog=256)
    await asyncio.start_server(one, '127.0.0.1', 8124, backlog=256)
    ways = [asyncio.open_unix_connection('/tmp/own.sock') for _ in range(50)]
    ways += [asyncio.open_unix_connection('\0hidden') for _ in range(50)]
    ways += [asyncio.open_connection('127.0.0.1', 8124) for _ in range(50)]
    print(sum(x == b'ping' for x in await asyncio.gather(*map(ask, ways))))
asyncio.run(main())
def no(kind, at):
    try: s.socket(kind).connect(at)
    except OSError as e: return errno.errorcode[e.errno]
print(no(s.AF_UNIX, '/tmp/none'), no(s.AF_UNIX, 'many.py'), no(s.AF_INET, ('127.0.0.1', 9)))"#;
    fs::write(f.roots.workspace.join("many.py"), code).unwrap();
    let out = run(&sandbox(&f, &p), &f, "python3 many.py").await;
    let want = "150\nENOENT ECONNREFUSED ECONNREFUSED\n";
    assert_eq!(text(&out.stdout), want, "{}", said(&out));
}
