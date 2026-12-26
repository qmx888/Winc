# Harvest — 003-matt（Justfile 大纲识别）

> 策略：`harvest`（信号：existing-layer、many-files）。目录 `.agents/rules/`。
> 模块观察与结论如下表；落盘规则经 `module_rules` 工具写入。

| 模块 | 信号 | 结论 | 依据 |
|------|------|------|------|
| crates/winc-editor | repeat-finding | write | 本轮 `recognize` 先以短名当分支串导致分支永不命中，后漏无参数配方，均由聚焦测试暴露；规则落盘 `.agents/rules/winc-editor-symbols.md`（见 implementation.md） |
| crates/winc-editor | many-files | write | 同文件 makefile（:756）与 shell（:782）分支先例；规则落盘 `.agents/rules/winc-editor-symbols.md`，评审 review.md Standards 轴确认一致 |
| crates/winc-editor | existing-layer | write | 新语言规则必须配「文本 → 符号列表」行为测试（1–2 个聚焦用例），实施前先跑红；本轮红（exit 101）/绿（exit 0）账本见 verification.json，规则落盘 `.agents/rules/winc-editor-symbols.md` |

## 术语 / ADR / 架构

- 术语：无
- ADR：无
- 架构：crates/winc-editor（符号识别规则扩展，见 docs/architecture.md「未覆盖」清单中 winc-editor 的导航部分）。
