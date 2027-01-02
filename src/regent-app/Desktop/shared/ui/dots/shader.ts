// The program that draws the dots on the graphics card. Everything that moves
// (a change of picture, the pointer, the eyes, the rings) is worked out here.
const VERTEX = `
attribute vec2 spot; attribute float was, will, wait, lens;
uniform vec2 shift, size, mouse, look, eyeA, eyeB, source, eyes;
uniform vec3 pulse;
uniform float dpr, pitch, turn, near, work, clock, lid, ink;
varying float radius; varying vec3 sheen;
void main() {
  vec2 at = spot + shift;
  float k = clamp((turn - wait * .55) / .45, 0., 1.);
  k = 1. - pow(1. - k, 3.);
  float r = mix(was, will, k);
  if (lens > .5) {
    /* 1 and 2 are his eyes, 3 and 4 hers: no glasses, and bigger pupils. */
    float bare = step(2.5, lens);
    vec2 d = (at - (lens - 2. * bare < 1.5 ? eyeA : eyeB)) / pitch - look;
    float open = max(lid, .13);
    float e = length(d / vec2(mix(3.4, 1.7, open), 3.6 * open)) / mix(1., 1.45, bare);
    float pupil = (1. - smoothstep(.8, 1.15, e)) * mix(eyes.x, eyes.y, k);
    r = mix(r * (1. - pupil), max(r, pupil * pitch * .5), ink);
  }
  float swell = exp(-dot(at - mouse, at - mouse) / 9800.) * near;
  float ring = max(0., sin(distance(at, source) / 44. - clock * 3.4));
  swell += work * ring * ring * .8;
  float edge = (distance(at, pulse.xy) - pulse.z * 1250.) / 44.;
  swell += exp(-edge * edge) * max(0., 1. - pulse.z) * 1.5;
  /* Small dots grow and big ones open up, so they never melt together. */
  if (r > .01) r += swell * (r < pitch * .3 ? pitch * .17 * min(1., r / .85) : -pitch * .13);
  radius = r * dpr;
  sheen = vec3(sin(at.x / 61. + at.y / 97.), sin(at.y / 53. + 2.), sin(at.x / 83. - at.y / 47. + 4.)) * .035 * (1. - ink);
  gl_Position = vec4(at.x / size.x * 2. - 1., 1. - at.y / size.y * 2., 0., 1.);
  gl_PointSize = radius < .05 ? 0. : radius * 2. + 2.;
}`;
const FRAGMENT = `
precision mediump float;
uniform vec3 color; varying float radius; varying vec3 sheen;
void main() {
  float d = length(gl_PointCoord - .5) * (radius * 2. + 2.);
  float a = clamp(radius - d + .5, 0., 1.) * min(1., radius * 1.6);
  gl_FragColor = vec4((color + sheen) * a, a);
}`;

export const UNIFORMS = ['shift', 'size', 'mouse', 'look', 'eyeA', 'eyeB', 'source', 'eyes', 'pulse', 'dpr', 'pitch', 'turn', 'near', 'work', 'clock', 'lid', 'ink', 'color'] as const;

/** Without the card nothing moves (flat.ts), and the log says why. */
export function noCard(why: string): undefined {
  globalThis.reportError?.(new Error(`The dots can't be drawn: ${why}`));
}

/** Whether anything was drawn around this pixel, counted from below. */
export function drawnAt(gl: WebGLRenderingContext, x: number, y: number): boolean {
  const seen = new Uint8Array(4 * 9);
  gl.readPixels(x - 1, y - 1, 3, 3, gl.RGBA, gl.UNSIGNED_BYTE, seen);
  return seen.some((part) => part > 0);
}

/** `vertex`: another way to place them, with the same `radius` and `sheen` for the dot. */
export function dotsProgram(gl: WebGLRenderingContext, vertex = VERTEX): WebGLProgram | undefined {
  const program = gl.createProgram();
  const said: (string | null)[] = [];
  for (const [kind, code] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, FRAGMENT]] as const) {
    const shader = gl.createShader(kind);
    if (shader === null) return noCard('no room for the program');
    gl.shaderSource(shader, code);
    gl.compileShader(shader);
    said.push(gl.getShaderInfoLog(shader));
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return noCard([...said, gl.getProgramInfoLog(program)].filter(Boolean).join(' '));
  return program;
}
