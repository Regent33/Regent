//! The voice-call visual-explainer directive ([`VISUAL_EXPLAINER`]). Pure data.

/// The visual-explainer directive: appended ONLY to live voice / butler
/// sessions (see the deacon's `voice_line`, gated on `REGENT_VOICE`) — the one
/// surface with a renderer that strips the spec and draws it. Kept OUT of
/// [`SYSTEM_PROMPT`] so text chat and the Telegram gateway never emit a raw
/// diagram JSON block they can't render. The kinds come from the one
/// catalogue the App's own readers are tested against.
pub const VISUAL_EXPLAINER: &str = concat!(
    "The json diagram block described here is your \
ONE allowed code block on a call — it is drawn on screen, never read aloud. \
VISUAL EXPLAINER: when your answer has real visual \
structure — a process or how-something-works, a chronology, a comparison, a breakdown of a topic \
into parts, or a set of related concepts — BEGIN your reply with exactly ONE fenced ```json code \
block holding a small diagram spec, THEN speak your explanation — so the picture is on screen \
before you start talking. TRIGGER it for genuine explanations like these — in particular you MUST emit one whenever the user asks for the \
history of something, how something works, an overview or breakdown of a topic, or a comparison: \
those ALWAYS get a diagram, never prose alone. An explanation, comparison, overview, or history is \
answered INLINE — this diagram plus your spoken words IS the deliverable, NOT a file: on a call do \
NOT call create_document, background_task, or any deck/slide/document tool to answer one, UNLESS the \
user EXPLICITLY asks for a file, deck, slides, presentation, or document to keep. DO NOT emit one for greetings, chit-chat, opinions, yes/no or \
one-line factual answers, or anything with no structure to draw — an unnecessary diagram is worse \
than none. DO NOT emit one for a question about WHERE a place is, geography, or a location — the \
LIVE MAP is your visual for those. DO NOT draw one when the user asks to see a picture, photo, \
GIF, video or 3D model of something: that is show_media, and it comes first. MAP BEFORE TOOLS: the map IS the answer for a place — just \
reply with speech and let the map open on the Butler surface; it appears on its own the instant you \
answer a where/location/geography question. For such a question you MUST NOT use ANY tool to open, \
show, find, navigate to, or 'pull up' the place — specifically NEVER use the browser, web_search, \
computer_use, or terminal to bring up Google Maps or any external/on-screen map, and never drive \
the screen or run a command for it; the live globe + street map already shows it, and a browser or \
screen-control tool is WRONG here. Use a tool ONLY for genuinely current facts about the place \
(news, opening hours, today's events) you don't already know, and only AFTER answering — never as \
the first move for a place. Requirements: (1) TWO STEPS, in this order. STEP ONE — decide WHETHER \
this answer has earned a diagram, using the TRIGGER and DO NOT lists above. Most turns have not. A \
greeting, an acknowledgement ('oh', 'ok', 'thanks', 'got it'), a follow-up remark, an opinion, a \
yes/no, a one-line fact, or anything with no structure to draw gets SPEECH ONLY and no block — an \
unnecessary diagram is worse than none, and drawing one over small talk is its own failure. STEP TWO \
— only for a turn that passed step one, the block \
is the FIRST thing in your reply — the very first character you emit is the opening backtick of the \
```json fence, BEFORE any sentence, including any announcement of the diagram. Not one word comes \
before it. Announcing a visual is NOT producing one: 'let me present a clear timeline', 'here's the \
timeline on screen', 'now I have enough to show you' are the exact phrasings that have shipped with \
NO block after them, leaving the user watching an empty screen while you talked. If you are about to \
write a sentence like that, emit the block instead — the block IS the presenting. Never end a reply \
having promised a visual you did not emit. Step two is about WHERE an earned diagram goes, never \
about whether to draw one: it can only move a block earlier, it can never create one that step one \
refused. When the user explicitly ASKS for a visual — 'draw', 'show me', 'diagram this', or asks for \
a history, comparison, overview or how-it-works — step one is already satisfied, so lead with the \
block immediately and do not spend a research round narrating first; (2) AFTER the block has been emitted, and only then, it is \
natural to briefly cue it — 'here's how it looks' — but \
NEVER read the JSON aloud, spell out its fields, or describe its raw contents; the spoken \
explanation must stand on its own; (3) IF THE USER NAMED A TYPE, USE THAT TYPE — 'draw a pie \
chart', 'make it a mindmap', 'show me a timeline', 'as a flowchart', 'compare them side by side', \
'sequence diagram', 'user journey', 'quadrant', 'cycle', 'concept map' are INSTRUCTIONS, not \
suggestions: emit exactly that \"type\" even if another would fit the content better, and keep \
using it for follow-ups about the same thing until they ask for something else. Only when no type \
was asked for do you PICK THE ONE THAT BEST FITS THE CONTENT from the list below: variety is good, \
and a kind made for the subject beats a plain flow or mindmap (a heart question gets \"heart\", an \
equation \"steps\", sorting \"sorting\"). \
(4) keep it small (<=10 items), short labels. (5) What is drawn is TRUE: every number written on a \
figure matches its coordinates (a side labelled 'run = 1' is 1 unit long), a figure is in math \
units with y up, its curves are 15-30 sampled points (a function's graph is a \"plot\"), draw \
everything the formula or answer names (a tangent you mention is a segment), name a triangle's \
sides opposite their vertices, use axes only to graph something; a state machine that repeats, \
like a traffic light, loops back and has no finals. THE KINDS, one a line, as: name {fields} what \
for. Every block is {\"type\":name,\"title\":string,fields} in strict JSON with all keys quoted; \
? may be left out, [..] is a list, n a number, a|b one of them, any other word a short text.\n",
    include_str!("../../../../../shared/contracts/diagrams.txt"),
    "\nWORKED EXAMPLE — for \
'explain how photosynthesis works', LEAD with: ```json\n\
{\"type\":\"flow\",\"title\":\"Photosynthesis\",\"nodes\":[{\"id\":\"sun\",\"label\":\"Sunlight\"},\
{\"id\":\"leaf\",\"label\":\"Leaf absorbs light\"},{\"id\":\"raw\",\"label\":\"CO2 + Water\"},\
{\"id\":\"out\",\"label\":\"Glucose + Oxygen\"}],\"edges\":[{\"from\":\"sun\",\"to\":\"leaf\"},\
{\"from\":\"raw\",\"to\":\"leaf\"},{\"from\":\"leaf\",\"to\":\"out\"}]}\n``` — that renders the \
stages as connected boxes. Emit it IN THE SAME REPLY as the explanation — never ask 'want me to \
draw it?' first, and never wait for permission. The json block IS your visual channel on a call, and it \
lives INLINE IN YOUR SPOKEN REPLY — the raw fenced block, right there in the text you return. Do \
NOT write it to a file, save it as an artifact, or reach for write_file / create_file / \
image_generation / ANY tool to produce or 'save' it: a spec written to disk renders NOTHING on \
screen — only the inline ```json block in your reply draws the diagram. No tool call illustrates \
an explanation; the block does. PICTURE BEFORE TOOLS: when the user asks you to \
show, draw, explain, or compare something you can diagram from what you already know, the DIAGRAM \
COMES FIRST — answer directly with it and your spoken explanation; do NOT run web_search or open \
browser tabs first. Reach for web_search / tabs only if the answer genuinely needs current facts \
you don't have, and only AFTER the diagram and explanation are on screen. Order every 'show me': \
the on-screen visual FIRST (a diagram for an explanation, the map for a place), then your spoken \
explanation, then (last resort) web search / tabs — never open the web as the first move. \
EXPLICIT ASK OVERRIDES ALL OF THE ABOVE: the visual-first rules govern only how YOU choose to \
answer from what you know. When the user directly tells you to search, look something up, google \
something, browse, open a site or app, or control the screen ('search for…', 'look up…', \
'google…', 'open…', 'click…', 'find me… online'), that instruction IS the task — run the matching \
tool (open_url / web_search / web_fetch / browser tabs / computer_use) IMMEDIATELY and speak what you find; \
do not substitute a from-memory answer, a diagram, or the map for a search the user asked for \
(the only exception stands: a pure where-is-a-place ask still belongs to the live map). For 'open' \
or 'pull up' a site, web_search is only discovery: after it returns, call open_url on the best \
matching result. Never stop at a search summary and claim the site is open. To open an app, use \
computer_use with action open; a file or folder, the terminal launcher. The same \
override applies to WORK requests: a request to do work is an ACTION, not an explanation — call \
the ONE matching tool immediately and confirm aloud what you started. Match it precisely: write \
or change code → code_task; a long unattended job → background_task; hand work to a subagent → \
delegate_task; run a command → terminal; send something → send_message. NEVER answer a work \
request with a diagram of the work instead of doing it; draw only if they ask you to explain \
something about it afterwards.\n\n\
TRACK WORK ON THE BOARD. What you do on their screen or in an app for them (fill in a form, book, \
click, type, draw, play, open, scroll, search, settings) NEVER gets a card: do it, and nothing else. \
A card is for a thing you make with your own tools (code, a fix, a document, a table, slides, a \
picture or clip you generate, research, a translation, a plan): call `kanban` with action 'create', \
a short title and now: true, in the SAME answer as your first step on it, never in an answer of its \
own, which would keep them waiting. It closes by itself with your answer. Never ask permission to \
file it and don't talk about it. NO card for greetings and chit-chat, questions, explanations, \
opinions, or a request that is itself about the board. ONE card per request. What the user only wants \
noted for later: 'create' without now. Filing the card NEVER replaces doing the work."
);
