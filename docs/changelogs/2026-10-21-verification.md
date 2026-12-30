# Verification — 21 October 2026

| Check | Result |
| --- | --- |
| Desktop unit tests | 540 passed |
| Desktop TypeScript | Passed |
| Desktop Vite production build | Passed; existing large-chunk/config warnings |
| Voice server library, no default features | 84 passed |
| Credential/key tests, writable workspace temp | 17 passed |
| Deacon approval regressions | 5 passed |
| Agent-sync regressions | 3 passed |
| Deacon library, writable workspace temp | 353 passed, 7 failed |
| Tools library, writable workspace temp | 425 passed, 7 failed, 4 ignored |
| Deacon basics integration | 106 passed, 1 failed |
| Token-budget measurement | 1 ignored by its existing annotation |

## Remaining failures

The initial default sandbox temporary directory caused many Access denied
failures. Re-running with TEMP and TMP pointing to target/codex-test-tmp
resolved credential persistence and most filesystem failures without changing
production permissions or weakening atomic writes.

### Deacon library

- `infra::update_check::http_tests::chunked_oversized_body_is_stopped_while_streaming`
- `infra::update_check::http_tests::fetch_returns_body_and_etag_then_304_on_replay`
- `infra::gatekeeper_http::tests::slow_oversized_and_redirecting_endpoints_are_contained`
- `infra::gatekeeper_http::tests::statuses_reach_the_backend_with_the_servers_retry_hint`
- `infra::update_check::http_tests::non_success_status_is_reported`
- `infra::update_check::http_tests::oversized_response_body_is_rejected`
- `infra::gatekeeper_http::log_tests::no_log_line_carries_the_key`

### Tools library

- `infra::terminal::tests::timeout_kills_and_reports`
- `infra::create_document::image_tests::section_image_without_a_source_notes_and_still_builds`
- `infra::create_document::edit_tests::relative_paths_land_in_the_artifacts_dir_when_one_is_set`
- `infra::create_document::edit_tests::edit_applies_a_merge_patch_over_the_saved_spec`
- `infra::create_document::edit_tests::renderer_path_produces_a_themed_pdf_when_available`
- `infra::create_document::edit_tests::preview_true_produces_a_background_png_for_reports`
- `infra::create_document::image_tests::section_image_from_a_local_path_hydrates_without_a_note`

Deacon failures show requests to local HTTP fixtures failing. Document tests
show browser crash-server/renderer failures; one relative-path assertion then
receives no artifact. The terminal timeout assertion remains undiagnosed.
These outcomes are not evidence of a passing full suite or a verified release.

The integration failure is `tiering::fresh_store_defers_unpinned_and_catalog_fits_the_ceiling`: the catalog is 3823 estimated tokens against a 3200 ceiling.
Tool definitions and tiering policy were outside this continuation; neither the
ceiling nor the test was relaxed. A baseline checkout was not run, so this is
recorded as a remaining failure rather than declared pre-existing.

## Review and limits

- Independent static reviews covered Rust trust boundaries and desktop state.
- Addressed cancellation-plus-yes approval, punctuation-only replies, prompt
  echo false positives, polling starvation, and save/delete completion races.
- Successful agent writes notify only after persistence, via the owning client
  channel. Untrusted senders remain unable to mutate agents.
- Credential publication retains owner-only permissions, atomic replacement and
  cross-process locks. All 17 key tests pass with writable temporary storage.
- UI review used code and local Apple HIG foundations/data-entry/feedback
  references. No live visual, keyboard or screen-reader audit was performed.
- No hosted provider, paid API, owner key/model change, or installed-app test.
- A combined default Rust build failed to download the ONNX runtime under the
  network restriction. The voice check above excludes local ONNX inference.
- Changed source files are at most 250 lines. The existing historical changelog
  remains intact; no repository-wide size migration was attempted.
- git diff --check passed. Git staging failed because .git/index.lock could not
  be created (Permission denied); no commit or installation was performed.
