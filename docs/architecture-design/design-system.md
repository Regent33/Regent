# Regent design system

This page describes how the Regent App looks, moves and talks. Use it when you build a new screen,
or when you want the same style in another app.

Checked against the code on 2026-12-24, after the redesign. Paths start at
`src/regent-app/Desktop/` unless they begin with `src/`. If this page and the code disagree, the
code is right, so please fix the page.

| What | Where |
|---|---|
| Colours and shadows | `app/tokens.css` |
| Fonts, corners, base rules | `app/globals.css` |
| The window, glass, teal pearl, REGENT | `app/paper.css` |
| Pop-up motion, soft edges | `app/popups.css` |
| Calls, splash, effort slider, shades | `app/call.css`, `splash.css`, `effort.css`, `brand.css` |
| The dots | `shared/ui/dots/` |
| Components | `shared/ui/` |
| Words | `shared/i18n/en/` |

The App uses React 19, Tailwind CSS 4 (there is no `tailwind.config`) and Tauri 2.

## 1. Principles

1. **One sheet of paper.** Every page lies on the same dotted paper, white or near black. The dots
   turn from one page's picture into the next.
2. **Dots make room for words.** They fade out softly before a line of text. Nothing you read has a
   dot behind it.
3. **No hard edges where things meet.** The open tab is one piece with the paper. What scrolls fades
   at its edges. Panels slide under each other.
4. **Teal goes, black is yours.** Teal is for what starts something or is on. Black is for what you
   picked or said. Nothing else gets a colour.
