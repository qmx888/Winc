# Code review — semantic

Reviewer: code-review-llm
Independence: independent
Mode: semantic
Verdict: PASS_WITH_WARNINGS

## Findings

| ID | Severity | Status | Evidence |
| --- | --- | --- | --- |
| F1 | minor | deferred | disabled tools are serialized as bare id-only entries losing fields (`crates/winc-config/src/external.rs` `tools_json`) |
| F2 | minor | deferred | first New action may not open editor when tool list is empty (`crates/winc-layout/src/settings/tools.rs` `tool_sections`) |
| F3 | minor | deferred | variable insert appends to end rather than caret position (`crates/winc-app/src/app/settings/tools.rs` `insert_tool_variable`) |
| F4 | minor | deferred | test action saves draft before running (`crates/winc-app/src/app/settings/tools.rs` `test_tool_draft`) |
| F5 | minor | deferred | config validation errors are hardcoded Chinese (`crates/winc-config/src/external.rs` `validate_tools`) |

## Dimensions

- boundary: arch guard passed; modules stay within winc-config / winc-layout / winc-app layers.
- permission: project-tool approval flows unchanged.
- concurrency: no new shared mutable state beyond existing UI state.
- leak: secret scan clean; no secrets in added lines.
- style: follows existing settings page conventions.
- doc: design.md, implementation-notes.md, verification.md updated in sync.
- perf: perf contract skip declared; settings UI does not change startup/scroll/search paths.
