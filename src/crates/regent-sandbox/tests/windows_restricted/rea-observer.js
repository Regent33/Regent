// Outside observer for Regent's sandboxed probe (our own test child only).
// Reports the token the process actually runs with, and the OS result of
// each file open, socket connect and process creation the probe makes.
'use strict';

function exp(mod, name) {
  const m = Process.getModuleByName(mod);
  return m.getExportByName ? m.getExportByName(name) : Module.getExportByName(mod, name);
}

// 1. The token, read from inside the target by the observer.
(function token() {
  const OpenProcessToken = new NativeFunction(exp('advapi32.dll', 'OpenProcessToken'), 'int', ['pointer', 'uint', 'pointer']);
  const GetTokenInformation = new NativeFunction(exp('advapi32.dll', 'GetTokenInformation'), 'int', ['pointer', 'int', 'pointer', 'uint', 'pointer']);
  const IsTokenRestricted = new NativeFunction(exp('advapi32.dll', 'IsTokenRestricted'), 'int', ['pointer']);
  const GetSidSubAuthorityCount = new NativeFunction(exp('advapi32.dll', 'GetSidSubAuthorityCount'), 'pointer', ['pointer']);
  const GetSidSubAuthority = new NativeFunction(exp('advapi32.dll', 'GetSidSubAuthority'), 'pointer', ['pointer', 'uint']);
  const out = Memory.alloc(Process.pointerSize);
  OpenProcessToken(ptr(-1), 0x0008 /* TOKEN_QUERY */, out);
  const tok = out.readPointer();
  const buf = Memory.alloc(256), len = Memory.alloc(4);
  GetTokenInformation(tok, 25 /* TokenIntegrityLevel */, buf, 256, len);
  const sid = buf.readPointer();
  const n = GetSidSubAuthorityCount(sid).readU8();
  const rid = GetSidSubAuthority(sid, n - 1).readU32();
  send({ kind: 'token', pid: Process.id, integrity_rid: '0x' + rid.toString(16), restricted: IsTokenRestricted(tok) !== 0 });
})();

const interesting = /\\outside\\|\.env$|go\.txt$|result\.txt$/i;

// 2. File opens: path, access asked, handle or error.
Interceptor.attach(exp('KERNELBASE.dll', 'CreateFileW'), {
  onEnter(args) {
    this.path = args[0].isNull() ? '' : args[0].readUtf16String();
    this.access = args[1].toUInt32();
  },
  onLeave(ret) {
    if (!interesting.test(this.path)) return;
    const failed = ret.equals(ptr(-1));
    send({ kind: 'CreateFileW', path: this.path, access: '0x' + this.access.toString(16), ok: !failed, error: failed ? this.lastError : 0 });
  },
});

// 3. Socket connects: destination and result.
function hookConnect(name) {
  Interceptor.attach(exp('ws2_32.dll', name), {
    onEnter(args) {
      const sa = args[1];
      this.family = sa.readU16();
      this.port = (sa.add(2).readU8() << 8) | sa.add(3).readU8();
      this.addr = this.family === 2 ? [4, 5, 6, 7].map((i) => sa.add(i).readU8()).join('.') : 'family ' + this.family;
    },
    onLeave(ret) {
      const rc = ret.toInt32();
      send({ kind: name, to: this.addr + ':' + this.port, rc, error: rc === 0 ? 0 : this.lastError });
    },
  });
}
hookConnect('connect');
hookConnect('WSAConnect');

// 4. Process creation: command line and the new PID.
Interceptor.attach(exp('KERNELBASE.dll', 'CreateProcessW'), {
  onEnter(args) {
    this.cmd = args[1].isNull() ? '' : args[1].readUtf16String();
    this.pi = args[9];
  },
  onLeave(ret) {
    const ok = ret.toInt32() !== 0;
    send({ kind: 'CreateProcessW', cmd: this.cmd, ok, pid: ok ? this.pi.add(2 * Process.pointerSize).readU32() : 0 });
  },
});

send({ kind: 'hooks-ready' });
