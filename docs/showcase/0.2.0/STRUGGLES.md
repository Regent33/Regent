# What went wrong

Regent 0.2.0 has about 285 fixes in it. These are the ones worth telling, with what we measured.

## It answered "how are you?" with a flowchart

![Boxes in a column that spell out a greeting](images/bug-greeting-diagram.png)

Regent draws diagrams while it talks, and small talk was never meant to get one. But "Hey Regent, how are
you doing?" has a name in it, so Regent took it for a request, and "how are" for a wish to have something
explained. Then a helper in the App put each sentence of the friendly answer in its own box. The name now
belongs to the greeting, also when speech recognition hears "Regents" or "Region".

## The drawing that never finished

![A diagram of an engine of which only two lines were ever drawn](images/bug-half-drawn-engine.png)

Diagrams started again and again while Regent spoke. One answer rebuilt its picture 13 times in 10
seconds, so only the first two strokes ever showed. Every new word of the caption wrote the same picture
into the page again. Our screenshots had looked fine, because a still picture can't show that something
is frozen.

## It pointed at the wrong tab

"Where is the File menu?" sent the arrow a tab or two away. On our own screenshots the picture model was
224 pixels off on average. Two closer looks brought that down to 62, and took 5 to 15 seconds. The model
was the cause: it saw a small, blurred copy of the screen. A model that is good at positions landed
within 4 pixels on the same screenshots, so pointing can now have a model of its own.

## Answers took up to 30 seconds

Chat, terminal and calls were all slow, and we first suspected our own code. Regent reaches most models
through OpenRouter, which had 34 hosts for the one we used and picks the cheapest. We replayed one real
question: 16 to 20 seconds on the cheapest host, about 2 on the fastest. Regent now asks for the fastest.
Small talk went from 10 to 30 seconds down to 1.4 to 4.6.

## Half of its clicks were refused

Regent checks which window is at a spot before it clicks there. On a screen scaled to 150%, it worked
out the spot in real pixels and then asked Windows in scaled ones. Of 896 places we tried inside a
window, 507 were refused: all of the right and lower part. Now none are.

Clicks were also slow. Each one started PowerShell first, which took 516 to 1,122 milliseconds. Talking
to Windows directly takes about 1.

## It went in circles

Asked to restart its voice engine, Regent thought for 54 rounds, then 88, and never answered. It had
loaded the same tool 76 times in one turn. A freshly loaded tool only showed up in the next turn, so the
model kept loading it. Tools now show up at once, a repeated lookup isn't run twice, and a turn that only
repeats itself ends with an honest answer about what is in the way.

## It could change the settings that guard it

Regent has a tool to manage itself. In 0.1.6 that tool could also turn off the questions that protect
you. Now the settings that keep you safe are yours alone, and a script can't get around that. The same
review closed several other doors: pages that try to plant memories, programs that could read your API
keys, and strangers in a chat app who could approve their own actions.

## Edits failed on Windows

Windows ends each line of a text file with two characters, and most models write one. Edits of more than
one line answered "not found" on text that was right there. Regent now looks for an exact match first,
then tries again with the file's own line endings.

## "Missing or wrong call token"

![The call page showing the message "missing or wrong call token"](images/bug-wrong-call-token.png)

A call failed while the status bar said the voice was ready. An old voice engine from an earlier version
was still running, and the App had politely reused it. Every part now says which version of the call it
speaks, and an old one is replaced.

## Nobody had ever built the App on Linux

The terminal version worked on Linux, and nobody had checked the App. When we set up three Linux systems
in December, it didn't even compile. It does now, and it runs on Ubuntu 24.04, Ubuntu 26.04 and Fedora 45.

![The Regent App on a Linux desktop](images/linux-app.png)

## Every document looked the same

Ask for a price list or a school report, and you got the same grey boxes and badges. Our own base style
was the reason: it offered those parts ready made, so every model used them. Now Regent designs from the
subject, and the boxes are gone.

## 303 gigabytes of leftovers

Testing many versions side by side filled a disk with build files, and we deleted
303 GB of them. Builds now take turns, too: when several ran at once, the computer ran out of memory, and
the errors looked like broken code.

## Not solved yet

- An answer on a call should start within 350 milliseconds. It doesn't yet.
- Some programs, such as Rust's Cargo, can't start inside the Windows sandbox.
- A song made on our own computer ran out of memory. A video clip did too, until we switched off one
  memory setting in ComfyUI.
- Nobody has tried the App on a real Mac.
