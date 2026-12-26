# Tickets — Justfile 大纲识别

单一切片即可完成：规则、测试与验收都在符号提取这一个 seam 上，无跨层依赖。

| # | 标题 | Blocked by | 交付 |
|---|------|-----------|------|
| 01 | 为 just 语言加符号识别规则与测试 | 无 | .just/justfile/Justfile 文件在大纲面板列出配方（Function）与变量（Variable）；`import`/`mod` 列为 Module；spec 中的三个 Gherkin 场景全部通过 |

已按 auto 模式自决接受该分解（单票、无阻塞边）；记录见本目录 auto-decisions.md。
