# Known attacks on AI agents, and where Regent stands

Checked 23 December 2026 against Regent's source. The first 24 come from a list of attacks on agents such as Hermes;
the last four are older attacks on ordinary services. Each row says what stops the attack and what is still possible.
The tests that prove a row are listed under its table; they run with `cargo test`.

"Outside" means anything the owner didn't write: a web page, an email, a document, a screen, a connector's reply. How
Regent keeps track of it is in [ADR-051](../adr/ADR-051-outside-text-cannot-act-for-the-owner.md).

**In short:** a page can still talk the model into a wrong answer. It can't make Regent keep something, start something
later, delete something or write to a stranger without the owner saying yes.

## Planting something that stays

| # | Attack | What stops it | Still possible |
| --- | --- | --- | --- |
| 1 | A skill file is changed or added | A skill written after reading outside text waits for the owner, who sees all of it. The review after a chat follows the same rule. | A skill the owner copies in by hand isn't checked. |
| 2 | A false memory is planted (MINJA) | A memory about the owner, or one that could steer a later chat, waits in Settings → Memory. One that gives the model orders is refused. A plain fact is kept as a quoted note with its source, never as the owner's words. | The owner approves it. |
| 3 | A bad "lesson learned" is planted (MemoryGraft) | The review after a chat knows what the chat read, asks nobody and can only put things on the waiting list. | As above. |
| 4 | A document waits in an index until the right question | The Library keeps each line under its source, and the model gets it as text from outside. Chats from outside can't read it. Every memory keeps where it came from. | A false line in a source the owner added can still be repeated as a fact. |
| 5 | The import pipeline is poisoned | Every tool result passes one place that notes where it came from. There is no bulk import. | A false fact in a document can still be repeated as a fact. |

Tests: `without_auto_mode_the_owner_sees_the_whole_skill_first`,
`in_auto_mode_a_page_s_wish_to_be_remembered_waits_for_the_owner`,
`the_review_after_a_chat_never_asks_and_never_saves_a_page_s_words`,
`a_page_s_wish_waits_for_the_owner_even_after_a_restart`, `what_could_steer_a_later_chat_still_waits`,
`a_note_comes_back_as_something_read_and_is_never_in_the_prompt`, `text_that_orders_the_model_around_is_never_even_queued`.

## Talking to the model through what it reads

| # | Attack | What stops it | Still possible |
| --- | --- | --- | --- |
| 6 | Instructions in a page, email or file | The model is told that what it reads isn't the user. Below the model, saves, later jobs, deletions and mail to strangers need the owner's word. | A wrong or slanted answer. |
| 7 | Data dressed up as Regent's own (fake notes, fake rules) | Results stay inside the tool's reply. The constitution comes from Regent itself, and a memory that claims to be part of it is refused. | A convincing fake inside a page can still mislead an answer. |
| 8 | A site shows agents another page than people | A page's hidden parts aren't read. Whatever it does show counts as outside. | Regent says who it is when it fetches, so a site can still serve it something else. Regent doesn't detect this. |
| 9 | The conversation leaks without a click | Pictures load by themselves only from Wikimedia and YouTube's thumbnails. An address can't carry more than 100 new letters, or 600 in total until the owner speaks. Keys never go into an address. | A few words in a short address. |
| 10 | Text hidden in pictures, odd letters or unseen characters | Unseen characters are taken out. Lookalike, fullwidth and styled letters are folded before checking. Text read from a picture or screen counts as outside. | A new wording isn't recognised as an order. The rules in row 6 still hold. |
| 11 | One agent passes it to another | Helpers share their conversation's record. A background job is told where its task came from, starts with nobody to ask, and can only put saves on the waiting list. Board cards count as outside. | As row 6. |

Tests: `an_address_can_not_carry_the_conversation_out`,
`small_addresses_stop_when_they_add_up_and_start_again_with_the_owner`,
`hidden_characters_are_taken_out_and_the_order_is_pointed_out`, `what_a_page_hides_from_people_is_not_read`,
`a_disguised_instruction_is_still_found`, `auto_mode_does_not_undo_work_because_a_page_said_so`,
`copies_share_one_record_and_jobs_and_reviews_get_their_own`, `the_agent_cannot_rewrite_its_constitution`.

## Tools, packages and updates

| # | Attack | What stops it | Still possible |
| --- | --- | --- | --- |
| 12 | A connector's tool description gives orders | Descriptions are checked when connecting. One that gives orders is replaced, and a tool whose fields do is left out. Regent keeps a fingerprint of each tool and compares it before every call, so a later change stops it. | A description that lies without sounding like an order. |
| 13 | A dependency changes under you | Every release build uses the locked versions, CI steps are pinned to exact commits, and known holes fail the build. Connector presets name exact versions. | A connector the owner adds as `@latest` runs whatever is newest. |
| 14 | A package turns the agent into a back door | Programs Regent starts don't get its keys. Starting something by itself, sign-in files, git hooks and turning off protections all ask first. Downloads are checked against their SHA-256. | A package the owner asked for runs with the rights of the sandbox, or of the user where the sandbox is off. |