5. **Text is easy to read.** Every text colour has a contrast of at least 4.5:1 (WCAG AA).
6. **REGENT appears once.** The large word is only on the page for a new chat.
7. **Words are plain.** See [Voice and copy](#12-voice-and-copy).

## 2. Colour tokens

A *token* is a named value. You define it once as a CSS variable, and Tailwind turns it into classes.

```mermaid
flowchart LR
    root["tokens.css: --well"] --> theme["globals.css, @theme inline: --color-well"]
    theme --> use["bg-well"]
    dark["Dark blocks: a new value for --well"] --> root
    use --> comp["Components"]
```

### Paper, panes and fields

| Token | Light | Dark | Use |
|---|---|---|---|
| `--paper` | `#fcfcfb` | `#121211` | Pages, cards, files. `--bg` and `--surface` are the same. |
| `--surface-raised` | `#fefefd` | `#1d1d1b` | The rare thing that stands above paper |
| `--win` | see-through grey | see-through black | The window around the paper |
| `--pane` | see-through white | a hint of light | Chats panel, side panes |
| `--float` | 80% paper | 84% | The message box, the bar of a call |
| `--sheet` | `#f7f8f7` | `#1f1f1d` | Pop-ups: always solid, whatever moves behind them |
| `--well` | 5% black | 5.5% white | A field or a track, sunk into its surface |
| `--sel` | 76% white | 11% white | The row you are on, in the menu and lists |
| `--hover` | 5.5% black | 6.5% white | Under the pointer |

`--win`, `--pane` and `--float` are see-through only while the desktop really shines
through (Settings, Appearance, "Frosted glass", Windows 11 from the 2022 update on). Everywhere else
they turn into the solid pair `--solid-win` and `--solid-pane`. The same happens when the computer
asks for less transparency.

`--sel` is nearly invisible on light paper. There, use `bg-well` or `bg-hover`.

### Text and lines

| Token | Light | Dark | Use |
|---|---|---|---|
| `--text-primary` | `#171918` | `#ecebe6` | Body text, titles, the row you are on |
| `--text-secondary` | `#434745` | `#c0bfba` | Descriptions, resting rows and buttons |
| `--text-tertiary` | `#626664` | `#989792` | Hints, times, group names |
| `--stroke-primary` | `#bcc0be` | `#474743` | The strongest line. Also the dot of something that is off. |
| `--stroke-secondary` | 19% black | 18% white | Fields, second buttons |
| `--stroke-tertiary` | 10% black | 10% white | Around a card, between parts of a page |

Tertiary is 5.8:1 on light paper and 4.9:1 on the panels. Don't add a lighter one.

### Teal, black and red

| Token | Use |
|---|---|
| `--accent` | Links, focus ring, the icon of the page you are on |
| `--sea` (class `sea`) | Teal pearl behind words: the main button. White on it is at least 4.5:1. |
| `--sea-foam` (class `foam`) | Teal pearl behind a lone sign: Send, Stop, a switch that is on |
| `--accent-fill` | Plain deep teal, 4.86:1 with white. The ground under the pearl. |
| `--jet`, `--on-jet` | Your messages, the filter you picked |
| `--danger` | The one red: errors, and buttons that delete |

`sea` and `foam` turn a little under the pointer, as mother-of-pearl does in the light. Use the
classes, not the variables, and never put words on `foam`.

The effort slider has colours of its own (`--effort-…`): water up to High, a blue beam for XHigh, a
gold one for Max, silver strands for Ultra.

### Light and dark

People choose Light (the default), Dark or System in Settings, Appearance. The CSS picks the values
in this order:

1. `:root` holds the light values.
2. `@media (prefers-color-scheme: dark)` with `:root:not([data-theme])` follows the computer when no
   theme is set.
3. `:root[data-theme="dark"]` is the person's own choice and always wins.

The choice is saved in `localStorage` as `regent.theme` (`shared/state/theme.ts`). A small script in
`index.html` applies it before the first paint, so the App never flashes the wrong theme.

### Add a token

1. Declare it in all three blocks of `app/tokens.css`.
2. Map it in `@theme inline` in `app/globals.css`.
3. Add its name to a list in `app/tokens.test.ts`. The test checks only the names in those lists.

## 3. The dotted paper

`DotPaper` is mounted once, in the `Shell`. A page says which picture it wants, and marks the words
the dots must step aside for:

```tsx
export function MyPage() {
  usePaper('paper');
  return <h1 data-words>Schedule</h1>;
}
```

`PageFrame` does both for you, so a normal page needs neither.

| Picture | Where |
|---|---|
| `paper` | Most pages: small dots everywhere, except where words are |
| `margins` | A chat or a timeline: dots only left and right of it, fading inwards |
| `face` | A portrait: him or her on a call (`shared/ui/dots/him.ts`, `her.ts`), and him on new chats if you switch it on |
| `none` | No dots |

- The graphics card draws the dots, and only while something moves.
- A click on empty paper sends out one ring. While Regent works, rings run out from the message box.
- Settings, Appearance, "Dots" makes them stand still or takes them away. Reduced motion makes them
  stand still too.
- On a call, Regent's own drawn mouth moves with his voice. Never draw a second one.
- Class `on-paper` puts a soft patch of paper behind words where `data-words` can't reach.

## 4. Typography

| Role | Font | Notes |
|---|---|---|
| Display | Chorus, then a condensed fallback | `public/fonts/CHORUS-BLACK.otf`, weight 900, `size-adjust: 115%`. Freeware, commercial use allowed. |
| Body | Archivo, then the system font | `public/fonts/Archivo-latin.woff2`, weights 100 to 900, SIL Open Font License |
| Code | Tailwind's `font-mono` | 12px in the terminal and the editor |

Chorus is for REGENT and nothing else. Archivo has every weight between 100 and 900, and the App
uses the ones in between.

| Role | Classes |
|---|---|
| REGENT | `.wordmark`, 96 to 176px |
| Page title | `text-[35px] font-[640] tracking-[-0.028em]` |
| Settings title | `text-2xl font-[640] tracking-[-0.022em]` |
| Part of a page | `text-[17px] font-[620]`, in Settings `text-[15px] font-[620]` |
| Name of a setting | `text-sm font-[580]` |
| Chat | `text-[14.5px] leading-[1.62]` |
| Body | 13.5px, the size of the window |
| Description, row, group name | `text-[13px]` |
| Status line, hint, small button | `text-xs` |

There are no small capitals above headings, and nothing is smaller than 11px. Headings in a model's
reply are drawn one step smaller, so an answer never shouts over the page.

## 5. Size and layout

| Part | Size |
|---|---|
| Window | 1280 × 800, at least 940 × 600, with no system frame |
| Tabs, status line | 40px, 28px |
| Menu | 206px. At 1180px and below 56px, icons only. |
| Chats panel | 256px, or as you drag it, 200 to 460px. The chat always keeps its room. |
| Page | up to 1060px (`max-w-265`), 44px at the sides |
| Chat, message box | 700px (`max-w-175`), 768px (`max-w-192`) |
| Files beside a chat | 360px, or 520px when a file opens them. The chat always keeps 560px. |
| Settings, Skills | A window over the page, with a paper card in it |

Below 1450px the Chats panel steps aside while the files are open, and comes back after.

| Corner | Use |
|---|---|
| `rounded-sm` (6px) | Icon buttons, small marks |
| `rounded-md`, `rounded-lg` (9px) | Buttons, fields, chips, rows |
| `rounded-xl` (12px) | Cards |
| `rounded-2xl` (14px) | The paper, panels, pop-ups, the message box |
| `rounded-full` | Switches and status dots only |

A field is a well with a line: `bg-well shadow-[inset_0_0_0_1px_var(--stroke-secondary)]`. The line
turns teal while you type.

| Shadow | Use |
|---|---|
| `--shadow-elev` | Pop-ups, through the class `pop-sheet` |
| `--shadow-prompt` | Bars that float over the paper, through `glass-bar` |
| `--shadow-thumb` | The picked part of a segmented control |

Layers: `z-10` inside a panel, `z-20` pop-ups, `z-50` dialogs and overlays, `z-[60]` shortcuts,
`z-[70]` and `z-[80]` splash and start-up errors, `z-[100]` the right-click menu. An `Overlay` is
drawn straight into the page's body, so a panel can't cut it off.

## 6. Motion

Pop-ups grow out of the thing you clicked, with a small spring, and shrink back in 150ms.

| Class | For | Opening |
|---|---|---|
| `pop-menu`, `pop-spring`, `pop-dialog` | Menus, popovers, dialogs, overlays | From half size, 500ms spring |
| `pop-panel` | Side panels | Slides in 24px, 500ms spring |
| `pop-page` | Pages and Settings sections | Rises 10px, 500ms spring |
| `pop-scrim` | The dim layer behind a dialog | 200ms fade |
| `soft-ends` | Anything that scrolls | Its edges fade while there is more to see. No script runs. |

- **Panels.** The menu slides out at the window's edge, and the Chats panel slides under the menu
  (320ms). Resizing the window never animates.
- **Curves.** `--ease-spring` for things that open, `--ease-pop` for every Tailwind transition,
  `--ease-glide` for things that slide in from an edge.
- **Closing.** `shared/ui/usePresence` keeps a pop-up on screen while it closes and sets
  `data-closing`.
- **Press.** Every button shrinks to 97% while it is held.
- **Working.** `Wave` is a small patch of dots with a wave in it. `Skeleton` stands where something
  will be, in its size.
- **Soft edges with a floating bar.** `--soft-under` says how much of the bottom lies behind it. A
  chat sets it from `--dock`, the measured height of the message box and what stands on it.
- **Reduced motion.** Springs, slides, dots and the mouth stop. Plain fades stay.

Animate transform and opacity, never layout. GSAP and react-spring appear only in Butler.

## 7. Interaction and focus

- **Focus ring.** One rule in `globals.css` draws a 2px teal ring on links, buttons and selects.
  Don't add your own.
- **Disabled.** `opacity-50` and no pointer events.
- **Tooltips.** Use the browser's own `title`. An icon-only button needs the same text in
  `aria-label`.
- **Scrolling.** The window itself never scrolls, only the panels inside it.
- **Right click.** The App's own menu replaces the system one. Items that don't apply are greyed out,
  never hidden.

| Shortcut | What it does |
|---|---|
| `Ctrl/⌘ K` | Search everything: pages, settings, and chats by their words |
| `Ctrl/⌘ N` | New chat |
| `Ctrl/⌘ B` | Fold the menu |
| `F11` | Full screen |
| `Ctrl Tab` | Switch chat |
| `Ctrl/⌘ F` | Find in the chat |
| `Esc` | Close what is open |
| `Shift ?` | Show the shortcuts |

The list comes from `shared/state/keybinds.ts`.

## 8. Icons

Each icon is a small SVG component named `<Name>Icon`. New ones come from
[Tabler Icons](https://tabler.io/icons) (MIT). Copy the paths into `glyph(...)`, as
`shared/ui/iconsShell.tsx` does. Don't draw your own.

- The box is 24 × 24, with no fill, a `currentColor` line and round ends.
- The normal size is `size-4`. Use `size-3` for small arrows and `size-3.5` inside rows.
- An icon takes the colour of the text around it.

## 9. Components (`shared/ui`)

| Component | Use | Worth knowing |
|---|---|---|
| `PageFrame`, `PageHead` | A page and its parts | Brings the paper, the title and the soft edges |
| `Button` | Every button | Pick a `variant` and a `size`. Never override its padding or colour. |
| `Chip` | One of a row of filters | The picked one is black |
| `Segmented` | 2 to 5 choices, one picked | A native radio group |
| `Switch` | On or off | Always pass `label` |
| `Checkbox` | One of a list | `some` draws a dash: only part of what it stands for is on. Pass `label` when no words stand beside it |
| `SearchField` | The only search input | |
| `ListRow` | Rows in lists and Settings | `active`, `dense` |
| `Popover` | A button with a floating panel | `side`, `align`, `width`. Turns round where it would be cut off. |
| `Overlay`, `Pane` | A window over the page, and the paper card in it | `onClose` |
| `ConfirmDialog` | Yes or no before deleting something | Cancel has focus |
| `EmptyState`, `ErrorState`, `Loader`, `Skeleton` | Nothing here, something failed, working | Never build your own |
| `Markdown` | A model's reply | Uses the tokens |
| `Transcript`, `MessageRow`, `ToolRow` | The chat | `items`, `busy` |
| `TurnToolsContext` | What a page lets you do with its turns: edit, ask again | `ready`, `mine`, `edit`, `again` |
| `ThinkingRow` | What the model thought: one quiet, folded row above the answer | Opens while it thinks too |
| `PathText` | Text with clickable file paths | Links only files that exist |
| `QuestionCard` | A question from Regent in the chat | Works from the keyboard |
| `EffortPill`, `EffortCard` | How hard the model should think, from Low to Ultra, and the Thinking switch | In `effort/` |
| `GlassShades` | Regent's sunglasses | `px`, `sweep`, `float` |
| `AgentCharacter`, `NamedCharacter` | The small figure of an agent | At least `px={2}`, smaller is a blob |
| `ContextMenuHost` | The right-click menu | Mounted once |

### Button

| Variant | Use |
|---|---|
| `default` | The one main action in a view, in teal pearl |
| `secondary` | Other actions, with a line around them |
| `ghost` | Toolbar and icon buttons |
| `text`, `textStrong` | Actions inside a line. `textStrong` is underlined. |
| `danger` | Confirming a delete |

Sizes are `default`, `sm`, `icon` and `iconSm`.

## 10. Patterns

- **App frame.** The menu, the Chats panel (only on Chats), then tabs, paper and one status line.
- **Page.** A title, one line about it, at most one main button, then the content.
- **Settings row.** Name and one sentence on the left, the control on the right. No lines between
  rows.
- **Card on paper.** `rounded-xl bg-paper` with `inset 0 0 0 1px var(--stroke-tertiary)`.
- **Black card.** `card-night`, once on a page: Regent's own card on Agents.
- **Status line.** Plain words in sentence case. A dot only for the gateway and the voice, where it
  says something.
- **Error banner.** `role="alert"`, what failed, and what to do.
- **Search everything** (`CommandPalette`). 580px wide, 12% of the window down from the top. Chats
  come last, under their own heading, with the words that were found in them.
- **Buttons under a message** (`TurnRow`, `TurnButton`). 28px signs in the third text colour, with
  their name for screen readers. Under the newest answer they always show; under older messages
  they come with the pointer or the keyboard, and their room is kept, so nothing moves. After an
  error, Try again carries its word.
- **Names, not ids.** `modelName` for models, `toolName` for steps, `plainName` for skills. The
  exact id goes into the title that shows when you point at it.
- **Groups.** A group needs at least two members. What stands alone goes under "Other".

### Diagrams (`shared/diagram`)

Regent draws 210 kinds of diagram, all in the paper's own dots. They stand on the page itself: no
box, no frame, no background.

- **Four tones and no more**: ink, soft, teal and paper, read from the colour tokens. Teal marks what
  the diagram is about. Never tell two things apart by colour alone; name them.
- **One grid.** Dots stand on a grid of 8, so neighbours never clash. The sheet measures itself, and
  nothing can be cut off.
- **Words are real text** over the dots, at least 11.5px at the size they are shown.
- **Movement explains.** Blood runs through the heart, a signal along the arrow. Under reduced motion
  everything stands still, and what is out of sight isn't drawn.
- **The drawing does the sums.** The model gives what it was asked about, and the code works out the
  rest: a sort really sorts, an epidemic really spreads.

To add a kind: its fields and check in `kinds/`, its drawing in `print/` (or `space/` for one that can
be turned), a sample in `tests/`, and a line in `src/shared/contracts/diagrams.txt`, from which Regent
learns that it exists. A test fails when one of them is missing.

## 11. Brand

- **REGENT.** In Chorus, black on light paper, pearl on dark. A band of light crosses it every 6
  seconds. Under the pointer the letters open into dots. "Built to serve." stands below it.
- **App icon.** The black-and-white portrait on a dark rounded tile, in `src-tauri/icons/`. The
  originals are in `assets/branding/`, described in its
  README.
- **Regent's picture.** Beside his name: the glasses on a pale tile, or the app icon. People choose
  in Settings, Appearance.
- **The shades.** A pair of black glass sunglasses, 26 × 8 pixels. In a new chat they stand behind
  the message box, and dive away when you write to Regent.
- **On a call.** The dotted face, or the voice animation alone. Never both. The face goes with the
  voice, a woman's or a man's, unless Settings, Appearance says always him or always her. What is said
  has no box: paper and face fade out toward it (`said` in `shared/ui/dots/pictures.ts`).
- **Start-up.** The shades bounce in, then slide down so a pair of eyes can look over them. The dots
  around them breathe, give way where the shades land, and stir where the eyes look
  (`app/presentation/splashField.ts`).
- **Agent characters.** Twelve glass bodies (a teapot, a crown, a key and so on), eight colours and
  eight faces. An agent gets a look from its name until you pick one or draw your own. Your choice
  stays on this computer (`shared/state/agentLooks.ts`).
- **Regent anywhere.** A dark see-through pill, 36px tall, with the shades on its top edge. It shows
  what Regent is doing and always ends in a white stop button.

## 12. Voice and copy

All text lives in `shared/i18n/en/` and is read with `t()`. Components hold no text of their own.

- Use sentence case everywhere: "New chat", "Copy path", "Gateway ready".
- Buttons are 1 to 3 words, with no full stop. Hints are full sentences.
- No exclamation marks and no long dashes. Leave out "please", "sorry" and "successfully".
- Use `…` for something in progress and `→` for a path in Settings.
- Name Regent as the one who acts: "Regent has a question".

| Situation | Pattern | Example |
|---|---|---|
| Error | What failed, why, what to do | "Another app is using the microphone. Close it and try again." |
| Empty | What will be here, and how it gets here | "No servers yet. Add a custom server or choose a connector below." |
| Confirmation | A question that names the action | "Delete this file?" |
| Running job | "Stop", never "Cancel" | "Stop" |

Say what is true. A cancelled job never reads as done, and a known limit is said out loud.

## 13. Accessibility checklist

- [ ] Text uses one of the three text tokens.
- [ ] Every icon-only button has `aria-label` and `title`.
- [ ] Choices are real radio buttons or checkboxes, or have the right role.
- [ ] Every `Switch` has a `label`.
- [ ] A dialog has `role="dialog"` or `"alertdialog"`, has `aria-modal`, and closes on `Esc`.
- [ ] Loading is `role="status"`, an error is `role="alert"`.
- [ ] Movement sits behind `motion-safe:` or a `prefers-reduced-motion` rule.
- [ ] The page works at 940px wide, in both themes.

## 14. Use this system in another app

1. Copy `public/fonts/` with both licence files.
2. Copy `app/tokens.css`, `app/popups.css`, the `@font-face`, `@theme inline` and base rules from
   `app/globals.css`, and what you need from `app/paper.css`.
3. Copy the theme script from `index.html`, and `shared/state/theme.ts`.
4. Copy the components you need from `shared/ui/`. The dots are in `shared/ui/dots/` and need WebGL.
5. For another brand, change the accent tokens, `--sea`, `--sea-foam` and the fonts. Check the
   contrast again.
6. Copy `app/tokens.test.ts` and list your own tokens in it.

Regent Setup, the Windows and Linux installer, has no design of its own. It takes the App's CSS files
and `shared/ui` as they are. Only its window, and REGENT coming off the press while it installs, are
in `src/regent-app/Installer/app/setup.css`.

## 15. Known gaps

The code breaks its own rules in these places. Fix the code, and keep the rules.

- Some colours are written directly: Regent anywhere, the effort beams, the maps, the terminal, the
  splash eyes, the amber dot for "warming up", and the few Mermaid diagrams Regent can't read itself.
- Older icons in `shared/ui/icons.tsx` were drawn by hand, before Tabler.
- A few longer texts in Settings, Voice are still written in the component.
- The arrow keys don't work in the right-click menu.
- Shortcuts are written in different ways: `Ctrl/⌘ K`, `Ctrl B`, `Ctrl + Alt`.
- `index.html` has no favicon.
