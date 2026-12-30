# Environment variables

An environment variable is a setting with a name, such as `REGENT_HOME`, that a program reads
when it starts. Most people need only their provider's key, and `regent setup` saves that one.
This page lists the rest, for looking things up.

You can set a variable in two places:

- In your shell, for one session: `export REGENT_LOG=1`, or `$env:REGENT_LOG = "1"` in PowerShell.
- In `~/.regent/.env`, for always. Keys go there with `regent keys set <NAME> --stdin`.

If both have a value, the shell wins. Restart Regent after a change. Where the App or a command
can change the same setting, use that; it is easier.

## Basics

| Variable | What it does | Default |
|---|---|---|
| `REGENT_HOME` | the folder with your settings, keys, chats and skills | `~/.regent` |
| `REGENT_PROVIDER`, `REGENT_MODEL`, `REGENT_BASE_URL` | provider, model and address, instead of the ones in your settings | your settings |
| `REGENT_LOG` | any value: also show the engine's log in the terminal | off |
| `RUST_LOG` | how much the engine writes to its log, such as `debug` | `info` |
| `REGENT_FORCE_TTY` | `1`: open the chat even if the terminal reports that it isn't one | off |
| `REGENT_NO_UPDATE_CHECK` | `1`: don't look for new versions. `regent update` then says that the check is off | off: one check a day |
| `REGENT_KEEPALIVE` | `1`: the engine goes on with scheduled jobs when nothing is connected to it | off |

## Model providers

Each provider reads its own key. Use the name in the first column with `regent setup --provider`,
with `REGENT_PROVIDER`, or as `kind` under `providers` in your settings.

| Provider | Key |
|---|---|
| `anthropic` | `ANTHROPIC_API_KEY` |
| `openai` | `OPENAI_API_KEY` |
| `openrouter` | `OPENROUTER_API_KEY` |
| `groq` | `GROQ_API_KEY` |
| `deepseek` | `DEEPSEEK_API_KEY` |
| `together` | `TOGETHER_API_KEY` |
| `mistral` | `MISTRAL_API_KEY` |
| `xai` | `XAI_API_KEY` |
| `gemini` | `GEMINI_API_KEY` |
| `moonshot` | `MOONSHOT_API_KEY` |
| `zhipu` | `ZHIPU_API_KEY` |
| `dashscope` | `DASHSCOPE_API_KEY` |
| `fireworks` | `FIREWORKS_API_KEY` |
| `cerebras` | `CEREBRAS_API_KEY` |
| `perplexity` | `PERPLEXITY_API_KEY` |
| `minimax` | `MINIMAX_API_KEY` |
| `nvidia` | `NVIDIA_API_KEY` |
| `sambanova` | `SAMBANOVA_API_KEY` |
| `hyperbolic` | `HYPERBOLIC_API_KEY` |
| `novita` | `NOVITA_API_KEY` |
| `deepinfra` | `DEEPINFRA_API_KEY` |
| `siliconflow` | `SILICONFLOW_API_KEY` |
| `nebius` | `NEBIUS_API_KEY` |
| `chutes` | `CHUTES_API_KEY` |
| `venice` | `VENICE_API_KEY` |
| `cohere` | `COHERE_API_KEY` |
| `github-models` | `GITHUB_TOKEN` (a personal access token) |
| `ollama-cloud` | `OLLAMA_API_KEY` |

These are plans with one price a month. Each gives you a key of its own, which works at the plan's
address only:

| Plan | Name in Regent | Key |
|---|---|---|
| OpenCode Go | `opencode-go` | `OPENCODE_API_KEY` |
| Alibaba Token Plan | `alibaba-plan` | `ALIBABA_TOKEN_PLAN_API_KEY` |
| Xiaomi MiMo Token Plan | `mimo-plan` | `XIAOMI_API_KEY` |
| StepFun Step Plan | `stepfun-plan` | `STEPFUN_API_KEY` |
| MiniMax Token Plan | `minimax` | `MINIMAX_API_KEY` |
| Ollama | `ollama-cloud` | `OLLAMA_API_KEY` |

If Xiaomi gave you an address in Europe or China, set it as `base_url` of the provider.

These run on your own computer and need a key only if you set one there yourself:

