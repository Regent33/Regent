// Gets the release list and the archive, and checks the archive against the
// list. The first address is built by the caller. A redirect is followed only to
// the same server or to the two servers GitHub keeps release files on.
import { createHash } from "node:crypto";
import { closeSync, createReadStream, openSync, statSync, writeSync } from "node:fs";
import { basename } from "node:path";
import { UpdateProblem } from "../domain/problem.ts";
import type { Release } from "../domain/release.ts";

const FILE_SERVERS = ["objects.githubusercontent.com", "release-assets.githubusercontent.com"];
const MAX_HOPS = 5;
const SILENCE_MS = 30_000;
const TODO =
  "Check your connection and try again, or get the files on another computer and " +
  "use `regent update --archive <file>`.";
const stopped = (what: string) => new UpdateProblem("download", what, TODO);

export async function fetchText(url: string, limit: number): Promise<string> {
  const parts: Uint8Array[] = [];
  await receive(url, limit, (chunk) => parts.push(chunk), SILENCE_MS);
  return Buffer.concat(parts).toString("utf8");
}

/** Saves `url` as `to`. `progress` gets 0..1. */
export async function download(
  url: string,
  to: string,
  size: number,
  progress: (part: number) => void,
  silenceMs = SILENCE_MS,
): Promise<void> {
  const fd = openSync(to, "w");
  let got = 0;
  try {
    const save = (chunk: Uint8Array) => {
      for (let at = 0; at < chunk.length; ) at += writeSync(fd, chunk, at);
      got += chunk.length;
      progress(got / size);
    };
    await receive(url, size, save, silenceMs);
  } finally {
    closeSync(fd);
  }
  if (got !== size) throw stopped(`the download stopped early (${got} of ${size} bytes)`);
}

async function receive(
  url: string,
  limit: number,
  take: (chunk: Uint8Array) => void,
  silenceMs: number,
): Promise<void> {
  const quiet = new AbortController();
  let timer = setTimeout(() => quiet.abort(), silenceMs);
  let got = 0;
  try {
    const answer = await follow(url, quiet.signal);
    if (!answer.ok || !answer.body) {
      throw stopped(`${basename(url)} isn't available (the server answered ${answer.status})`);
    }
    for await (const chunk of answer.body) {
      clearTimeout(timer);
      timer = setTimeout(() => quiet.abort(), silenceMs);
      got += chunk.length;
      if (got > limit) throw stopped(`${basename(url)} is larger than it should be`);
      take(chunk);
    }
  } catch (cause) {
    if (cause instanceof UpdateProblem) throw cause;
    if (got > 0) throw stopped(`the download stopped early, after ${got} bytes`);
    throw stopped(`${new URL(url).host} can't be reached`);
  } finally {
    clearTimeout(timer);
  }
}

async function follow(url: string, signal: AbortSignal): Promise<Response> {
  const first = new URL(url);
  let next = first;
  for (let hop = 0; hop <= MAX_HOPS; hop++) {
    const answer = await fetch(next, { redirect: "manual", signal });
    if (answer.status < 300 || answer.status > 399) return answer;
    next = new URL(answer.headers.get("location") ?? "", next);
    const known = next.protocol === "https:" && FILE_SERVERS.includes(next.host);
    if (next.origin !== first.origin && !known) {
      throw stopped(`the download was sent on to ${next.host}, which isn't a GitHub file server`);
    }
  }
  throw stopped("the download has too many redirects");
}

/** Name, size and SHA-256 against the release list, for a download and a local file alike. */
export async function checkFile(path: string, release: Release): Promise<void> {
  const refuse = (what: string) =>
    new UpdateProblem(
      "check the archive",
      what,
      "Don't use this file. Download it again from the official release page.",
    );
  if (basename(path) !== release.name) {
    throw refuse(`${basename(path)} is not the file for this computer, ${release.name}`);
  }
  const hash = createHash("sha256");
  try {
    const { size } = statSync(path);
    if (size !== release.size) {
      throw refuse(`its size is ${size} bytes, and the release list says ${release.size}`);
    }
    for await (const chunk of createReadStream(path)) hash.update(chunk);
  } catch (cause) {
    if (cause instanceof UpdateProblem) throw cause;
    throw refuse(`${path} can't be opened`);
  }
  if (hash.digest("hex") !== release.sha256) {
    throw refuse("its SHA-256 checksum doesn't match the release list");
  }
}
