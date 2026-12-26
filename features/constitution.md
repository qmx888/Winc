# Constitution (project-owned)

## 方法论条款

Global law for THIS project. The articles below are methodology defaults; a project may
rewrite, add or delete them in its own copy (numbering, count and content are project-owned), and
`gate-config.constitution.articles` can still override individual articles by id for one run. A
design that violates any article of the project copy is a blocker, not a trade-off.

| Article | Rule |
| --- | --- |
| V1 | A behaviour claim in a document must be verified: measured, reproduced by a script, or covered by a test. An unverified claim belongs in memory, marked `hypothesis`. |
| V2 | No hardcoded passwords, secrets, `api_key`, or `access_token`. Secrets come from the environment. |
| V3 | A green gate must mean something really ran: a check executes a real command or compares an evidence digest — an empty-run check is a false pass. |

Each article maps to a machine check where one exists; where it does not, the constitution
check in design review is the enforcement point. "Partially machine-enforced" is the honest
status and must be stated as such. Project articles (package structure, layering, authorisation
flow) are confirmed per project — they do not belong in this shipped default.

## 项目条款
| ID | Rule |
| --- | --- |
| C1 | 公开的 Rust 条目必须写文档；`unsafe_code = "deny"`，任何 `unsafe` 块必须带 SAFETY 注释并说明成立条件。 |
| C2 | `winc-app`、`winc-editor`、`winc-preview` 不得直接调用 `std::fs` 或 `Path` 文件访问方法，必须经 `winc_backend::fs` 访问文件；路径规范化必须使用 `winc_config::files::canonicalize`。 |
| C3 | 工作区内部的模块依赖必须遵守 `xtask/src/dev.rs` 的 `LAYERS` 分层表；不得新增未登记的内部依赖，也不得让下层 crate 反向依赖 `winc-app`。 |
| C4 | 新增用户可见界面文案必须同时进入 `en-US` 与 `zh-CN` 的 Fluent 语言包，不得在代码中硬编码用户可见字符串。 |
| C5 | 提交标题必须遵循 `type: subject` 且只用 printable ASCII，禁止 scope 括号；面向 `dev` 的 PR 必须关联 Issue 并签署 CLA。 |
