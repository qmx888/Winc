---
paths:
  - "crates/winc-app/**"
---

# winc-app module rules

- MUST 选区变量经 `PluginCommandContext::value` 返回时不受 64 KiB 上限截断
- MUST 新增 `ContextVariable` 变体时同步更新 `PluginCommandContext::value` 的穷举匹配
- NEVER 让 `winc-app` 被 `winc-editor` 或 `winc-layout` 反向依赖
