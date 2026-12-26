---
paths:
  - "crates/winc-i18n/**"
---

# winc-i18n module rules

- MUST 新增界面文案同时写入 `en-US` 与 `zh-CN` 语言包
- MUST 界面文案通过 `winc_i18n::t!` 宏与 Fluent 语言包获取，不硬编码用户可见文字
- NEVER 让 `winc-i18n` 依赖其他 workspace crate 或引入界面层类型
