# A prototype that works

One page, one `state`, one `draw()`. Copy the shape, not the words: names,
data and look come from the brief. This one is a phone app for a bakery's
orders (390x844). It has a filter, a list that adds up, a checked form, a
dialog with a way back, and a message that leaves by itself.

```html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<link rel="stylesheet" href="kit/regent.css">
<style>
  :root { --bg: #faf8f4; --fg: #1e1b16; --muted: #6b655a; --accent: #a33b12; }
  * { box-sizing: border-box; }
  .screen { width: 390px; height: 844px; padding: 28px 20px; display: flex; flex-direction: column; gap: 16px; position: relative; font-size: 16px; }
  h1 { font-size: 28px; margin: 0; }
  button, .link { font: inherit; border: 0; border-radius: 12px; min-height: 44px; padding: 0 16px; background: #ece7dc; color: var(--fg); cursor: pointer; text-decoration: none; display: inline-flex; align-items: center; justify-content: center; transition: transform .12s ease-out; }
  button:active, .link:active { transform: scale(.97); }
  .main { background: var(--accent); color: #fffdf9; }
  [aria-pressed="true"] { background: var(--fg); color: var(--bg); }
  :focus-visible { outline: 3px solid var(--accent); outline-offset: 2px; }
  li { display: flex; align-items: center; gap: 12px; padding: 12px 0; border-bottom: 1px solid #e3ddd0; }
  ul { list-style: none; margin: 0; padding: 0; overflow: auto; flex: 1; }
  input { font: inherit; width: 100%; min-height: 48px; padding: 0 14px; border: 1px solid #b9b1a0; border-radius: 12px; background: #fffdf9; color: inherit; }
  .wrong { color: #a11212; min-height: 1.4em; margin: 0; }
  .note { position: absolute; left: 20px; right: 20px; bottom: 88px; padding: 14px 16px; border-radius: 12px; background: var(--fg); color: var(--bg); }
  dialog { border: 0; border-radius: 16px; padding: 20px; width: 320px; background: var(--bg); color: var(--fg); }
  .back { align-self: flex-start; }
  dialog::backdrop { background: rgb(30 27 22 / .45); }
</style>
</head>
<body>
<section class="screen" data-screen="Order" id="order">
  <h1>What would you like?</h1>
  <div id="kinds" role="group" aria-label="Show"></div>
  <ul id="goods"></ul>
  <a class="link main" id="toBag" href="#bag"></a>
  <div id="note" role="status"></div>
</section>
<section class="screen" data-screen="Bag" id="bag">
  <a class="link back" href="#order">Back</a>
  <h1>Your bag</h1>
  <ul id="lines"></ul>
  <form id="pick" novalidate>
    <label for="name">Name for the pick-up</label>
    <input id="name" name="name" autocomplete="off">
    <p class="wrong" id="nameWrong" role="alert"></p>
    <button class="main" id="send" style="width:100%"></button>
  </form>
  <dialog id="sure"><p id="sureText"></p><button id="no">Keep it</button> <button class="main" id="yes">Take it out</button></dialog>
</section>
<section class="screen" data-screen="Done" id="done">
  <h1 id="thanks">Your order</h1>
  <p id="when"></p>
  <button id="again">Order again</button>
</section>
<script>
const GOODS = [
  { id: 'rye', name: 'Rye loaf', kind: 'Bread', cents: 420 },
  { id: 'bag', name: 'Baguette', kind: 'Bread', cents: 180 },
  { id: 'cro', name: 'Croissant', kind: 'Sweet', cents: 210 },
];
const state = { kind: 'All', bag: { cro: 2 }, note: null, busy: false, asked: null, name: '' };
const $ = (id) => document.getElementById(id);
const money = (cents) => (cents / 100).toLocaleString('en', { style: 'currency', currency: 'EUR' });
const total = () => GOODS.reduce((sum, g) => sum + g.cents * (state.bag[g.id] ?? 0), 0);
const safe = (text) => { const e = document.createElement('i'); e.textContent = text; return e.innerHTML; };

function draw() {
  $('kinds').innerHTML = ['All', 'Bread', 'Sweet'].map((k) => `<button data-kind="${k}" aria-pressed="${k === state.kind}">${k}</button>`).join(' ');
  $('goods').innerHTML = GOODS.filter((g) => state.kind === 'All' || g.kind === state.kind)
    .map((g) => `<li><span style="flex:1">${g.name}<br><small>${money(g.cents)}</small></span><button data-add="${g.id}" aria-label="Add ${g.name}">Add</button></li>`).join('');
  const lines = GOODS.filter((g) => state.bag[g.id]);
  $('toBag').textContent = lines.length ? `To the bag, ${money(total())}` : 'The bag is empty';
  $('lines').innerHTML = lines.length
    ? lines.map((g) => `<li><span style="flex:1">${state.bag[g.id]} x ${g.name}</span>${money(g.cents * state.bag[g.id])}<button data-out="${g.id}" aria-label="Take out ${g.name}">Take out</button></li>`).join('')
    : '<li>Nothing in it yet. Go back and add something.</li>';
  $('send').textContent = state.busy ? 'Sending' : `Order for ${money(total())}`;
  $('send').disabled = state.busy || !lines.length;
  $('note').innerHTML = state.note ? `<div class="note">${safe(state.note)}</div>` : '';
}
let timer;
function say(text) {
  state.note = text;
  draw();
  clearTimeout(timer);
  timer = setTimeout(() => { state.note = null; draw(); }, 2500);
}

document.addEventListener('click', (e) => {
  const d = e.target.closest('button')?.dataset ?? {};
  if (d.kind) { state.kind = d.kind; draw(); }
  if (d.add) { state.bag[d.add] = (state.bag[d.add] ?? 0) + 1; say(`${GOODS.find((g) => g.id === d.add).name} is in the bag`); }
  if (d.out) { state.asked = d.out; $('sureText').textContent = `Take ${GOODS.find((g) => g.id === d.out).name} out of the bag?`; $('sure').showModal(); }
});
$('no').onclick = () => $('sure').close();
$('yes').onclick = () => { delete state.bag[state.asked]; $('sure').close(); draw(); };
$('pick').onsubmit = (e) => {
  e.preventDefault();
  state.name = $('name').value.trim();
  $('nameWrong').textContent = state.name ? '' : 'Write a name, so we know whose bag it is.';
  if (!state.name) return $('name').focus();
  state.busy = true;
  draw();
  setTimeout(() => {
    state.busy = false;
    state.bag = {};
    const at = new Date(Date.now() + 20 * 60000).toLocaleTimeString('en', { hour: '2-digit', minute: '2-digit' });
    $('thanks').textContent = `Thank you, ${state.name}`;
    $('when').textContent = `Your bag is ready at ${at}.`;
    draw();
    location.hash = '#done';
  }, 600);
};
$('again').onclick = () => { location.hash = '#order'; };
draw();
</script>
</body>
</html>
```

## What makes it feel real

- What a person typed goes into the page as text (`safe`, `textContent`), never
  as HTML.
- Money is counted in whole cents, dates come from `Date`, both are written
  with `toLocaleString` for the person's language.
- After a change the page says so near the thing that changed, or in the note.
- Deleting asks first or can be undone.
- A phone app has 44 px targets, a desktop page a hover state as well.

## Bigger ones

Keep it one page up to about ten screens. A library helps only when the brief
needs it (a map, a chart): see `references/libraries-and-recipes.md`. Drag and
drop works with pointer events (`pointerdown`, `pointermove`, `pointerup` and
`setPointerCapture`).
