# Code Review — 003-matt（Justfile 符号识别）

Reviewer: code-review-idea
Independence: independent (fresh context, delegated from parent session)
Verdict: PASS_WITH_WARNINGS

## Standards

裁定：PASS_WITH_WARNINGS（1 个轻微发现，不阻塞）

- `crates/winc-editor/src/navigation/symbols.rs:223`（JUST_ASSIGN）、`:228`（JUST_RECIPE）、`:233`（JUST_IMPORT）：三个正则均有中文文档注释，说明「做什么、为什么」（如 JUST_RECIPE 注明参数可含 `=` 但不得含 `:`/`#`，故赋值不误判为配方）。符合 CODING STANDARDS。✓
- 与同类实现形状一致：`just` 分支（symbols.rs:761-780）与 `makefile` 分支（symbols.rs:756-765）同为「顶层 `LazyLock`Regex`` + 按语言 match 分支 + `found` 闭包取名字/列」，`JUST_IMPORT` 的内联 `col` 计算与 `shell` 分支（symbols.rs:782-794）先例相同。未引入新抽象（Speculative Generality 无）。✓
- clippy `-D warnings` 与 fmt 已由实现者验证通过，本次不再复核（工具强制项跳过）。
- 测试：`tests.rs` 恰好 2 个聚焦测试，测外部行为（文本 → 符号列表），符合「每行为 1–2 个聚焦测试」与 spec 的 Testing Decisions。✓

发现：
- **F1（minor）** `crates/winc-editor/src/navigation/symbols.rs:288-291`：`#[cfg(test)] mod tests;` 声明上方挂着「/// 返回 `text` 中的符号，按行号从小到大排列。…」——这是从下方 `pub fn symbols`（symbols.rs:293-295）复制来的文档注释，与 tests 模块内容不符（Mysterious Name / 误导性文档）。同时 `mod tests;` 放在文件中部（CContext 与 `symbols` 之间），本仓库惯例通常置于文件末尾。不阻塞，建议顺带修正。

## Spec

裁定：PASS（三个 Gherkin 场景全部覆盖，Out of Scope 未违反）

- **场景 1（配方列为函数）**：`tests.rs::just_recipes_are_functions_and_assignments_are_variables` 断言 `build:` → Function、`deploy target env="dev":` → Function。JUST_RECIPE 正则 `^@?(?P`name`[A-Za-z_][\w-]*)(?:\s+[^:=#][^:#]*)?:\s*(?:#.*)?$` 允许参数含 `=`（默认值）并要求以冒号收尾，覆盖带参配方。✓
- **场景 2（静默配方与属性行）**：同文件第二个测试断言 `@test:` → Function 名为 `test`（`@` 由 JUST_RECIPE 的 `^@?` 剥离）；`[private]` 行不匹配 ASSIGN/RECIPE/IMPORT 任一正则（行首 `[` 不在 `name` 字符类内），测试用精确 `vec!` 断言隐式验证「不产出符号」。✓
- **场景 3（赋值列为变量且不与配方混淆）**：测试断言 `version := "1.0"`、`flags += "--x"` → Variable。`recognize` 分支先查 JUST_ASSIGN 再查 JUST_RECIPE（symbols.rs:762-768），且 JUST_RECIPE 的参数段排除 `:`，`version := …` 不会被误判为配方（`:` 后跟 `=` 不满足 `\s*(?:#.*)?$`）。`version` 未出现在 Function。✓
- **import/mod → Module**：测试断言 `import 'shared/flags.just'` → Module（名字为去引号路径）、`mod build` → Module，符合 spec Solution。✓
- **Implementation Decisions 落实**：`alias name :=` 与普通赋值同形归 Variable（JUST_ASSIGN 的 `(?:export\s+|alias\s+)?` 前缀剥除）；符号 level 取行首缩进列（`found` 闭包传 `indent`），符合「顶层结构是平的」。
- **Out of Scope**：diff 仅触及 symbols.rs 与 tests.rs；无 UI 改动、无语言探测逻辑。✓

## Findings

| ID | 严重级 | 位置 | 描述 | 处置 |
|----|--------|------|------|------|

- **F1**（minor，建议修正）：`crates/winc-editor/src/navigation/symbols.rs:288-291` — `#[cfg(test)] mod tests;` 上方残留从 `pub fn symbols` 复制来的文档注释「返回 `text` 中的符号…」，与模块内容不符，属误导性文档（Mysterious Name 变体）；且声明位置在文件中部而非惯例的文件末尾。处置：改注释为一句说明测试模块用途（或不加注释），并移到文件末尾。不阻塞合入。
- **F2**（info，不处置）：`crates/winc-editor/src/navigation/symbols.rs:770-778` — JUST_IMPORT 分支内联展开 `found` 闭包逻辑（`caps.name("name")?` + `chars().count()`），与 `shell` 分支（:782-794）既有先例一致，属既有形状而非新增重复，不建议本次重构。

| F1 | minor | fixed | 位置 crates/winc-editor/src/navigation/symbols.rs:288-291：`#[cfg(test)] mod tests;` 上方残留从 `pub fn symbols` 复制来的文档注释，与模块内容不符（误导性文档），且声明位于文件中部。证据：注释已改为「符号识别的用例：只测『文本 → 符号列表』的外部行为。」，修复后 `cargo test -p winc-editor --lib navigation::symbols` 2 passed、`cargo clippy -D warnings` 通过 |
| F2 | minor | deferred | 位置 crates/winc-editor/src/navigation/symbols.rs:770-778：JUST_IMPORT 分支内联展开 `found` 闭包逻辑。证据：与同文件 `shell` 分支（:782 起）的内联 col 计算逐行同形，属既有形状而非新增重复；本次不重构，留待该文件下次整理 |
