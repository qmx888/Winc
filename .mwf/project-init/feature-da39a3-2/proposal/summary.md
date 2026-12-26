# project-init 提案摘要

- 工作树：`fable-lynx` @ `a22c012`
- 架构覆盖模块数：22 / 巡检清单模块总数：22
- 巡检基线：本工作树根目录没有 `AGENTS.md`、`GLOSSARY.md`、`features/constitution.md`、`mwf.config.json`；`.agents/rules/` 为空；`docs/architecture.md` 存在但仅覆盖 5/22 模块并列为 17 个「未覆盖」。

## 新增

- `AGENTS.md`：按当前工作树重建项目知识库，保留项目事实并修正 CI 描述。
- `docs/architecture.md`：全量重写为 22 个模块的架构图，每个模块有表格行与同名小节；补齐旧「未覆盖」的 17 个模块，保留 `## 未覆盖` 并写明 `- 无`。
- `features/constitution.md`：按用户要求写入 5 条可验证项目条款（文档/unsafe、文件访问边界、模块分层、双语界面文案、提交与 PR 规范）。
- `GLOSSARY.md`：新增 5 个术语（Winc、CPUI、外部工具、审批哈希、运行配置）。
- `.agents/rules/`：新增 3 个模块规则文件（`winc-config.md`、`winc-app.md`、`winc-i18n.md`），各 3 条。
- `mwf.config.json`：声明 `routing.mode: trail`、`gate-config.architecture.file: docs/architecture.md` 与 `gate-config.rules.dir: .agents/rules`。

## 不变

- `README.md`、`README.zh-CN.md`、`release/README.md`、`.github/**`、`.github/workflows/**`、`.winc/run.json`、`Cargo.toml`、各 crate 源码与测试不变。
- `.gitignore` 不改（`docs/` 仍被忽略，需在确认时知悉）。

## 与上一轮提案的差异

- 上一轮基于父 checkout `master`；本轮以当前 worktree `fable-lynx`（`a22c012`）为唯一事实源，工作树缺少上一轮文档，因此本轮全部按新增提案处理。
- 上一轮架构为 5 个模块 + 17 个未覆盖；本轮按巡检清单全量覆盖 22 个模块，不继承旧模块行与旧「未覆盖」清单。
- 上一轮 `AGENTS.md` 含「CI 用 `cargo xtask test`」说法，与 `.github/workflows/ci.yml` 不符；本轮改为 CI 自算受影响包并直接执行 clippy/doc/test，同时保留本地 `cargo xtask test` 命令。
- 上一轮规则提案使用无反引号英文条目；本轮按共享规则契约提供带反引号锚点的模块规则。
- 用户首轮确认要求「改出项目条款」，因此宪章从零条款改为 5 条来自已验证配置/脚本的硬约束。

## 风险与待确认

- `docs/` 被 `.gitignore:5` 忽略，`docs/architecture.md` 落盘后仍可能不在 git 跟踪中。
- `.agents/rules/` 当前为空目录，尚无初始化文件。
- 最终采用 `routing.mode: trail` 还是 `light`、以及 `gate-config.rules.dir` 是否显式声明，需在确认步骤确定。
