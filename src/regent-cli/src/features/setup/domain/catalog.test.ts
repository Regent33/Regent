import { afterAll, expect, test } from "bun:test";
import { localModels, serverAddress } from "./catalog.ts";

const server = Bun.serve({
  port: 0,
  hostname: "127.0.0.1",
  fetch: (request) => {
    const { pathname } = new URL(request.url);
    if (pathname === "/v1/models") return Response.json({ data: [{ id: "qwen" }, { id: "phi" }] });
    if (pathname === "/api/tags") return Response.json({ models: [{ name: "llama3.2" }] });
    return new Response("no", { status: 404 });
  },
});
afterAll(() => server.stop(true));
const here = `http://127.0.0.1:${server.port}`;

test("a server you run says which models it has, wherever it is", async () => {
  expect(await localModels("llamacpp", here)).toEqual(["qwen", "phi"]);
  expect(await localModels("vllm", `${here}/v1/`)).toEqual(["qwen", "phi"]);
  expect(await localModels("ollama", here)).toEqual(["llama3.2"]);
  expect(await localModels("llamacpp", "http://127.0.0.1:1")).toBeUndefined();
});

test("the address: the usual one, a typed one with or without http, or none at all", () => {
  expect(serverAddress("llamacpp", " ")).toBe("http://localhost:8080");
  expect(serverAddress("llamacpp", "192.168.1.5:9000/")).toBe("http://192.168.1.5:9000");
  expect(serverAddress("llamacpp", "https://box.lan/v1")).toBe("https://box.lan/v1");
  expect(serverAddress("llamacpp", "my box")).toBeUndefined();
  expect(serverAddress("llamacpp", "file:///etc")).toBeUndefined();
});
