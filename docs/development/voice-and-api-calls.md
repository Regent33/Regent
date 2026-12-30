# Voice and API calls

Where Regent sends things: chat models, speech, pictures and web searches. Also where each of them is set,
and which code does it.

To set up voice as a user, read [Live voice](../others/live-voice.md) and the [quickstart](../QUICKSTART.md)
first.

## Where the settings are

| File | What is in it |
|---|---|
| `~/.regent/config.yaml` | Everything except keys. Regent refuses the file if a setting has an unknown name |
| `~/.regent/.env` | Keys, one `NAME=value` per line. `regent keys lock` can lock them |

`REGENT_HOME` moves the folder. A variable set in the environment wins over the same name in `.env`.

You rarely need to edit either file. Use the App's Settings, or `regent setup`, `regent model`,
`regent providers`, `regent keys` and `regent voice setup`.

A key goes only to the service it belongs to. A Groq key is never sent to OpenAI, even if the Groq request
fails.

## Chat models

```yaml
providers:
  anthropic:
    kind: anthropic
    api_key_env: ANTHROPIC_API_KEY
    models: [claude-sonnet-5-5]
agents_defaults:
  primary:
    provider: anthropic
    model: claude-sonnet-5-5
```

Under `providers` you give each service a name of your own. `kind` says which service it is. `base_url` is
optional and points Regent at a different address. `agents_defaults.primary` is the model you chat with. If
it doesn't answer, Regent tries the ones in `agents_defaults.fallbacks`.

Regent speaks two languages to models. Anthropic gets its own Messages API. Every other service gets the
OpenAI chat format, which nearly all of them accept. The code is in `regent-providers`, mostly `factory.rs`
and `provider_kind/`.

Servers on your own computer, such as Ollama, LM Studio, llama.cpp and vLLM, need no key.

The gateway for the messaging apps is a separate program with the same engine inside
([ADR-053](../adr/ADR-053-the-gateway-is-the-same-engine.md)). It asks the same model in the same way, and
follows a change of `config.yaml` or of a key while it runs. `gateway.model` gives those chats their own.

## Speech outside calls

This part turns voice notes into text and reads answers aloud. It is off until you turn it on.

```yaml
speech:
  enabled: false
  asr: { provider: local, model: whisper, language: auto }
  tts: { provider: local, model: kokoro-en-v0_19, voice: default, format: opus }
```

ASR is short for automatic speech recognition: speech in, text out. TTS is text to speech, the other way
round.

```bash
regent voice setup       # choose a service, paste a key, turn it on
regent voice test        # try it
regent voice models      # every service you can choose
```

All of them use the same two requests, so a new service is one more row in
[`catalog.rs`](../../src/crates/regent-speech/src/catalog.rs):

| | Request | Contents |
|---|---|---|
| ASR | `POST {base}/audio/transcriptions` | a form with the sound file and the model |
| TTS | `POST {base}/audio/speech` | JSON with the model, the voice and the text |

Set `speech.asr.base_url` or `speech.tts.base_url` to use a server that isn't in the table. A key is only
sent over HTTPS, or to your own computer.

### Voice notes in Telegram

```mermaid
flowchart LR
    Note["Voice note"] --> Get["Download, up to 20 MB"]
    Get --> ASR["Speech to text"]
    ASR --> Turn["Regent answers"]
    Turn --> TTS["Text to speech"]
    TTS --> Reply["Voice reply"]
    Turn -->|"no voice available"| Text["Text reply"]
```

- Regent speaks back only in a chat whose last message was a voice note.
- The note is sent to the service as Telegram delivers it, in OGG format. Regent's own voice server reads
  only WAV, so Telegram needs an online service such as Groq, or a server of your own that reads OGG.
- Voice notes from people you haven't allowed are not transcribed.
- The gateway uses `speech` from `config.yaml`. If `REGENT_SPEECH_BASE_URL` is set, it uses that address
  instead, with `REGENT_SPEECH_API_KEY`, `REGENT_SPEECH_ASR_MODEL` and `REGENT_SPEECH_TTS_MODEL`.
  `regent voice setup` fills these in for you.

## Calls

Butler and Regent anywhere go through the voice server. It listens on `http://127.0.0.1:8000` and only
answers programs on the same computer. It has no web page: a browser gets "not found", and any page but the
App's is refused.

```mermaid
flowchart LR
    Mic["Your microphone"] --> VS["Voice server"]
    VS --> Hear["Speech to text"]
    Hear --> Engine["Its own engine"]
    Engine --> Speak["Text to speech"]
    Speak --> Out["Your speakers"]
```

Without any setup, both ends run on your computer. Parakeet hears English, Whisper hears every other
language, and Kokoro speaks. The first start downloads them.

```bash
regent voice serve       # run the server in this terminal
curl http://127.0.0.1:8000/health
```

You can use an online service for either end, or for the whole call:

| Command | What it changes |
|---|---|
| `regent voice stt` | Who listens. Whisper, NVIDIA, Groq, OpenAI, Deepgram and others |
| `regent voice tts` | Who speaks. Kokoro, ElevenLabs, Cartesia, Fish Audio, Deepgram, OpenAI, NVIDIA |
| `regent voice live` | One model that listens and speaks in a single step, from OpenAI, Google or Alibaba, or LocalAI on your own computer |

These lists are in `regent-speech`, in `call_voices/` and `live.rs`.

The App, the terminal app and the voice server must agree on how a call works, so they share a number
called `CALL_PROTOCOL`. If you change what they send each other, raise it in all of them. CI compares them
with `scripts/tests/verify-versions.py`.

Any program can listen on a port, also a command in the sandbox. So before the App or `regent voice live test` sends
the call token or any sound, it asks the server for a proof: `GET /prove?nonce=<32 hex digits>`. The answer
is the SHA-256 of `regent-voice-server <address> <nonce> <token>`. Only the real server and who may read
`voice-call.token` in Regent's home can work that out, and the sandbox can't read it.

## Pictures

When Regent needs to look at a picture, a video, a scanned page or your screen, it sends it to a vision
model. It picks one in this order:

1. the model you chose with `regent vision set <provider> <model>`, saved as `speech.vision`
2. the environment variables `REGENT_VISION_BASE_URL`, `REGENT_VISION_API_KEY` and `REGENT_VISION_MODEL`
3. your chat model and its service

Step 3 is skipped when you chat with Anthropic directly, because these requests use the OpenAI format.
Regent then asks a default model at OpenRouter, if you have a key saved for it. Without one, choose a
vision model yourself.

`regent vision point <provider> <model>` sets a separate model for finding things on the screen.

Older config files also have `input_mode` and `download_timeout` under `speech.vision`. They never did
anything. Regent still opens such a file, ignores the two, and leaves them out when it saves.

## Everything else

- Connectors are MCP servers, programs that give Regent extra tools. They are saved under `mcp` in
  `config.yaml`. Add them in Settings or with `regent mcp`. A tool that can change something asks you first.
- Web search uses Tavily, Brave, Exa, SerpAPI or Google, whichever has a key saved. Without a key it uses
  DuckDuckGo. The code is in `regent-tools`, in `search_providers/`.
- Pictures, clips, music and sounds are set with `regent generation`. The code is in `regent-tools`, in
  `generation/`.
- Regent may fetch a web page only from a public address. Addresses inside your own network are refused.
- Keys are taken out of logs before a line is written.
