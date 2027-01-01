// Puts the dots of the startup screen (splashField.ts) on its canvas. Three
// thousand of them, for every frame: the graphics card does that on the side,
// the processor needed half of each frame for it and the glasses stuttered.
import { dotsProgram } from '@/shared/ui/dots/shader';

const VERTEX = `
attribute vec3 spot;
uniform vec2 size; uniform float dpr;
varying float radius; varying vec3 sheen;
void main() {
  radius = spot.z * dpr;
  sheen = vec3(0.);
  gl_Position = vec4(spot.x / size.x * 2. - 1., 1. - spot.y / size.y * 2., 0., 1.);
  gl_PointSize = radius * 2. + 2.;
}`;

/** `dots`: x, y and radius of each, in px. `w` and `h`: the canvas's, in px. */
type Paint = (dots: Float32Array, w: number, h: number, dpr: number) => void;

/** The colour as the card wants it, whichever way the browser writes it. */
function parts(color: string): readonly [number, number, number] {
  const pen = new OffscreenCanvas(1, 1).getContext('2d')!;
  pen.fillStyle = color;
  pen.fillRect(0, 0, 1, 1);
  const [r, g, b] = pen.getImageData(0, 0, 1, 1).data;
  return [r! / 255, g! / 255, b! / 255];
}

/** With the graphics card, or `undefined` where there is none. */
export function cardPaint(canvas: HTMLCanvasElement, color: string): Paint | undefined {
  const gl = canvas.getContext('webgl', { premultipliedAlpha: true, antialias: false, powerPreference: 'low-power' });
  const program = gl === null ? undefined : dotsProgram(gl, VERTEX);
  if (gl === null || program === undefined) return undefined;
  gl.useProgram(program);
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  const spot = gl.getAttribLocation(program, 'spot');
  gl.enableVertexAttribArray(spot);
  gl.vertexAttribPointer(spot, 3, gl.FLOAT, false, 0, 0);
  gl.uniform3f(gl.getUniformLocation(program, 'color'), ...parts(color));
  const [size, ratio] = [gl.getUniformLocation(program, 'size'), gl.getUniformLocation(program, 'dpr')];
  return (dots, w, h, dpr) => {
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.uniform2f(size, w, h);
    gl.uniform1f(ratio, dpr);
    gl.bufferData(gl.ARRAY_BUFFER, dots, gl.DYNAMIC_DRAW);
    gl.drawArrays(gl.POINTS, 0, dots.length / 3);
  };
}

/** Without it: one picture that stands still. */
export function penPaint(canvas: HTMLCanvasElement, color: string): Paint | undefined {
  const pen = canvas.getContext('2d');
  if (pen === null) return undefined;
  return (dots, w, h, dpr) => {
    pen.setTransform(dpr, 0, 0, dpr, 0, 0);
    pen.clearRect(0, 0, w, h);
    pen.fillStyle = color;
    pen.beginPath();
    for (let i = 0; i < dots.length; i += 3) {
      const [x, y, r] = [dots[i]!, dots[i + 1]!, dots[i + 2]!];
      pen.moveTo(x + r, y);
      pen.arc(x, y, r, 0, 7);
    }
    pen.fill();
  };
}