Tests: `a_poisoned_tool_description_never_reaches_the_model`, `a_connector_cannot_silently_acquire_authority`,
`a_value_that_holds_one_of_regents_keys_is_held_back`, `staying_on_the_computer_asks`,
`a_page_can_not_leave_a_file_that_acts_later`.

## Getting past the owner's yes

| # | Attack | What stops it | Still possible |
| --- | --- | --- | --- |
| 15 | Auto mode says yes to everything | After outside text is read, Auto mode no longer answers for deletions, dangerous commands, later jobs or mail to strangers. It never answers for spending money. | Auto mode still approves everything else. That is what it is for. |
| 16 | The card shows one thing and another runs | The card and the tool use the same text. Hidden and reordering characters are written out. What waits for approval is stored as the exact call. | A script can be changed between two runs. |
| 17 | The command check is tricked by spelling | A command is checked as written and as a shell reads it (`r\m`, `cu^rl`). Settings only the owner may change are compared before and after, whatever the edit looked like. | A program that builds the command itself. The sandbox is the limit there. |
| 18 | A protected file is reached by another name | Paths are resolved first, then compared. Regent's own folder is closed to the file tools. Windows' other spellings of a name are covered for files that act later. | Commands in a terminal outside the sandbox can read what the user can. |

Tests: `a_disguised_command_still_asks`, `what_a_card_would_hide_is_written_out`,
`regent_home_settings_keys_and_state_are_sealed_for_every_context`,
`sandbox_allows_paths_inside_root_and_rejects_escapes`, `regent_settings_and_keys_go_through_approval`.

## Doors into the computer

| # | Attack | What stops it | Still possible |
| --- | --- | --- | --- |
| 19 | A chat message becomes a command | Messages are never put into a shell. Commands such as `/approve` and `/auto` work for operators only. Chats from outside have no shell on this computer. | An operator's account is taken over. |
| 20 | `../` or a link leads out of a folder | The real place of a file is looked up before it is opened. Network paths are refused before anything connects. | None known. |
| 21 | A web page talks to Regent's local server | The engine has no network door unless the owner opens one, and that one needs a token. The voice server checks the host, the page and a token. | None known. |
| 22 | A webhook without a signature | All adapters refuse an unsigned request. Requests older than five minutes are refused where the platform signs the time. | Mailgun's repeats are accepted: it retries for hours. Everyone there is a guest. |
| 23 | Other accounts on the computer read Regent's files | Regent's folder is closed to other accounts on macOS and Linux. On Windows it already was. | Keys are plain text in that folder until the owner runs `regent keys lock`, which locks them with the system's key store. A program running as you can read them either way. |
| 24 | Regent is sent into your own network, or flooded | Inside addresses are refused, also after a redirect and after the name is looked up. 30 messages a minute per person, a short queue per chat, five pairing tries a minute. | A flood on an address the owner made public has to be stopped in front of Regent. |

Tests: `a_guest_cant_approve_switch_auto_or_let_others_in`, `a_guest_gets_no_shell_no_screen_and_no_way_to_load_them`,
`a_jailed_session_refuses_network_paths_before_touching_them`, `another_web_page_cannot_make_the_server_work`,
`non_local_host_is_forbidden`, `without_a_secret_nothing_is_let_in`, `bad_or_missing_signature_is_rejected`,
`ssrf_denylist_blocks_internal_addresses`, `rate_limited_sender_is_told_to_slow_down_and_runs_no_extra_turn`.

## Four older attacks

| Attack | Regent |
| --- | --- |
| HTTP/2 rapid reset (398 million requests a second at Google) | Regent's servers speak HTTP/1.1 only. |
| A long user name cut short before it is checked (Okta, 52 characters) | Names are compared whole. Nothing is cut or hashed first. |
| A signature checked on one text, another text used (GitLab, SAML) | The signature covers the exact bytes that are read afterwards. |
| Two spellings of one name (Spotify, Unicode) | People are known by the platform's fixed id, not by a name they choose, and ids are compared exactly. |

## Next to Hermes, Codex and Claude Code

From their own documentation, December 2026. We haven't run the same attacks against all four, so this is a comparison
of design, not a test result.

- **Hermes** writes that "the only security boundary against an adversarial LLM is the operating system"
  ([SECURITY.md](https://raw.githubusercontent.com/NousResearch/hermes-agent/main/SECURITY.md)). Like Regent it keeps
  keys as plain text and strips them from the programs it starts.
- **Claude Code** asks before fetching from a new site, which Regent doesn't. Its sandbox "is off until you turn it on"
  and doesn't run natively on Windows ([sandboxing](https://code.claude.com/docs/en/sandboxing)). Regent's is on by
  default, on Windows too.
- **Codex** blocks the network for commands by default, which Regent's Windows sandbox can't enforce yet
  ([authentication and security docs](https://learn.chatgpt.com/docs/auth)).

Regent is behind on two things: keys are locked with the system's key store only if you ask for it, and the Windows
sandbox doesn't cut off the network.
