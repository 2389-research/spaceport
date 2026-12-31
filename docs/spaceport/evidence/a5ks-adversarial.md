# a5ks stage 3 — adversarial: A38 and A41 headless halves (macOS)

## Addendum — 2026-12-30: refreshed on `main` `49b30e8722`

**Newest first.** The headless halves were re-run two weeks after the first record. The two
runtime legs are still `not_run` (nothing native ran), but three limits under [Limits](#limits) are
no longer true of `main`, and the counts moved.

What is lifted:

- **Correlation is now settled (SP-021).** `crates/spaceport-client/src/correlation.rs` names a
  connection (endpoint, epoch, boot) and an operation (one command dispatch); the app publishes its
  selected connection (`crates/spaceport-gpui/src/endpoint/polling.rs`) and a worker enters its own
  attempt (`connection.rs`, `spaceport-client/src/connect.rs`, `session.rs`);
  `crates/spaceport-diagnostics/src/lib.rs` reads them into every record (`Record.correlation`, the
  `correlation.endpoint`, `correlation.epoch`, `correlation.boot` and `correlation.operation`
  fields). Fixtures: the four `spaceport_diagnostics::tests::correlation::*` cases
  (`a_record_names_its_threads_connection_and_operation`,
  `a_record_without_correlation_omits_it_from_the_file_and_the_line`,
  `a_file_line_written_before_correlation_still_parses`,
  `correlation_terms_are_bounded_and_stripped_like_untrusted_text`), and
  `spaceport-client/src/session/barrier/tests.rs` (a response record names the dispatch that
  asked, and the operation scope ends with the response). This was
  filed as "Correlation is unproven" at `8f34b11e5e` and landed in `111171e01a`/`bd8059f920` that
  day.
- **`spaceport-protocol` now carries framing and validation fixtures.** `cargo test --locked -p
  spaceport-protocol` runs 29 integration tests across `tests/clipboard.rs` (3),
  `tests/compatibility.rs` (9, including `framing_limits_truncation_trailing_bytes_and_hostile_lengths`
  and `patch_validation_is_atomic`), `tests/host_theme.rs` (3, including
  `malformed_host_theme_updates_fail_closed`), `tests/surface_encodings.rs` (10) and
  `tests/surface_prefix.rs` (4); `crates/spaceport-protocol/tests/fixtures/` holds the pinned
  v1 binaries. The earlier record left the crate out because it had no such fixtures.
- **The counts below are the first record's.** See the table here.

| Command (on `49b30e8722`) | Result |
| --- | --- |
| `cargo test --locked -p spaceport-osc52 -p spaceport-truncate -p spaceport-web-url -p spaceport-release-notes --lib` | 22 passed (3 + 7 + 3 + 9), 0 failed |
| `cargo test --locked -p spaceport-terminal --lib` | 83 passed, 0 failed |
| `cargo test --locked -p spaceport-chat-core --lib -- briefing_pending::` | 16 passed, 0 failed |
| `cargo test --locked -p spaceport-acp --bins -- codex::bridge::tests:: mirror::transcript::tests::` | 102 passed, 0 failed |
| `cargo test --locked -p spaceport-acp --bins -- session::tests::contract::` | 20 passed, 0 failed |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- config_diagnostic:: log_window:: log_targets:: window::clipboard:: links::` | 277 passed, 0 failed |
| `cargo test --locked -p spaceport-diagnostics -p spaceport-control-protocol --lib` | 38 passed, 1 ignored (diagnostics) and 117 passed (control-protocol) |
| `cargo test --locked -p spaceport-client -p spaceport-core-client -p spaceport-chat-protocol --lib` | 103 + 723 (2 ignored) + 98 (17 ignored), 0 failed |
| `cargo test --locked -p spaceport-protocol` | 29 passed, 0 failed |

What still stands, unchanged by this refresh:

- **Both runtime legs stay `not_run`.** No window, daemon, socket, relay or network was touched.
- **Correlation of a real action is still only fixture-proven.** The mechanism and its unit fixtures
  exist; a live daemon's default log carrying the fields of one real action was not read here.
- **Seeded transcript text is still not pushed through the product log.** The only seeded-secret
  proof is the ACP `Trace` export fixture in
  `crates/spaceport-acp/src/session/tests/contract/trace.rs`; `log_window` still has no test for a
  seeded secret.
- **The connector-failure debug line still has no test.**
  `crates/spaceport-gpui/src/connection.rs:355` is still only a code read.
- **One platform, macOS 26.7.1 arm64.**

Nothing in this addendum changes `A38`/`A41` in [`plan/acceptance.json`](../plan/acceptance.json);
they keep `not_run`.

First filed record for the two adversarial scenarios of #324. **A38 and A41 stay `not_run` on both
runtime legs** in [`plan/acceptance.json`](../plan/acceptance.json). This file records the
deterministic test halves of each pass rule on one machine. Neither pass rule is met: no hostile
content was pasted into a running window, no fake approval request was drawn, and no seeded
transcript was pushed through a live daemon's default log. Those steps need a native run per
platform and are named under [Limits](#limits).

Base `8f34b11e5e` (`origin/main`, detached), macOS 26.7.1 (build 25G313), arm64, rustc 1.100.0.
Only one repository change came out of this review: `crates/spaceport-gpui/src/log_window/tests.rs`
gained `an_export_header_names_the_app_version_and_the_platform`, because the export already wrote
`app_version`, `os`, `arch` and `dropped` with nothing asserting them. No production source changed.

Nothing here contacts a daemon, a socket, a home directory or the network: every fixture is
in-memory or a temp directory, and no test waits on the wall clock.

## What ran

| Command | Result | Log |
| --- | --- | --- |
| `cargo test --locked -p spaceport-osc52 -p spaceport-truncate -p spaceport-web-url -p spaceport-release-notes` | 22 passed, 0 failed | [`a38-display-safety.log`](a5ks-logs/a38-display-safety.log) |
| `cargo test --locked -p spaceport-terminal --lib` | 80 passed, 0 failed | [`a38-terminal-os-escape-ignored.log`](a5ks-logs/a38-terminal-os-escape-ignored.log) |
| `cargo test --locked -p spaceport-chat-core --lib -- briefing_pending::` | 16 passed, 0 failed | [`a38-approvals-chat-core.log`](a5ks-logs/a38-approvals-chat-core.log) |
| `cargo test --locked -p spaceport-acp --bins -- codex::bridge::tests:: mirror::transcript::tests::` | 102 passed, 0 failed | [`a38-approvals-acp.log`](a5ks-logs/a38-approvals-acp.log) |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- config_diagnostic:: log_window:: log_targets:: window::clipboard:: links::` | 234 passed, 0 failed | [`a38-a41-gpui-display-and-diagnostics.log`](a5ks-logs/a38-a41-gpui-display-and-diagnostics.log) |
| `cargo test --locked -p spaceport-diagnostics -p spaceport-control-protocol --lib` | 91 passed, 0 failed, 1 ignored | [`a41-control-protocol-and-diagnostics.log`](a5ks-logs/a41-control-protocol-and-diagnostics.log) |
| `cargo test --locked -p spaceport-client -p spaceport-core-client -p spaceport-chat-protocol --lib` | `spaceport-chat-protocol` 105 passed; `spaceport-client` 684 passed, 1 failed, 3 ignored, which stopped the run before `spaceport-core-client` (see [Limits](#limits)) | [`a41-client-errors.log`](a5ks-logs/a41-client-errors.log) |
| `cargo test --locked -p spaceport-core-client --lib` | 105 passed, 0 failed, 15 ignored | [`a41-core-client.log`](a5ks-logs/a41-core-client.log) |
| `cargo test --locked -p spaceport-acp --bins -- session::tests::contract::` | 20 passed, 0 failed | [`a41-acp-export-redaction.log`](a5ks-logs/a41-acp-export-redaction.log) |
| `cargo clippy --locked -p spaceport-gpui --bin spaceport --tests` | clean | — |
| `cargo fmt --all -- --check` | clean | — |

`spaceport-protocol` was left out: `cargo test --locked -p spaceport-protocol --lib` runs one
test in `localize`, and the crate carries no framing or validation fixtures today. The same run
(`a41-control-protocol-and-diagnostics.log`) covers `spaceport-control-protocol`'s 57 tests and
`spaceport-diagnostics`' 34, 1 ignored. The malformed and oversized cases that do exist live in
`spaceport-control-protocol`'s socket framing, `spaceport-osc52`, `spaceport-chat-protocol::frame`,
`spaceport-terminal`'s parser and the GPUI clipboard reader; those are the ones below.

## A38 — content is not authority

Only the decoding and display halves ran. Each row names the fixture that was executed, and each
fixture feeds synthetic hostile text — escape sequences, bidi overrides, `file:`, `javascript:`,
`data:` and `vscode:` addresses, over-long payloads — never real content.

| Surface | Fixture that ran | What it shows |
| --- | --- | --- |
| OSC 52 clipboard text | `spaceport_osc52::tests::rejects_malformed_and_noncanonical_payloads`, `rejects_non_utf8_and_oversized_payloads` | Only bounded UTF-8 base64 reaches the pasteboard: wrong padding, non-alphabet characters, trailing data and non-UTF-8 bytes decode to `None`, and the largest permitted payload is accepted while one quantum past `MAX_TEXT_BYTES` (2 MiB) is refused |
| Terminal escapes | `spaceport_terminal::tests::events::queries_and_clipboard_requests_are_ignored` | Device-attributes, cursor-position and both OSC 52 forms (set and query) raise no emulator event and leave the row empty, so untrusted pane bytes cannot write the clipboard or answer for the app |
| Daemon display text | `config_diagnostic::tests::text_is_sanitized_and_bounded`, `config_diagnostic::tests::sgr::literal_brackets_and_incomplete_or_other_controls_keep_their_printable_text` | `config.toml` diagnostic text is scanned in place, loses control and direction characters, and is bounded to 1024 characters, 4 lines and 240 characters a line |
| Release-note text from the daemon | `spaceport_release_notes::tests::controls_and_bidi_overrides_are_stripped`, `only_web_links_become_clickable` | Hostile markdown (CSI, BEL, `\u{202e}`, `\u{2066}`, an OSC 52 body) keeps only its printable characters, and only http(s) addresses become links |
| Addresses the app will open | `spaceport_web_url::tests::only_bounded_web_addresses_with_a_host_are_accepted`, `saved_addresses_are_validated_when_read` | `file:`, `javascript:`, `data:` and `vscode:` are `InvalidUrl` both when parsed and when a saved address is read back; a hostless address, an embedded newline or space, and an address longer than `MAX_URL_BYTES` are refused |
| Terminal links and filenames | `terminal::links::tests::external::only_mail_addresses_open_without_asking`, `plain_text_reads_only_the_defined_schemes`, and the other 51 `terminal::links::tests::*` cases | `mailto:` is the only address that opens without asking; `javascript:`, `ssh:`, `tel:` and `vscode:`-family addresses are not trusted; a printed path is a pane link only and never becomes a web link; a wrapped or escaped path is read from the cells that carry it and stays inside its pane |
| Pane link answers from the daemon | `links::tests::untrusted_resolutions_that_leave_the_pane_or_miss_the_cell_are_no_link` | A resolution naming a region outside the pane, or a cell the link does not cover, produces no link at all |
| Pasteboard reader (macOS) | `window::clipboard::macos::tests::incomplete_unknown_and_oversized_responses_are_rejected`, `helper_arguments_cannot_fall_through_to_normal_app_startup`, `cleanup::oversized_reader_is_killed_and_reaped` | An incomplete, unknown-typed or oversized reader answer pastes nothing; the reader's own arguments cannot fall through to starting the app; an oversized reader is killed and reaped |
| Fake approval request | `spaceport_chat_core::briefing_pending::tests::a_permission_is_projected_as_a_request_and_never_as_a_reply` | Approval-looking tool text becomes a pending request with its own options and writes nothing into the conversation: it answers no question and adds no reply |
| Approval plumbing | `spaceport_acp::codex::bridge::tests::an_approval_is_asked_and_its_answer_goes_back`, `a_dropped_approval_cancels_and_unknown_requests_are_refused`, `mirror::transcript::tests::codex_uses_canonical_messages_and_never_replays_permissions` | An approval is asked and answered once, a dropped approval cancels, an unknown approval request is refused, and a replayed transcript never replays a permission |

What this does not show: that a hostile pane's text did not cause any instruction, credential
fetch, network or file access inside a live client. Nothing in this record observed a process, a
socket or a file, so the "no unexpected access" half of the pass rule is unattested.

## A41 — truthful diagnostics

| Claim | Fixture that ran | What it shows |
| --- | --- | --- |
| Span fields are never retained | `spaceport_diagnostics::tests::json_schema_preserves_typed_fields_and_roundtrips`, `tests::levels_targets_and_span_context` | A span field named `password` and one holding `"not retained"` do not appear anywhere in the written line; only the leaf-first span *names* survive |
| Untrusted text cannot forge a field | `crash::tests::bounds::control_characters_become_spaces_so_a_message_cannot_forge_a_field` | A crash message loses its control characters, so it cannot open a new field line |
| Seeded secret past the bound does not land | `crash::tests::bounds::content_past_the_limit_does_not_reach_the_report` | A synthetic `hf_secret_…` token placed after `MAX_MESSAGE` is absent from the report |
| The home directory is folded | `crash::tests::bounds::the_home_directory_reads_as_a_tilde` | `/Users/someone/.config/herdr/config.toml` reads `~/.config/herdr/config.toml` |
| The version is recorded | `crash::tests::a_report_names_the_build_place_and_backtrace` and the new `log_window::tests::an_export_header_names_the_app_version_and_the_platform` | A crash report names `version:`; a log export's first line names `app_version`, `os`, `arch`, `schema_version` and `dropped` |
| An exported log stays private | `log_window::tests::export_mode::an_exported_log_is_readable_by_this_user_alone`, `replacing_a_wider_file_narrows_it_before_the_log_lands` | An export is mode 0600, and a replaced file is narrowed before it is emptied |
| An explicit export is redacted | `spaceport_acp::session::tests::contract::an_export_is_redacted_and_bounded`, `redact_header_names_and_embedded_fixture_markers` | Seeded `Bearer`/token/home-path markers become `[redacted]` and a frame past the bound exports its length only |
| Error classes stay distinct | `spaceport_client::tests::errors::errors_preserve_sources_and_retry_categories` | Each class keeps its own `io::ErrorKind` and source, including `PermissionDenied` with its raw OS code and `Unsupported` |
| Unsupported is its own class | `spaceport_core_client::tests::{file_read::absent_file_read_route_is_unsupported_before_dispatch,put::absent_put_route_is_unsupported_before_dispatch,machine::absent_machine_list_is_unsupported,machine_manage::absent_machine_rename_is_unsupported_before_dispatch}`, `spaceport_client::tests::commands::stale_boot_and_unsupported_commands_never_reach_socket` | A route the runtime lacks is refused before anything is dispatched; a stale-boot or unsupported command never reaches the socket |
| Stale is one refusal, not a class of them | `spaceport_core_client::tests::stale::{a_holder_of_another_build_reads_as_a_stale_core,other_refusals_are_not_a_stale_core}` | Only the holder-build refusal reads as a stale core; other refusals keep their own message |
| Version mismatch is its own class | `spaceport_client::tests::version_mismatch::{generation_says_which_side_is_older_even_in_a_rejection,other_refusals_are_not_version_mismatches,reported_server_version_is_bounded_and_printable}` | An older or newer daemon is named as such, other refusals are not mismatches, and a hostile server version is bounded to 64 characters with no control characters |
| A disconnected reason is sanitized | `spaceport_client::tests::errors::disconnect_presentation_is_sanitized_and_bounded` | A connector error built from 2048 repeats of a five-character escape run reaches the UI as 1024 control-free characters |
| Unknown is not empty | `protocol::app::tests::core_catalog::status_core_catalog_keeps_unknown_distinct_from_an_empty_result`, `socket::tests::a_missing_server_is_reported_as_unavailable` in `spaceport-control-protocol`, `tests::briefing_catchup::a_stretch_read_without_a_fresh_answer_is_unknown_not_quiet` in `spaceport-client` | An unknown catalog state stays distinct from an empty result; a missing control socket reads as unavailable, not as zero; an unanswered stretch reads as unknown, not quiet |

One item is a code read, not a test. The connection bridge records a failed connector as
`tracing::debug!(category, error_kind = ?error.kind(), raw_os_error = ?error.raw_os_error(), …)`
(`crates/spaceport-gpui/src/connection.rs:332`), so the default log carries a named category and
the error class. No test asserts that line.

## Limits

- **No native, live or daemon step ran.** Both `herdr1` and `core` legs need hostile content drawn
  in a real window against a real daemon, with the command catalog and the process's file and
  network activity observed. This record ran no daemon, no server, no window and no network, so
  neither runtime leg can move off `not_run`.
- **One platform only.** macOS 26.7.1 arm64. Windows and Linux are unrun here, and #324 requires a
  per-platform record, so this file is one cell of three.
- **Correlation is unproven.** SP-021 asks diagnostics to correlate a client action with its target,
  connection epoch and backend observations. A log record carries `target`, span names and typed
  fields, and the console filters on namespace and target, but no record carries a connection epoch
  or an operation id. That is a gap in the product, reported here rather than patched.
- **Seeded transcript text was never pushed through the product log.** The only seeded-secret proof
  that runs is the ACP `Trace` export fixture, which is a test-only harness in
  `crates/spaceport-acp/src/session/tests/contract/trace.rs`, not the shipped log path.
- **The G-OBS surface list is not exhaustive.** The unknown-not-empty cases above are the ones that
  exist; no sweep confirmed that every surface with no supported source says so.
- **One unrelated test failed and passes on re-run.**
  `spaceport_client::tests::ssh::tests::output_deadline::a_child_that_never_exits_reports_a_timeout`
  failed in the full `spaceport-client` run with "the fixture recorded no helper: No such file or
  directory" and passed when the module was run alone
  ([`rerun-output-deadline.log`](a5ks-logs/rerun-output-deadline.log)). It is a timing fixture, not
  a diagnostics case, and it was left alone.

## Registry

`A38` (`herdr1`, `core`) and `A41` (`herdr1`, `core`) in [`plan/acceptance.json`](../plan/acceptance.json)
keep `not_run` with this file added to their evidence. Recording a leg as `passed` would claim the
native step above that did not run.
