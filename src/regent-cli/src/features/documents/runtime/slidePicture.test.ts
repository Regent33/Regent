import { expect, test } from "bun:test";
import JSZip from "jszip";
import pptxgen from "pptxgenjs";
import { addImage } from "./slideBlocks.ts";
import { filling } from "./slidePicture.ts";

/** The first bytes of a PNG of that size; nothing here looks at the rest. */
function png(wide: number, tall: number): string {
  const head = Buffer.alloc(64);
  head.write("\x89PNG\r\n\x1a\n", 0, "latin1");
  head.write("IHDR", 12, "latin1");
  head.writeUInt32BE(wide, 16);
  head.writeUInt32BE(tall, 20);
  return head.toString("base64");
}

test("a wide photo in a square box is cropped at its sides, not squeezed", async () => {
  const deck = new pptxgen();
  addImage(deck.addSlide(), png(1600, 800), 1, 1, 4, 4);
  const file = await JSZip.loadAsync((await deck.write({ outputType: "nodebuffer" })) as Buffer);
  const slide = (await file.file("ppt/slides/slide1.xml")?.async("string")) ?? "";
  const crop = slide.match(/<a:srcRect ([^/]*)\/>/)?.[1] ?? "";
  const side = (name: string) => Number(crop.match(new RegExp(`\\b${name}="(-?\\d+)"`))?.[1] ?? 0);
  // Half of the picture's width shows: a quarter is cut off at each side.
  expect([side("l"), side("r"), side("t"), side("b")]).toEqual([25_000, 25_000, 0, 0]);
  expect(slide).toContain('<a:ext cx="3657600" cy="3657600"/>');
});

test("a picture whose size can't be read keeps the box it was given", () => {
  expect(filling("AAAA", 3, 2)).toMatchObject({ w: 3, h: 2 });
});
