# Constitution (project-owned)

| ID | Rule |
| --- | --- |
| C1 | 公开的 Rust 条目必须写文档；`unsafe_code = "deny"`，任何 `unsafe` 块必须带 SAFETY 注释并说明成立条件。 |
| C2 | `winc-app`、`winc-editor`、`winc-preview` 不得直接调用 `std::fs` 或 `Path` 文件访问方法，必须经 `winc_backend::fs` 访问文件；路径规范化必须使用 `winc_config::files::canonicalize`。 |
| C3 | 工作区内部的模块依赖必须遵守 `xtask/src/dev.rs` 的 `LAYERS` 分层表；不得新增未登记的内部依赖，也不得让下层 crate 反向依赖 `winc-app`。 |
| C4 | 新增用户可见界面文案必须同时进入 `en-US` 与 `zh-CN` 的 Fluent 语言包，不得在代码中硬编码用户可见字符串。 |
| C5 | 提交标题必须遵循 `type: subject` 且只用 printable ASCII，禁止 scope 括号；面向 `dev` 的 PR 必须关联 Issue 并签署 CLA。 |
