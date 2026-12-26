# Shaping — Justfile 大纲识别

> grill-with-docs 产物。会话中已与用户对齐（用户先提出「类似 make 的」语言没有大纲，并确认是 justfile），宪章 V1–V3 与 C1–C5 已读；auto 模式下剩余决策按推荐值自决，见文末假设。

## 目标

`.just` / justfile / `Justfile` 文件（语言 id `just`，winc-syntax 已有定义与 limn 高亮）在大纲面板中列出配方与变量，不再显示「文档里没有识别出符号」。

## 设计树（全部已定）

- **落点**：`crates/winc-editor/src/navigation/symbols.rs` 的 `recognize` 加 `"just"` 分支。
  - 高亮不动（limn 规则已存在）；LSP 符号路径不动（Justfile 无 server）。
- **识别规则**（正则，行级，与 makefile 分支同构）：
  - 配方头 → `SymbolKind::Function`：行首 `@?name args…:`，冒号后不紧跟 `=`（排除 `:=`），名字集 `\w-`（对齐 makefile 的 `MAKE_TARGET` 字符集，补充 `-`）。
  - 顶层赋值 → `SymbolKind::Variable`：行首 `name := …` 或 `name += …`。
  - `alias name :=` → `SymbolKind::Variable`（别名行为与赋值同形，不单列）。
  - `import` / `mod` 行 → `SymbolKind::Module`（引用另一 justfile）。
- **层级**：Justfile 顶层结构是平的，全部 `level = indent`（0），无嵌套。
- **测试**（`#[cfg(test)]` 聚焦用例，项目规范每功能 1–2 个）：
  1. 配方（带参数、带 `@` 前缀、带 `[private]` 属性行跟随）列为 Function；
  2. `:=` 赋值列为 Variable，且不与配方头混淆（`x :=` 不进 Function）。

## 边界与明确不做

- 不做 recipe 体的子结构（`[group]`、`[private]` 等属性行不是符号）。
- 不做内容式语言猜测（未保存文件的语言探测是另一件事，与本特征无关）。
- 不改 `OutlineEmpty` 语义与大纲 UI。

## 假设（自决记录）

1. `alias name :=` 归为 Variable 而不是 Function：别名是绑定不是可执行单元；与赋值同形，单独建规则的成本换不来层级差异。
2. 配方名的字符集取 `\w-`（Just 官方允许名字中带 `-`、`_`；`%` 参数占位只出现在参数里，不出现在名字首段）。
3. 属性行 `[private]`、`[linux]` 不产出符号，跟随其配方；测试只断言配方本身。
