---
paths:
  - "crates/winc-editor/**"
---

# 符号识别（大纲）规则扩展

给语言加大纲/符号识别规则的约束，来自 003-matt（Justfile 大纲）。

## 语言分支与正则

- MUST 用 `winc-syntax::languages()` 语言表中各语言的 id 全称作为 `recognize` 分支的匹配字符串，NEVER 用惯用短名或扩展名——不一致时分支永不命中
- MUST 新语言的规则正则覆盖「无修饰的最简形式」（如 `build:`），先写「文本 → `Symbol` 列表」行为测试并跑红再实现
- MUST 与同文件既有分支同形：顶层 `LazyLock<Regex>` 常量 + 中文文档注释 + 行级分支 + `found` 取名字列，参照 makefile / shell / jai 分支
