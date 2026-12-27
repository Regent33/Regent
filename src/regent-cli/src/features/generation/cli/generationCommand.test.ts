import { expect, spyOn, test } from "bun:test";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { generationCommand } from "./generationCommand.ts";

async function run(args: string[], generation: unknown = undefined, servers: unknown = []) {
  const wrote: unknown[] = [];
  const call = async (method: string, params: unknown) => {
    if (method === "config.set") wrote.push(params);
    return { ok: true, value: method === "generation.local" ? servers : { generation } };
  };
  let printed = "";
  const print = (text: unknown) => {
    printed += `${text}\n`;
    return true;
  };
  const spies = [
    spyOn(console, "log").mockImplementation(print),
    spyOn(console, "error").mockImplementation(print),
    spyOn(process.stdout, "write").mockImplementation(print),
    spyOn(process.stderr, "write").mockImplementation(print),
  ];
  try {
    const code = await generationCommand({ call } as unknown as IRpcClient, args);
    return { code, wrote, printed };
  } finally {
    for (const spy of spies) spy.mockRestore();
  }
}

test("a choice is saved whole, so no model is left over from another provider", async () => {
  const video = await run(["video", "higgsfield", "maker/film"]);
  expect(video.code).toBe(0);
  expect(video.wrote).toEqual([
    { path: "generation.video", value: { provider: "higgsfield", model: "maker/film" } },
  ]);
  expect(video.printed).toContain("regent keys set HIGGSFIELD_API_KEY");
  const own = await run(["image", "custom", "sdxl", "http://127.0.0.1:7860/v1"]);
  expect(own.wrote).toEqual([
    {
      path: "generation.image",
      value: { provider: "custom", model: "sdxl", base_url: "http://127.0.0.1:7860/v1" },
    },
  ]);
  const off = await run(["image", "off"]);
  expect(off.wrote).toEqual([{ path: "generation.image", value: { provider: "", model: "" } }]);
});

test("a server on your own computer needs no key and no address", async () => {
  const comfy = await run(["video", "comfyui", "wan"]);
  expect(comfy.wrote).toEqual([
    { path: "generation.video", value: { provider: "comfyui", model: "wan" } },
  ]);
  expect(comfy.printed).toContain("workflows/wan.json");
  expect(comfy.printed).not.toContain("regent keys set");
  const moved = await run(["image", "webui", "sdxl", "http://127.0.0.1:7861"]);
  expect(moved.wrote).toEqual([
    {
      path: "generation.image",
      value: { provider: "webui", model: "sdxl", base_url: "http://127.0.0.1:7861" },
    },
  ]);
});

test("music and sounds are made on your own computer only", async () => {
  const song = await run(["audio", "localai", "ace-step-turbo"]);
  expect(song.wrote).toEqual([
    { path: "generation.audio", value: { provider: "localai", model: "ace-step-turbo" } },
  ]);
  const { printed } = await run([], { audio: { provider: "comfyui", model: "song" } });
  expect(printed).toContain("comfyui · song");
});

test("local says which servers run, what they offer and how to start one", async () => {
  const servers = [
    {
      provider: "comfyui",
      name: "ComfyUI",
      base_url: "http://127.0.0.1:8188",
      running: true,
      choices: ["wan", "song"],
      start: "Open ComfyUI.",
    },
    {
      provider: "webui",
      name: "Stable Diffusion WebUI",
      base_url: "http://127.0.0.1:7860",
      running: false,
      choices: [],
      start: "Start the WebUI with --api.",
    },
  ];
  const { code, wrote, printed } = await run(["local"], undefined, servers);
  expect(code).toBe(0);
  expect(wrote).toEqual([]);
  expect(printed).toContain("ComfyUI: running at http://127.0.0.1:8188");
  expect(printed).toContain("wan, song");
  expect(printed).toContain("not running. Start the WebUI with --api.");
});

test("the choices are shown, and nothing is picked for the user", async () => {
  const image = { provider: "openai", model: "gpt-image-2" };
  const { code, wrote, printed } = await run([], { image });
  expect(code).toBe(0);
  expect(wrote).toEqual([]);
  expect(printed).toContain("openai · gpt-image-2");
  expect(printed).toContain("not chosen, Regent asks");
});

test("what can't work is refused before anything is saved", async () => {
  for (const args of [
    ["music", "openai", "m"],
    ["video", "openai", "sora-2"],
    ["video", "custom", "m", "http://127.0.0.1:1"],
    ["video", "webui", "sdxl"],
    ["audio", "openrouter", "maker/song"],
    ["image", "comfyui"],
    ["image", "localai", "flux", "my-pc"],
    ["image", "openai"],
    ["image", "custom", "sdxl"],
    ["image", "openai", "gpt-image-2", "https://example.org"],
  ]) {
    const { code, wrote } = await run(args);
    expect(code).toBe(2);
    expect(wrote).toEqual([]);
  }
});