| Provider | Usual address | Optional key |
|---|---|---|
| `ollama` | `localhost:11434` | `OLLAMA_API_KEY` |
| `lmstudio` | `localhost:1234` | `LMSTUDIO_API_KEY` |
| `llamacpp` | `localhost:8080` | `LLAMACPP_API_KEY` |
| `vllm` | `localhost:8000` | `VLLM_API_KEY` |
| `litellm` | `localhost:4000` | `LITELLM_API_KEY` |

`REGENT_API_KEY` is the key for an address of your own that isn't one of these providers. The
providers above don't fall back to it.

You can save up to eight keys for one provider: `GROQ_API_KEY`, then `GROQ_API_KEY_2` to
`GROQ_API_KEY_8`.

## Safety

| Variable | What it does | Default |
|---|---|---|
| `REGENT_AUTO_APPROVE` | `1`: Auto mode, the same as `regent auto on` | off |
| `REGENT_SANDBOX` | `1`: treat your own chats like chats from outside. Commands then run only in the virtual machine, or in a container you chose | off |
| `REGENT_TERMINAL_BACKEND` | where commands run instead of the normal sandbox: `docker:<container>[:workdir]`, `sandbox:<image>` or `ssh:<user@host>`. See [Sandboxing](../others/SANDBOXING.md) | the sandbox |
| `REGENT_UNSAFE_NO_SANDBOX` | `1`: let the file tools leave the working folder. Not for chat apps, and not when you opened a folder | off |
| `REGENT_HTTP_ENABLED`, `REGENT_HTTP_BIND`, `REGENT_HTTP_TOKEN` | the web listener, instead of `http` in your settings. It won't start with a token shorter than 16 characters | off, `127.0.0.1:7878` |
| `REGENT_GATEKEEPER` | `off`: switches Faster tools (Jev) off, whatever your settings say | your settings |
| `TYPESAFE_API_KEY`, `GATEKEEPER_OPENROUTER_API_KEY` | keys for Faster tools (Jev). Without the second one it uses `OPENROUTER_API_KEY` | none |

## Voice calls

`regent voice stt set`, `regent voice tts set` and the App's **Settings → Voice** save most of
these for you.

| Variable | What it does | Default |
|---|---|---|
| `REGENT_CALL_ASR` | who listens: `whisper` (on this computer), `nvidia`, `groq`, `openai`, `deepgram`, `elevenlabs`, `cartesia` or `fish` | this computer |
| `REGENT_CALL_ASR_MODEL` | the listening model. On this computer: `auto` (Parakeet for English, Whisper for the rest) or `whisper` (Whisper only) | `auto` |
| `REGENT_CALL_TTS` | who speaks: `kokoro` (on this computer), `elevenlabs`, `cartesia`, `fish`, `deepgram`, `openai` or `nvidia` | `kokoro` |
| `REGENT_CALL_TTS_VOICE`, `REGENT_CALL_TTS_MODEL` | which voice and model | the provider's default |
| `REGENT_KOKORO_SPEAKER`, `REGENT_KOKORO_SPEED` | the voice on this computer, and its speed from 0.5 to 2.0 | built-in voice, `1` |
| `REGENT_WHISPER_SIZE`, `REGENT_WHISPER_LANG` | size and language of Whisper. An empty language means it finds out by itself | `small`, automatic |
| `REGENT_VOICE_AUTO_APPROVE` | `0`: always show a card before an action on a call, also in Auto mode | follows Auto mode |
| `REGENT_VOICE_FULL_CONTROL` | `1`: act on calls without a card, also when Auto mode is off | off |
| `REGENT_VOICE_COMPUTER_USE` | `0`: no screen control on calls | on |
| `REGENT_VOICE_AUTODOWNLOAD` | `0`: never download speech models | on |
| `REGENT_VOICE_PORT` | the voice server's port. It accepts only connections from this computer | `8000` |
| `REGENT_MODELS_DIR`, `REGENT_WHISPER_DIR`, `REGENT_KOKORO_DIR` | folders with speech models | `tts-asr-local-models` |
| `REGENT_VOICE_SERVER_PATH` | the voice server program | found by itself |
| `REGENT_VOICE_AGENT` | `0`: speech only, without Regent behind it (for testing) | on |
| `REGENT_CALL_UI_ORIGIN` | one more web address that may use the voice server | none |

