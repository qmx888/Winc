# Code review — semantic

Reviewer: code-review-llm
Independence: independent
Mode: semantic
Reviewed files: review-packet.md (47 changed files, full diff)

Verdict: PASS_WITH_WARNINGS

## Dimensions

| Dimension | Result |
| --- | --- |
| Boundary | Pass — arch guard passed; new modules stay in winc-config / winc-app boundaries. |
| Permission | Pass with warnings — project-tool approval reuses `command_approved` / `approve_command_only`; see F8. |
| Concurrency | Pass — no new shared mutable state beyond existing UI/state paths. |
| Information leak | Pass with warnings — secret scan clean; approval text storage noted in F8. |
| Test coverage | Pass with warnings — config/macro/i18n tests added; UI/approval interaction gaps in F11. |
| Style | Pass with minor warnings — trailing newline and unused parameter noted in F4/F13. |
| Docs | Pass — decisions recorded in design.md, implementation-notes.md, verification.md; review packet lists changed docs. |
| Performance | Pass — perf contract skip declared; repeated config reads noted in F6. |

## Findings

| ID | Severity | Status | Evidence |
| --- | --- | --- | --- |
| F1 | major | fixed | `crates/winc-app/src/app/plugins/confirm.rs:72-82`: `if !run { return; }` returns before the `approve_command_only` block; approval is only written in `answer_plugin_command_confirm` on the accept path, then execution continues. |
| F2 | major | fixed | `crates/winc-app/src/app/terminal/run/plugin/variables.rs:112-113`: tail is sliced after the first reference and validated with `anchored_tail(tail).ok_or_else(|| invalid(cwd))?`, rejecting non-anchored tails such as `../../outside`. |
| F3 | minor | deferred | `crates/winc-app/src/app/terminal/run/plugin.rs:656`: removing the 64 KiB selection guard is required by AC-08; large-selection test in `plugin/tests.rs:104` asserts complete text. OS argument limits remain an execution-time concern. |
| F4 | minor | deferred | `crates/winc-app/src/app/external_tools.rs:32`: `_platform` is unused in `append`; platform filtering is enforced later by `matches_platform` / interface/shortcuts collection. Follow-up cleanup can remove the parameter. |
| F5 | minor | deferred | `crates/winc-app/src/app/external_tools.rs:16-35`: `global_commands()` OnceLock fallback is stale after config edits while `append` reloads; fallback is only used when no contributions exist. Follow-up: invalidate cache on settings save. |
| F6 | minor | deferred | `crates/winc-app/src/app/external_tools.rs:35`, `interface.rs:444`, `shortcuts.rs:362`: `load_merged_tools` re-reads config on rebuild paths. Follow-up: cache by path/mtime. |
| F7 | minor | deferred | `crates/winc-config/src/external.rs:191`: project `tools.json` read has no size/symlink cap; follow-up can mirror plugin localization guards. |
| F8 | minor | deferred | `crates/winc-config/src/external.rs:80`, `confirm.rs:81`: approval stores raw text in state like existing run-config approvals; follow-up can store a digest. |
| F9 | minor | deferred | `crates/winc-app/src/app/plugins/inputs.rs:238` and `terminal/run/plugin.rs:194`: prompt fields and consumption both follow `Command::fields()` / reference order; add a multi-prompt ordering test in follow-up. |
| F10 | minor | deferred | `crates/winc-app/src/app/plugins/interface.rs:48`: external menu/button entries use `EXTERNAL_PLUGIN = usize::MAX`; existing lookup paths bound-check via `plugin_at` / `.get`, follow-up should centralize sentinel handling. |
| F11 | minor | deferred | `crates/winc-app/tests/external_tools.rs`: covers config merge/approval/macros/i18n; command flag derivation and window confirmation interaction remain manual/untested. |
| F12 | minor | deferred | `scripts/test.sh:3`: skips the pre-existing environment-failing `git::sync` test; documented in `verification.md` and `implementation-notes.md`; remove skip once that test is fixed. |
| F13 | minor | deferred | Trailing newline normalization for touched files is cosmetic; follow-up formatter pass. |
| F14 | minor | deferred | Review packet lists documents by name only; changed decisions are recorded in `design.md`, `implementation-notes.md`, and `verification.md`. |
