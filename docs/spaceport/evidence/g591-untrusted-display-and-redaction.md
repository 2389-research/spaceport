# g591 — untrusted display content and redacted diagnostics (headless half, macOS)

Verification pass over A38 "Content is not authority" and A41 "Truthful diagnostics" for
[#591](https://github.com/2389-research/spaceport/issues/591). It re-runs the headless halves
[`a5ks-adversarial.md`](a5ks-adversarial.md) first recorded, adds the coverage those halves were
missing, and fixes the one disclosure a new test reached. **Both runtime legs (`herdr1`, `core`)
stay `not_run`** in [`plan/acceptance.json`](../plan/acceptance.json): no hostile content was drawn
in a window, no fake approval was answered and no live daemon log was exported here.

Base `2d4504481` (`origin/main`), branch `test/untrusted-display-audit`, macOS 15.7.1 arm64,
rustc 1.100.0. No test here opens a socket, contacts a daemon, reads a home directory (the
redactor tests are given a synthetic home) or waits on the wall clock.

## What changed

| File | Change |
| --- | --- |
| `crates/spaceport-gpui/src/control/client/local/diagnostics/redact.rs` | A bundle's redactor looks past the first `name=value` (or `name:value`) of a word; a quoted value keeps its opening quote and ends only at its own last closing quote; and a value that does not close inside its word redacts every word after it to the end of the line, since a quote inside the value cannot end it. Found by the tests below: a query parameter after a harmless one, a JSON field past the first pair, a value holding a space, a value holding an escaped quote, and a value holding a quote and a space all reached the bundle. |
| `crates/spaceport-gpui/src/control/client/local/diagnostics/tests.rs` | `seeded_secrets_in_quoted_log_records_do_not_reach_the_bundle` composes the shipped path — `logs::tail` over a rotated pair, then `Redactor` — with synthetic secrets, some of them parts of a value that a record splits on a space or escapes a quote inside. `log_fields_and_words_that_look_like_credentials_are_replaced` carries one case per shape that must lose a value, and the handful of lines that must come through unchanged: a branch, an ordinary URL with an ordinary query, a JSON object naming no secret, a home path and a log line. |
| `crates/spaceport-client/src/text/tests.rs` | `text::tab_label` had no test; it names every tab the strip draws. Two cases: the label → pane → agent → workspace → "Terminal" order, and a paste envelope not naming a tab. Its module gets `#[allow(clippy::unwrap_used)]`, as the crate's other fixture-parsing test modules do. |

No production source changed outside `redact.rs`.

## What ran

| Command | Result | Log |
| --- | --- | --- |
| `cargo test --locked -p spaceport-osc52 -p spaceport-truncate -p spaceport-web-url -p spaceport-release-notes` | 22 passed, 0 failed | [`a38-display-corpora.log`](g591-logs/a38-display-corpora.log) |
| `cargo test --locked -p spaceport-terminal --lib` | 80 passed, 0 failed | [`a38-terminal-emulator.log`](g591-logs/a38-terminal-emulator.log) |
| `cargo test --locked -p spaceport-chat-core --lib -- briefing_pending:: approvals::` | 16 passed, 0 failed | [`a38-approvals-chat-core.log`](g591-logs/a38-approvals-chat-core.log) |
| `cargo test --locked -p spaceport-acp --bins -- codex::bridge::tests:: mirror::transcript::tests:: session::tests::contract::` | 122 passed, 0 failed | [`a38-a41-acp-approvals-and-export.log`](g591-logs/a38-a41-acp-approvals-and-export.log) |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- config_diagnostic:: log_window:: log_targets:: window::clipboard:: links:: terminal::links:: sidebar::tests::pane_names:: window::tab_strip:: close_modal:: notifications:: control::client::local:: window::file_drop::` | 425 passed, 0 failed | [`a38-a41-gpui-display-and-bundle.log`](g591-logs/a38-a41-gpui-display-and-bundle.log) |
| `cargo test --locked -p spaceport-diagnostics -p spaceport-control-protocol --lib` | 57 + 35 passed (34 + 1 ignored), 0 failed | [`a41-diagnostics-and-protocol.log`](g591-logs/a41-diagnostics-and-protocol.log) |
| `cargo test --locked -p spaceport-client --lib -- text:: tests::errors:: tests::version_mismatch::` | 14 passed, 0 failed | [`a41-client-error-classes.log`](g591-logs/a41-client-error-classes.log) |
| `cargo test --locked -p spaceport-core-client --lib -- tests::stale:: tests::file_read:: tests::put:: tests::machine:: tests::machine_manage:: error::` | 17 passed, 0 failed | [`a41-core-client-classes.log`](g591-logs/a41-core-client-classes.log) |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- control::client::local::` and `cargo test --locked -p spaceport-client --lib -- text::` (after the review round) | 18 and 3 passed, 0 failed | [`a41-redaction-fix-round-two.log`](g591-logs/a41-redaction-fix-round-two.log) |
| the same two suites again (open value held to end of line) | 18 and 3 passed, 0 failed | [`a41-redaction-open-value-sticky.log`](g591-logs/a41-redaction-open-value-sticky.log) |
| the same two suites again (every quote form arms the continuation) | 18 and 3 passed, 0 failed | [`a41-redaction-fastpath-quote-forms.log`](g591-logs/a41-redaction-fastpath-quote-forms.log) |
| the same two suites again (unescaped closer, lone quote) | 18 and 3 passed, 0 failed | [`a41-redaction-unescaped-closer.log`](g591-logs/a41-redaction-unescaped-closer.log) |

The suites `a5ks-adversarial.md` named still pass unchanged at this revision, including every
fixture it attributed: OSC 52 bounds, terminal escape and clipboard queries, config-diagnostic
sanitizing, release-note markdown, `spaceport-web-url` scheme refusals, terminal link reading,
pane link answers, the macOS pasteboard reader, pending approvals, ACP approval bridging,
diagnostic span fields, crash-message sanitizing, the log export header and mode, ACP export
redaction, client error classes, unsupported and stale refusals, version mismatch, disconnected
reason sanitizing, and unknown-not-empty catalog and socket answers.

After `cargo fmt --all`, the two suites holding the new tests were run once more, unchanged:
[`a38-a41-gpui-and-client-after-fix.log`](g591-logs/a38-a41-gpui-and-client-after-fix.log) —
425 and 14 passed. `cargo clippy --locked -p spaceport-gpui --bin spaceport --tests` and
`-p spaceport-client --lib --tests`, both with `-D warnings`, are clean, as are
`cargo fmt --all -- --check`, `just check-file-size`, `just check-sorted`,
`just check-conventions`, `just check-i18n` and `scripts/check-spec.sh`.

## A38 — content is not authority, and what the display does with it

The hostile fixture set is the one `a5ks-adversarial.md` lists; this pass adds only the surfaces
that had no fixture at all.

| Surface | Fixture | What it shows |
| --- | --- | --- |
| A tab's name in the strip | `spaceport_client::text::tests::a_tab_is_named_by_its_label_then_its_pane_then_its_agent_then_its_workspace` | Each fallback is the daemon's text and each is bounded by the function that names the row; the app's own word is only reached when the daemon offers nothing |
| A tab label that is a transport marker | `spaceport_client::text::tests::a_transport_envelope_does_not_name_a_tab` | A paste envelope is not a name, so the next text that reads as one names the tab |
| Close dialog naming | `close_modal::tests::pane_name::a_pane_name_drops_controls_and_is_bounded` (re-run) | A label of `ap\u{7}i\u{202e}bew` reaches the dialog as `apibew` |
| Sidebar pane names | `sidebar::tests::pane_names::*` (re-run) | The same hostile label is stripped in the row and its spoken name |
| Sidebar agent titles | `window::tab_strip::tests::agent_title::a_title_loses_what_untrusted_text_may_not_carry` (re-run) | `one\u{a}\u{202e}two\u{1b}` reaches the strip as `one two` |
| Filenames in a terminal drop | `window::file_drop::tests::rejects_control_characters_atomically_and_redacts_paths` (re-run) | A control character in a dropped path refuses the whole drop, and the message names no path |
| Notification text | `notifications::tests::notifications_bound_untrusted_text_and_preserve_position` (re-run) | Daemon text stays bounded and in place |

**One display observation, not fixed here.** `spaceport_client::text::tab_label` (the strip's
fallback when `[tab_labels] agent_title` is off) returns a daemon label as it stands: a label made
only of escapes and direction overrides is drawn as those characters rather than dropped, unlike an
agent terminal title, which `spaceport_truncate::agent_terminal_title` sanitizes. Nothing here
exercised a drawn frame, so this is a code read of
`crates/spaceport-client/src/text.rs:59` and its caller
`crates/spaceport-gpui/src/window/tab_strip/agent_title.rs:34`; it is inert text either way and
changes no authority, but it is a visible difference between two names in one strip. Fixing it is
a display decision this row does not take.

## A41 — truthful diagnostics, and the disclosure found

| Claim | Fixture | What it shows |
| --- | --- | --- |
| A seeded secret in a quoted log record stays out of the bundle | `control::client::local::diagnostics::tests::seeded_secrets_in_quoted_log_records_do_not_reach_the_bundle` | The bundle's own path — the newest records of a rotated log pair, printed as the file quotes them, then redacted — keeps a typed `token` field, a `url` field whose query names a token, a `detail` field holding JSON with a password, a field whose password holds a space, a field whose password holds a quote, and a field whose password holds a quote and a space out of the file; the records themselves are still quoted |
| A pair past a harmless one loses its value | `diagnostics::tests::log_fields_and_words_that_look_like_credentials_are_replaced` | `?page=2&access_token=abc123`, `{"detail":"refused","api_key":"short"}` and a field carrying `{\"password\":\"hunter2\"}` all lose the value and keep the name |
| A quoted value holds the words after it | the same case list | A password holding a space redacts the rest of the line, a password holding an escaped quote, escaped twice, and a single-quoted value all lose the whole value, a passphrase holding both a quote and a space loses its tail as well, an escaped quote inside the value is never its closer (`--password="ab\"cd ef"` loses `ef`), a lone `"` opens nothing (`password=" hunter2"` loses the password), and the same holds when the word's first pair opens with a single quote or an escaped quote |
| Harmless pairs and addresses are left alone | the same case list | `url="https://example.test/a?page=2"` and `{"ok":true,"n":1}` come through unchanged, so the wider scan does not redact ordinary text |
| Version | `log_window::tests::an_export_header_names_the_app_version_and_the_platform`, `crash::tests::a_report_names_the_build_place_and_backtrace` (re-run) | An export's header names `app_version`, `os`, `arch`, `schema_version` and `dropped`; a crash report names `version:` |
| Distinct error classes | `spaceport_client::tests::errors::*`, `tests::version_mismatch::*`, `spaceport_core_client::tests::stale::*` (re-run) | Each class keeps its own kind and source; an older or newer daemon is named as a mismatch; a stale core is one refusal, not a class of them |
| Unsupported and unavailable | `spaceport_control_protocol::socket::tests::a_missing_server_is_reported_as_unavailable`, `protocol::app::tests::core_catalog::*`, `spaceport_core_client::tests::{file_read,put,machine,machine_manage}::*` (re-run) | A missing socket reads as unavailable, not zero; an unsupported route is refused before dispatch; unknown stays distinct from empty |

**Before the fix**, the new bundle test printed this, which is the disclosure it now prevents:

```
[2025-09-26 15:03:45] INFO  spaceport_client::request GET https://api.example.test/v1/items?page=2&access_token=ghp_16C7e42F292c6912E7710c838347Ae178B4a 200
[2025-09-26 15:03:45] WARN  spaceport_acp::session payload {"detail":"refused","password":"seedpass-Xq72Lm"}
```

Both lines were in the file a user would attach to a bug report. The root cause was the same in
both shapes: `Redactor::line` examined only the first `name=value` or `name:value` of a word, and
returned a URL untouched because a scheme's own colon is not a secret name. `redacted_pairs` now
walks every pair in the word, and a quoted value keeps its quotes so the text around it still
reads. A field whose JSON text escapes its quotes (`\"password\":\"…\"`) is covered too, because
that is how `Record::body` prints a field holding JSON.

**A second pass closed three more leaks in the same function**, each with a case in the tables
above. A quoted value holding a space splits into two words, and only the first was redacted, so
`…"password":"[redacted]" pass"}` printed the rest of the password: a value that does not close
inside its word now tells `Redactor::line` to redact the words after it, reusing the continuation
that a `password: hunter2` line already used. A value holding a quote ended at the escaped quote,
so `…"password":"[redacted]"cd"}` printed its tail: a value now ends only at its own last closing
quote. And a value opening with a delimiter of its own, `B=--password='x'`, was "redacted" while
`'x'` printed in full: a single-quoted value is a quoted value, and a bare value that opens with a
delimiter is redacted to the end of its word. The old outputs of the three repros were
`…\"[redacted]\" pass\"}`, `…\"[redacted]\"cd\"}` and `B=--password=[redacted]'x'`.

**A third leak in the same shape** was a value holding both a quote and a space: the words the
record split on included one ending with the value's own quote, which ended the continuation, so
the passphrase's tail printed. Redaction that starts on a value that did not close now holds to
the end of the line; a quote inside the value cannot end it. `api_key="two words" kept` documents
the cost — the words after the secret on that line go too — and the bundle test seeds a field
whose password is `seedquoted "seedsaid" seedtail`, which printed `seedtail` before this change.

**The line's first pair arms that same continuation for every quote form.** `Redactor::line` used
to decide it by hand, from a leading double quote alone, so `WARN x password='ab cd'` printed
`cd'` and an escaped-quote value printed its tail. It now asks `redacted_value` whether the value
closed, as the pairs path already did, so a single-quoted or escaped-quote value left open holds
the rest of the line; `token="abc"` still closes and keeps the words after it.

**A closer must be unescaped, and a lone quote opens nothing.** Two shapes still printed a
tail after that. A double-quoted value holding an escaped quote,
`WARN x --password="ab\"cd ef"`, read the quote inside `\"` as its closer, so `ef"` printed;
`redacted_value` now refuses a quote preceded by an odd run of backslashes and reports the value
open. And a word that was nothing but the opening quote, `WARN x password=" hunter2"`, reported
itself closed by its own last character, so the password printed; the bare-mark fallback now
needs something in front of the mark. The #1018 JSON-closer shapes still resolve closed, since
their last quote is unescaped.

## Limits

- **No native, live or daemon step ran.** Neither runtime leg can leave `not_run`: A38 needs hostile
  content drawn in a real window against a real daemon with the process's file and network activity
  observed, and A41 needs an export from a live daemon's own log. Nothing here observed a process, a
  socket, a window or a network.
- **One platform.** macOS 15.7.1 arm64 only. Linux and Windows are unrun, and #324 wants a record
  per platform.
- **Correlation is still absent from the product.** SP-021 asks diagnostics to correlate an action
  with its target, connection epoch and backend observations. A record carries `target`, span
  names, and typed fields such as `category`, `operation`, `error_kind` and `raw_os_error`; no
  record carries an epoch, boot id or operation id field, and the client's only epoch is the core
  catalog's, named in a status line rather than in a log record
  (`crates/spaceport-gpui/src/control/client/app.rs:56`). This is a product gap, reported rather
  than patched, and it is the one A41 sub-claim these tests cannot reach.
- **The bundle's own header is unasserted.** `gather()` reads the running app's settings paths and
  state directory, so a test over its header would point at a user's home; the version is instead
  proven through the export header and the crash report above.
- **Redaction stays heuristic.** The redactor prefers hiding a harmless value to leaking a secret,
  but it cannot promise to find a secret in text that names none: a bare token with no pair, prefix
  or long mixed run of its own is kept, and that is by design rather than a bound.
- **A bare value ends at its own word.** `password=say \"hi\" there` redacts `say` and keeps
  `\"hi\" there`: a value with no opening quote ends at the space, the same rule that keeps
  `later` in `password: hunter2 later`. Quoting the value is the covered shape
  (`cookie="say \"hi\" there"` loses all three words); the unquoted multi-word form is pinned by a
  table case rather than fixed.

## Registry

`A38` and `A41` keep `not_run` on `herdr1` and `core` in
[`plan/acceptance.json`](../plan/acceptance.json), with this file added to both legs' evidence
beside [`a5ks-adversarial.md`](a5ks-adversarial.md). Recording a leg as `passed` would claim the
native step above that did not run.
