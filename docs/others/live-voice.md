# Live AI for voice calls

Normally a voice call works in steps: your computer turns your speech into text, your usual model
answers, and a voice reads the answer aloud. Live AI replaces those steps with one model that
hears you and speaks back. It can sound more natural.

Live AI is off until you turn it on. It works in Butler (the App's voice call) and in Regent
anywhere (hold **Ctrl + Alt** and talk).

```mermaid
flowchart TD
  Y["You speak"] --> Q{"Is Live AI on?"}
  Q -- no --> L["Your computer turns<br/>speech into text"]
  L --> R["Regent answers.<br/>It can use your screen and tools"]
  R --> S["A voice reads<br/>the answer aloud"]
  Q -- yes --> O["The live model gets<br/>the recording"]
  O -- "it knows the answer" --> A["It answers in its own voice"]
  O -- "something has to be done" --> R2["Regent does it,<br/>with your screen and tools"]
  R2 --> A
```

Two things to know before you choose it:

- With an online model, your voice goes to that provider, and it may cost money.
- A live model answers by itself what it knows. Everything else it passes to the normal Regent: your apps
  and files, the screen and the camera, the web, your reminders and what Regent remembers. Regent acts on
  your own words, written down on your computer, and asks before anything it would always ask about. The
  live model then tells you the result, so with an online model that result goes to the provider too.

The online models haven't been tried with a real account yet. Test yours before you rely on it.

## Turn it on in the App

1. Save a key for the provider in **Settings → API Keys → Live AI**. It is the same key other
   features use, so replacing or removing it changes those too.
2. Open **Settings → Voice → Live AI** and choose a model. `qwen3.8-omni-flash-realtime` also needs
   your workspace ID from Alibaba Cloud's Singapore region.
3. Choose **Allow cloud audio and apply**, if you agree that your voice goes to this provider.
4. Close Butler or Regent anywhere and open it again. It now shows **Cloud audio**.

**Test connection** checks the connection without sending any sound. The provider may still charge
for it. The test says nothing about how good or how fast the voice is.

To turn it off, choose **Off · Standard voice**, apply, and open the call again. If a call is
running, end it to stop it at once.

## Turn it on in the terminal

```powershell
regent voice live list
regent voice live set gemini-live-1 --allow-cloud
regent voice live status
regent voice live off
```

`--allow-cloud` is your yes to sending your voice. If you saved more than one key for a provider,
`--slot 2` picks the second. For the Qwen 3.8 model, add `--workspace <id>`.

`regent voice live test --allow-cloud` checks the connection. It needs a running voice server;
start one with `regent voice serve`. In a chat, write `/voice` where these say `regent voice`.

## Free and offline, with LocalAI

[LocalAI](https://localai.io/) runs the whole call on your own computer. You need no key, it costs
nothing, and your voice stays there.

1. Install LocalAI and make a
   [voice pipeline model](https://localai.io/features/openai-realtime/). It names one model that
   listens, one that thinks and one that speaks.
2. In **Settings → Voice → Live AI**, choose **LocalAI**. Enter its address with the name of your
   model at the end, and choose **Use LocalAI**. In the terminal it looks like this:

   ```bash
   regent voice live set local --address "ws://127.0.0.1:8080/v1/realtime?model=my-voice"
   regent voice live test
   ```

Regent accepts only an address on this computer, because your microphone goes there. The first call
can start slowly while LocalAI loads its models. We have tested this with a stand-in server, and not
yet with a real LocalAI.

Another server that speaks OpenAI's Realtime format may work, if it accepts
`input_audio_buffer.commit` with `turn_detection` off. Speaches and Hugging Face's speech-to-speech
don't yet.

## The models

| Provider | Model | Key |
| --- | --- | --- |
| [OpenAI Live](https://developers.openai.com/api/docs/guides/realtime-websocket) | `gpt-live-1.2`, `gpt-live-1.1` | `OPENAI_API_KEY` |
| [OpenAI Realtime](https://developers.openai.com/api/docs/guides/realtime-conversations) | `gpt-realtime-2.1`, `gpt-realtime-2.1-mini`, `gpt-realtime-1.5`, `gpt-realtime-2` (deprecated) | `OPENAI_API_KEY` |
| [Google Gemini Live](https://aistudio.google.com/docs/live-api/get-started-websocket) | `gemini-live-1`, `gemini-4-live` | `GEMINI_API_KEY` |
| [Alibaba Cloud Qwen Omni, Singapore](https://www.alibabacloud.com/help/en/model-studio/omni-realtime-websocket-access) | `qwen3.8-omni-flash-realtime`, `qwen3.5-omni-plus-realtime`, `qwen3.5-omni-flash-realtime`, `qwen3-omni-flash-realtime-2025-09-15` (legacy) | `DASHSCOPE_API_KEY` |

Which models you can use, and what they cost, depends on your account. Providers also retire models;
see [OpenAI's list](https://developers.openai.com/api/docs/deprecations).

## What is sent, and when

- Regent records one turn at a time, up to 60 seconds. The turn ends when you stop talking or let go
  of the keys, and only then is it sent. The microphone isn't connected to the provider all the time.
  The line itself is opened when you start to talk, without any sound, so the answer comes sooner.
- You can talk over the reply. It gets quieter while your computer checks that it really heard you, then it stops
  and the model gets your new words. Sound that seems to be Regent's own voice from your speakers isn't sent.
- Pictures you drop, paste or pick on a call go to the model as a small copy, if it can see: GPT-Realtime,
  Gemini and Qwen 3.5 and 3.8 can. GPT-Live and LocalAI can't, so Regent looks at them for the model.
  Other files always go to Regent.
- Diagrams appear on the page while the model talks. GPT-Live and LocalAI have Regent draw them.
- Your words are also written down on your computer: as the caption, for Regent when something has to be done,
  and in the call's chat, where you find it afterwards.
- When Regent asks something on a card, tap it or say your answer ("yes", "no").
- The model speaks with a man's voice, like Regent's own default: Meridian or Cedar at OpenAI, Puck at Google,
  Aiden or Ethan at Alibaba. If a provider no longer has that voice, it uses its own. LocalAI's voice is the one
  in your model.
- Each call is its own conversation. After 50 seconds of silence, or when you talk over it, Regent opens a new line
  to the model and tells it the last six exchanges, so it knows what you were talking about.
- If the connection drops, speak again. Regent never sends your recording to another model instead.
- OpenAI's `gpt-live` models
  [don't say when a reply is finished](https://developers.openai.com/api/docs/guides/live-conversations).
  Regent ends the reply after 1.4 seconds of silence, so a long pause can cut it off.