If the microphone misses soft speech, or reacts to noise, these four limits can help. All are
numbers: `REGENT_VAD_MIN_RMS` (0.004), `REGENT_VAD_MIN_SPEECH_MS` (120),
`REGENT_VAD_HALLUCINATION_RMS` (0.02) and `REGENT_VAD_MIN_DYNAMIC_RATIO` (1.15).

Keys for call voices: `ELEVENLABS_API_KEY`, `CARTESIA_API_KEY`, `FISH_API_KEY`,
`DEEPGRAM_API_KEY`, `OPENAI_API_KEY`, `NVIDIA_API_KEY` and, for listening, `GROQ_API_KEY`.

## Voice notes

This is speech outside calls, such as a voice message in a chat app. `regent voice setup` chooses
a provider, and `regent voice models` lists them.

| Provider | Does | Key |
|---|---|---|
| `groq`, `openai`, `qwen` (or `dashscope`) | listens and speaks | `GROQ_API_KEY`, `OPENAI_API_KEY`, `DASHSCOPE_API_KEY` |
| `deepinfra`, `lemonfox`, `siliconflow`, `aimlapi` | listens and speaks | `DEEPINFRA_API_KEY`, `LEMONFOX_API_KEY`, `SILICONFLOW_API_KEY`, `AIMLAPI_API_KEY` |
| `azure`, `runpod`, `custom` | listens and speaks. Needs `base_url` | `AZURE_OPENAI_API_KEY`, `RUNPOD_API_KEY`, `REGENT_SPEECH_API_KEY` |
| `fireworks`, `together`, `mistral`, `novita`, `sambanova` | listens | the same key as for models |
| `local`, `speaches`, `localai`, `litellm`, `voxbox` | listens and speaks, on your own computer | none |
| `whispercpp`, `koboldcpp` | listens, on your own computer | none |
| `kokoro`, `openedai`, `edge`, `orpheus`, `chatterbox`, `alltalk` | speaks, from a server you run | none |

The Telegram gateway can also take these from the environment: `REGENT_SPEECH_PROVIDER`,
`REGENT_SPEECH_API_KEY`, `REGENT_SPEECH_BASE_URL`, `REGENT_SPEECH_ASR_MODEL` and
`REGENT_SPEECH_TTS_MODEL`.

## Tools

| Variable | What it does | Default |
|---|---|---|
| `REGENT_COMPUTER_USE` | `1`: Regent may see and use the screen | off in the terminal |
| `REGENT_COMPUTER_USE_BACKEND`, `REGENT_CUA_DRIVER_CMD` | another way to control the screen: `powershell`, or a `cua-driver` program | built in |
| `REGENT_VISION_MODEL`, `REGENT_VISION_BASE_URL`, `REGENT_VISION_API_KEY` | the model that looks at pictures. Easier: `regent vision set` | chosen from your provider |
| `REGENT_VISION_POINT_MODEL`, `REGENT_VISION_POINT_BASE_URL`, `REGENT_VISION_POINT_API_KEY` | the model that finds where to click. Easier: `regent vision point` | the model that looks |
| `REGENT_VIDEO_MODEL` | the model that watches videos | the model that looks |
| `REGENT_IMAGE_MODEL`, `REGENT_IMAGE_BASE_URL`, `REGENT_IMAGE_API_KEY` | the old way to choose who makes pictures. Used only if `regent generation` has nothing chosen | none |
| `REGENT_SEARCH_PROVIDER` | `brave`, `tavily`, `serpapi`, `exa`, `google_cse` or `duckduckgo` | the first one with a saved key, else DuckDuckGo, which needs none |
| `BRAVE_API_KEY`, `TAVILY_API_KEY`, `SERPAPI_API_KEY`, `EXA_API_KEY`, `GOOGLE_CSE_API_KEY` with `GOOGLE_CSE_CX` | keys for web search | none |
| `REGENT_BROWSER_MCP_URL` | a Playwright server, for controlling a browser | off |
| `REGENT_REVEAL_FILES` | `0`: don't open the folder of a file Regent made | on |
| `REGENT_FFMPEG` | the ffmpeg program, for camera and video | found by itself |
| `REGENT_PTY_SHELL` | the shell for the App's terminal | your system's shell |

### Picture and video services

`OPENROUTER_API_KEY`, `OPENAI_API_KEY` and `HIGGSFIELD_API_KEY` (written as `ID:secret`) are used
by `regent generation`. ComfyUI, Stable Diffusion WebUI and LocalAI need no key.

