---
paths:
  - "crates/winc-config/**"
---

# winc-config module rules

- MUST 解析插件变量时通过 `plugin::references` 保留未知 `${...}` 原样，不丢弃未识别片段
- MUST 新增运行配置字段时同步扩展 `RunConfig::approval` 的审批哈希输入
- NEVER 让 `winc-config` 依赖 `winc-app`、`winc-editor` 或 `winc-layout`
