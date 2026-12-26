# 01: 为 just 语言加符号识别规则与测试

**What to build:** .just / justfile / Justfile 文件在大纲面板列出配方（Function）与变量（Variable）；`import`/`mod` 引用列为 Module。三个 Gherkin 场景（配方列为函数、静默配方与属性行、赋值列为变量且不与配方混淆）全部通过。

**Blocked by:** None — can start immediately

**Status:** ready-for-agent

- [ ] `recognize` 增加 `"just"` 分支：配方头 → Function（`@` 前缀剥离、参数允许、`:=` 不算配方）、顶层 `:=`/`+=` 赋值 → Variable、`import`/`mod` → Module
- [ ] spec 的三个 Gherkin 场景以符号提取 seam 测试覆盖
- [ ] makefile / markdown 既有测试不受影响（全量 winc-editor 测试绿）