You can save these too, but Regent doesn't use them yet:

- Pictures: `STABILITY_API_KEY`, `REPLICATE_API_TOKEN`, `FAL_KEY`, `LEONARDO_API_KEY`,
  `IDEOGRAM_API_KEY`, `BFL_API_KEY`, `RECRAFT_API_TOKEN`, `CLIPDROP_API_KEY`, `SEGMIND_API_KEY`,
  `DEEPAI_API_KEY`
- Video: `RUNWAYML_API_SECRET`, `LUMAAI_API_KEY`, `KLING_API_KEY`, `PIKA_API_KEY`,
  `HAIPER_API_KEY`, `HEYGEN_API_KEY`, `SYNTHESIA_API_KEY`, `DID_API_KEY`, `TAVUS_API_KEY`,
  `VIDU_API_KEY`, `SEEDANCE_API_KEY`

## Chat apps

The keys for each app are in the [quickstart](../QUICKSTART.md#6-messaging-platforms). These
settings are about who may write, and how much:

| Variable | What it does | Default |
|---|---|---|
| `REGENT_ALLOWED_USERS` | operators, separated by commas: `telegram:12345,slack:U0123` | nobody |
| `REGENT_TELEGRAM_ALLOWED_USERS` | the same for Telegram, with only the ids | nobody |
| `REGENT_ALLOW_ALL`, `REGENT_TELEGRAM_ALLOW_ALL` | `1`: don't check who writes. Not recommended | off |
| `REGENT_MESSAGES_PER_MIN` | messages a minute from one person. `0` means no limit | `30` |
| `REGENT_MAX_PENDING_PER_CHAT` | messages of one chat that may be waiting or running | `3` |
| `REGENT_APPROVAL_GRACE_SECS` | on Telegram, one yes covers more actions with the same tool for this many seconds. `0`: ask every time | `120` |
| `REGENT_PROVIDER_CHAIN` | which models the Telegram gateway tries, as JSON | your settings |

## Documents

| Variable | What it does | Default |
|---|---|---|
| `REGENT_CHROMIUM_PATH` | the browser that turns pages into PDF and previews | an installed Chrome, Edge or Chromium |
| `REGENT_SOFFICE_PATH` | LibreOffice, for previews of slide decks | found by itself. Without it there is no preview |

## Installer

The one-line install and uninstall scripts read these. Regent itself doesn't.

| Variable | What it does | Default |
|---|---|---|
| `REGENT_BIN_DIR` | where the programs go | `bin` in `REGENT_HOME` |
| `REGENT_LINK_DIR` | where the `regent` link goes on macOS and Linux | `~/.local/bin` |
| `REGENT_NO_PATH` | `1`: don't put `regent` on the PATH | off |
| `REGENT_NO_LAUNCH` | `1`: don't start `regent setup` afterwards | off |
| `REGENT_NO_FFMPEG` | `1`: don't install ffmpeg. Windows downloads it; macOS and Linux only get a hint | off |
| `REGENT_LOCAL_ARCHIVE` | install from this file, without internet and without the online checksum | off |
| `REGENT_REPO` | the GitHub project to download from | `Regent33/Regent` |
| `REGENT_SRC_DIR` | source folder, used if there is no release to download | `src` in `REGENT_HOME` |
| `REGENT_PURGE` | uninstall only. `1`: also delete your data: settings, keys, chats and memory | off |

## For developers

| Variable | What it does |
|---|---|
| `REGENT_DEACON_PATH`, `REGENT_GATEWAY_PATH`, `REGENT_CLI_PATH` | use this engine, gateway or terminal program |
| `REGENT_REPO_DIR` | the source folder, if it isn't found |
| `REGENT_HOOK_EVENT`, `REGENT_HOOK_TOOL`, `REGENT_HOOK_PAYLOAD` | set by Regent for the hook commands you write |
| `REGENT_MEMORY_CANARY`, `REGENT_MEMORY_SHADOW` | `1`: extra measurements of the memory search |

If `REGENT_DEACON_PATH` points to an old engine, new features seem to be missing. Check it first.

Regent sets a few more by itself, such as `REGENT_NOW` and `REGENT_VOICE`. Names that start with
`REGENT_TEST_` are for tests.
