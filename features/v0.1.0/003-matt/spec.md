# Spec — Justfile 大纲识别

## Problem Statement

用户打开 `.just` / justfile / `Justfile`（语言 `just`）时，高亮正常（limn 规则已有），但大纲面板显示「文档里没有识别出符号」——配方（recipe）和变量是这类文件的结构主体，用户无法通过大纲导航。

## Solution

在符号识别模块为 `just` 语言加识别规则：配方头列为函数、顶层 `:=`/`+=` 赋值列为变量、`import`/`mod` 列为模块。大纲面板（既有 UI）无需改动即可显示。

## User Stories

1. As a Just 用户，我想在大纲面板看到每个配方的名字，以便直接跳到要改的配方。
2. As a Just 用户，我想看到顶层变量赋值，以便了解文件里定义了哪些配置值。
3. As a Just 用户，我想让带参数的配方（`recipe arg:`）也出现在大纲里，以便区分不同入口。
4. As a Just 用户，我想让带 `@` 前缀的静默配方同样列出，以便不遗漏任何入口。
5. As a Just 用户，我想看到 `import` / `mod` 引用，以便知道这个文件拆分了哪些子文件。

## Scenarios

```gherkin
Scenario: 配方列为函数
  Given 语言为 just 的文档，内容含 "build:"（单独一行）与 "deploy target env:"
  When 提取符号
  Then "build" 与 "deploy" 各出现一次，种类为 Function

Scenario: 静默配方与属性行
  Given 内容含 "@test:" 与其后一行 "[private]"
  When 提取符号
  Then "test" 列为 Function，"[private]" 行不产出符号

Scenario: 赋值列为变量且不与配方混淆
  Given 内容含 "version := \"1.0\"" 与 "flags += \"--x\""
  When 提取符号
  Then "version" 与 "flags" 列为 Variable；"version" 不出现在 Function
```

## Implementation Decisions

- 规则加在符号识别模块的按语言分支中，仿 makefile 的目标正则（最近的同类实现：makefile 的目标规则与 shell 的函数规则）。
- 配方名允许 `-`/`_`；`@` 前缀剥离；冒号后紧跟 `=` 视为赋值而非配方（Just 的 `:=`）。
- 顶层结构是平的：所有符号 level 取行首缩进列，无嵌套语义。
- `alias name :=` 与普通赋值同形，归为 Variable（见 shaping.md 假设 1）。

## Testing Decisions

- 测试符号提取函数这一既有 seam（大纲 UI 建立在其上，不另开 seam）。
- 只测外部行为：输入文本 → 符号列表（名字、种类、行号），不测正则内部。
- 先例：同文件中 makefile / jai / markdown 分支的既有测试风格。

## Out of Scope

- Just 高亮与语法规则（已有）。
- `[private]`/`[group]` 等属性行作为符号。
- 未保存文件的内容式语言探测。
- 大纲 UI、收起状态、`OutlineEmpty` 语义改动。

## Further Notes

- 宪章 C2 不触及（winc-editor 内部，无文件访问新增）；C1 公开条目无需新增（`recognize` 为私有函数）。
