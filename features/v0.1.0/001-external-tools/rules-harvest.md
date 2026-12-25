# 规则收割

规则策略为 `skip`，理由：rules-mode=off（启动输入默认）；本次为新增外部工具能力，无既有规则层要求，按开关跳过规则收割。

| 模块 | 信号 | 结论 | 依据 |
| --- | --- | --- | --- |
| crates/winc-config | 新增外部工具配置与 IDEA 宏解析 | 跳过 | rules-mode=off；未发现需沉淀的重复约定，见 `crates/winc-config/src/external.rs` 与 `plugin/variables.rs` |
| crates/winc-app | 外部工具命令适配与审批确认 | 跳过 | rules-mode=off；沿用现有插件命令链路，见 `crates/winc-app/src/app/external_tools.rs` 与 `plugins/confirm.rs` |
| crates/winc-i18n | 新增 tools 语言文件 | 跳过 | rules-mode=off；文案已按现有 catalog 约定加入，无需额外模块规则 |

- 术语：无
- ADR：无
- 架构：winc-config、winc-app、winc-i18n
