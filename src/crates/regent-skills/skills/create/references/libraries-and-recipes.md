# Libraries and component recipes

## Any library, on the clock

Register a function in `window.__regentTimelines`: it gets the moment in
seconds, forward and back, every frame. Build the animation paused. Load the
library from an allowed CDN at a pinned version (the HTML export inlines it).
`Math.random` is already seeded (`seed` in composition.json, 1 by default),
so particles and generative looks repeat in every render.

anime.js (its `seek` takes milliseconds):

```html
<script src="https://cdn.jsdelivr.net/npm/animejs@3.2.2/lib/anime.min.js"></script>
<script>
const a = anime({targets: '.dot', translateX: 600, duration: 2000, easing: 'easeOutExpo', autoplay: false});
window.__regentTimelines = [t => a.seek(t * 1000)];
</script>
```

Lottie: put the JSON in the page (`animationData`); a page cannot fetch its
own `.json` during a render.

```html
<script src="https://cdn.jsdelivr.net/npm/lottie-web@5.12.2/build/player/lottie.min.js"></script>
<script>
const anim = lottie.loadAnimation({container: document.getElementById('l'), renderer: 'svg',
  loop: false, autoplay: false, animationData: DATA});
window.__regentTimelines = [t => anim.goToAndStop(t * 1000, false)];
</script>
```

three.js: render inside the function, never in your own loop.

```html
<script type="module">
import * as THREE from 'https://cdn.jsdelivr.net/npm/three@0.160.0/build/three.module.js';
const renderer = new THREE.WebGLRenderer({antialias: true, preserveDrawingBuffer: true});
renderer.setSize(innerWidth, innerHeight); document.body.append(renderer.domElement);
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(50, innerWidth / innerHeight, 0.1, 100);
camera.position.z = 4;
const cube = new THREE.Mesh(new THREE.BoxGeometry(), new THREE.MeshNormalMaterial()); scene.add(cube);
window.__regentTimelines = [t => { cube.rotation.y = t; renderer.render(scene, camera); }];
</script>
```

PixiJS:

```html
<script src="https://cdn.jsdelivr.net/npm/pixi.js@7.4.2/dist/pixi.min.js"></script>
<script>
const app = new PIXI.Application({resizeTo: window, autoStart: false, preserveDrawingBuffer: true});
document.body.append(app.view);
const s = PIXI.Sprite.from(PIXI.Texture.WHITE); s.width = s.height = 80; app.stage.addChild(s);
window.__regentTimelines = [t => { s.x = 200 * t; app.renderer.render(app.stage); }];
</script>
```

A machine whose browser has no WebGL says so as a page error; offer CSS or
canvas 2D instead.

## Four components over footage

Lower third (slides in at 1 s, out at 5 s):

```html
<div class="card" data-in="left" style="position:absolute;left:var(--safe);bottom:var(--safe);--at:1s;--for:.6s">
  <p class="title">Ana Lee</p><p class="caption">Head of Design</p></div>
<script>Regent.show('.card', 1, 5, .3);</script>
```

Title card over a clip: a `.stage.center` above the `<video>`, a `.display`
with `data-in="rise"`, and a scrim (`background: linear-gradient(#0000, #000a)`)
so the text keeps its contrast on any frame.

Word-by-word captions, timed to the speech:

```html
<p class="body" id="cap">We built this in one week</p>
<script>Regent.animate(Regent.split('#cap', 'word'), {opacity: [0, 1]}, {at: 2, for: .2, stagger: .28});</script>
```

Progress bar across the whole motion:

```html
<div id="bar" style="position:absolute;left:0;bottom:0;height:.6vmin;width:100%;background:var(--accent);transform-origin:left"></div>
<script>Regent.animate('#bar', {transform: ['scaleX(0)', 'scaleX(1)']}, {at: 0, for: 30, ease: 'linear'});</script>
```
