// Runs INSIDE the locked page, like pageScript.ts. What Office can't draw itself
// becomes a picture: photos cropped the way the page shows them, inline SVG, and
// gradient backgrounds. Only decoration: text always stays text.

export type PageRaster = ReturnType<typeof pageRaster>;

export function pageRaster() {
  const load = async (src: string) => {
    const image = new Image();
    // Not decode(): the browser's clock doesn't wait for that, so the page could
    // be over before the picture was there.
    await new Promise((done, failed) => {
      image.onload = done;
      image.onerror = () => failed(new Error("no picture"));
      image.src = src;
    });
    return image;
  };
  const canvas = (w: number, h: number, scale: number) => {
    const el = document.createElement("canvas");
    el.width = Math.max(1, Math.round(w * scale));
    el.height = Math.max(1, Math.round(h * scale));
    const ctx = el.getContext("2d");
    if (!ctx) throw new Error("no 2d canvas");
    ctx.scale(scale, scale);
    return { el, ctx };
  };
  /** JPEG where nothing shows through (a photo or a full gradient as PNG weighs MBs). */
  const encode = (el: HTMLCanvasElement) => {
    const { ctx } = canvas(24, 24, 1);
    ctx.drawImage(el, 0, 0, 24, 24);
    // Rounded corners are too small for that copy: they are put in as they are.
    for (const [i, x, y] of [
      [0, 0, 0],
      [1, 1, 0],
      [2, 0, 1],
      [3, 1, 1],
    ] as const) {
      ctx.clearRect(i, 0, 1, 1);
      ctx.drawImage(el, x * (el.width - 1), y * (el.height - 1), 1, 1, i, 0, 1, 1);
    }
    const solid = ctx.getImageData(0, 0, 24, 24).data.every((v, i) => i % 4 !== 3 || v === 255);
    return solid && el.width * el.height > 90_000
      ? el.toDataURL("image/jpeg", 0.92)
      : el.toDataURL("image/png");
  };
  const fromSvg = async (svg: string, w: number, h: number) => {
    const image = await load(`data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`);
    const { el, ctx } = canvas(w, h, 2);
    ctx.drawImage(image, 0, 0, w, h);
    return encode(el);
  };

  /** A photo as shown: cropped by `object-fit`, rounded, at most twice its shown size. */
  const photo = async (img: HTMLImageElement, w: number, h: number) => {
    const source = await load(img.src);
    const s = getComputedStyle(img);
    const [nw, nh] = [source.naturalWidth || w, source.naturalHeight || h];
    const cover = Math.max(w / nw, h / nh);
    const contain = Math.min(w / nw, h / nh);
    const zoom = s.objectFit === "cover" ? cover : contain;
    const [dw, dh] = s.objectFit === "fill" ? [w, h] : [nw * zoom, nh * zoom];
    const { el, ctx } = canvas(w, h, Math.min(2, Math.max(1, 1 / cover)));
    const corner = Number.parseFloat(s.borderTopLeftRadius) || 0;
    const radius = s.borderTopLeftRadius.endsWith("%") ? (corner / 100) * Math.min(w, h) : corner;
    if (radius > 0) {
      ctx.beginPath();
      ctx.roundRect(0, 0, w, h, radius);
      ctx.clip();
    }
    ctx.drawImage(source, (w - dw) / 2, (h - dh) / 2, dw, dh);
    return encode(el);
  };

  /** An inline SVG with the page's own styles written into it. */
  const drawing = async (svg: Element, w: number, h: number) => {
    const copy = svg.cloneNode(true) as Element;
    const from = [svg, ...svg.querySelectorAll("*")];
    const to = [copy, ...copy.querySelectorAll("*")];
    const kept = ["color", "fill", "fill-opacity", "stroke", "stroke-width", "stroke-opacity"];
    kept.push("opacity", "font-family", "font-size", "font-weight", "text-anchor", "stop-color");
    from.forEach((el, i) => {
      const s = getComputedStyle(el);
      const style = kept.map((name) => `${name}:${s.getPropertyValue(name)}`).join(";");
      to[i]?.setAttribute("style", style);
    });
    copy.setAttribute("width", String(w));
    copy.setAttribute("height", String(h));
    return fromSvg(new XMLSerializer().serializeToString(copy), w, h);
  };

  /** An element's background alone, for gradients and background pictures. */
  const backdrop = async (el: Element, w: number, h: number) => {
    const s = getComputedStyle(el);
    const div = document.createElement("div");
    div.style.cssText = `width:${w}px;height:${h}px;background:${s.background};border-radius:${s.borderRadius}`;
    const html = new XMLSerializer().serializeToString(div);
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"><foreignObject width="100%" height="100%">${html}</foreignObject></svg>`;
    return fromSvg(svg, w, h);
  };

  return { photo, drawing, backdrop };
}
