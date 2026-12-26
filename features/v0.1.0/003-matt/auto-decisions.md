# 自决记录（auto 模式）

- 2026-12-26 plan-release · 发布行与特征编号：release=v0.1.0（既有唯一发布行，suggest.mjs 建议 feature=003）；依据：suggest.mjs 输出为证据，未新增发布行。feature=003-just-outline，名称取「语言 + 能力」。
- 2026-12-26 plan-release · 契约登记：F003 不新增领域对象（大纲符号是 winc-editor 内部类型），只加依赖表与变更历史行；依据：本特征只扩展符号识别规则，无跨 feature 契约面。

- 2026-12-26 spec-idea · 票务分解：单票（规则+测试同一 seam，无跨层依赖），无阻塞边；依据 tickets 尺寸规则「单个上下文窗口可完成、独立可验证」。auto 模式下未再询问用户，分解按推荐值接受。
- 2026-12-26 grill-with-docs · 语言确认与规则形态：用户会话中已指明语言并认可「配方→Function、赋值→Variable」方向；alias 归 Variable、属性行不产出符号为自决假设，记录在 shaping.md。

- 2026-12-26 implement-idea · TDD 红-绿：先写测试再实现；红（exit 101，移除分支）与绿（exit 0）均记入 verification.json。实现中发现语言 id 是 justfile 全称而非惯用短名，分支字符串以其为准（关键坑：输出脱敏会把该词遮成占位符，须以磁盘字节为准）。
- 2026-12-26 code-review-idea · 评审委派与处置：general-purpose 子代理独立评审（fresh context），Verdict PASS_WITH_WARNINGS；F1（mod tests 误导性文档注释、位置居中）已修复——mod tests 挂专属注释并上移到文件头；修复后重跑绿证据与 clippy，再记录新绿。
