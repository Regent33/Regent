import { afterAll, describe, expect, test } from "bun:test";
import { readFileSync, statSync } from "node:fs";
import { type AddressInfo, createServer } from "node:net";
import { join } from "node:path";
import { checkFile, download, fetchText } from "./download.ts";
import { cleanUp, put, sha256, temp } from "./updateHarness.ts";

const BODY = Buffer.alloc(300_000, "regent");
/** Announces the whole file, sends half, then breaks the connection or says nothing more. */
const cutOff = createServer((socket) => {
  socket.on("error", () => {});
  socket.once("data", (request) => {
    socket.write(`HTTP/1.1 200 OK\r\nContent-Length: ${BODY.length}\r\n\r\n`);
    socket.write(BODY.subarray(0, 150_000), () => {
      if (String(request).includes("/broken")) setTimeout(() => socket.destroy(), 50);
    });
  });
}).listen(0, "127.0.0.1");
const server = Bun.serve({
  port: 0,
  fetch(req) {
    const { pathname, origin } = new URL(req.url);
    if (pathname === "/file") return new Response(BODY);
    if (pathname === "/moved") return Response.redirect(`${origin}/file`);
    if (pathname === "/elsewhere") return Response.redirect("http://example.invalid/file");
    if (pathname === "/loop") return Response.redirect(`${origin}/loop`);
    return new Response("nothing here", { status: 404 });
  },
});
afterAll(async () => {
  cutOff.close();
  await server.stop(true);
  cleanUp();
});
const at = (path: string) => {
  const cut = path === "/broken" || path === "/silent";
  const port = cut ? (cutOff.address() as AddressInfo).port : server.port;
  return `http://127.0.0.1:${port}${path}`;
};
const get = (path: string, size = BODY.length) => {
  const to = join(temp(), "regent.zip");
  return { to, done: download(at(path), to, size, () => {}, 500) };
};

describe("download", () => {
  test("saves the file, also after a redirect on the same server", async () => {
    for (const path of ["/file", "/moved"]) {
      const { to, done } = get(path);
      await done;
      expect(readFileSync(to).equals(BODY)).toBe(true);
    }
  });

  test("reports how far it is", async () => {
    const seen: number[] = [];
    await download(at("/file"), join(temp(), "f"), BODY.length, (part) => seen.push(part));
    expect(seen.at(-1)).toBe(1);
  });

  test("stops with a reason when the file is cut off, silent, too long or not there", async () => {
    await expect(get("/broken").done).rejects.toThrow("stopped early");
    await expect(get("/silent").done).rejects.toThrow("stopped early");
    await expect(get("/file", BODY.length + 1).done).rejects.toThrow("stopped early");
    const long = get("/file", 1_000);
    await expect(long.done).rejects.toThrow("larger");
    expect(statSync(long.to).size).toBeLessThanOrEqual(1_000);
    await expect(get("/missing").done).rejects.toThrow("404");
  });

  test("never follows a redirect to another server", async () => {
    await expect(get("/elsewhere").done).rejects.toThrow("example.invalid");
    await expect(get("/loop").done).rejects.toThrow("redirects");
  });

  test("without a network it says what to do", async () => {
    const error = await fetchText("http://127.0.0.1:9/regent-manifest.json", 100).catch((e) => e);
    expect(error.message).toContain("127.0.0.1");
    expect(error.todo).toContain("--archive");
  });
});

describe("checkFile", () => {
  const release = {
    version: "0.3.0",
    name: "regent-windows-x86_64.zip",
    size: BODY.length,
    sha256: sha256(BODY),
    signed: false,
  };
  test("accepts the file of the release list and nothing else", async () => {
    const good = put(temp(), release.name, BODY);
    await checkFile(good, release);
    await expect(checkFile(put(temp(), "other.zip", BODY), release)).rejects.toThrow("other.zip");
    await expect(checkFile(good, { ...release, size: 5 })).rejects.toThrow("size");
    await expect(checkFile(good, { ...release, sha256: "0".repeat(64) })).rejects.toThrow(
      "SHA-256",
    );
    await expect(checkFile(join(temp(), release.name), release)).rejects.toThrow("can't be opened");
  });
});
