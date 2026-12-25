# 规则收割

规则策略为 `skip`，理由：rules-mode=off（启动输入默认）；本次补齐 T007 工具设置页，无既有规则层要求，按开关跳过规则收割。

| 模块 | 信号 | 结论 | 依据 |
| --- | --- | --- | --- |
| crates/winc-config | 外部工具配置写回 | 跳过 | rules-mode=off；未发现需沉淀的重复约定 |
| crates/winc-layout | 工具设置页分类与行模型 | 跳过 | rules-mode=off；沿用设置页通用行系统 |
| crates/winc-app | 工具设置页状态与操作 | 跳过 | rules-mode=off；沿用插件命令执行与配置写回 |

- 术语：无
- ADR：无
- 架构：winc-config、winc-layout、winc-app、winc-i18n
