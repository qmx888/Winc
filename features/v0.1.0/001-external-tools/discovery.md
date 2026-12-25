# Discovery — External Tools + IDEA 宏对齐

**日期**：2026-12-26
**轨道**：full-sdd
**版本/Feature**：v0.1.0 / F001-external-tools

## 已验证事实

| # | 事实 | 证据 |
| --- | --- | --- |
| 1 | 项目是 Rust workspace，成员为 `crates/*` 与 `xtask`，默认成员 `crates/winc` | `Cargo.toml:1-4` |
| 2 | CI 在 macOS/Linux/Windows 执行 fmt、clippy `-D warnings`、doc `-D warnings`、测试 | `.github/workflows/ci.yml:265,300,303,383` |
| 3 | 项目宪章为 V1（行为声明必须验证）、V2（禁止硬编码秘密）、V3（绿色门禁必须真实执行） | `features/constitution.md:13-15` |
| 4 | 现有项目级运行配置路径为 `.winc/run.json`，由 `run_configs_path` 定义 | `crates/winc-config/src/run.rs:167` |
| 5 | `RunConfig` 含 name/command/args/cwd/env/depends_on 等字段 | `crates/winc-config/src/run.rs:47` |
| 6 | `RunConfig::approval()` 已按内容生成审批原文，用于项目配置变更后重新确认 | `crates/winc-config/src/run.rs:69` |
| 7 | 运行配置读取入口为 `load_run_configs`，配置来自仓库时由调用方决定是否询问 | `crates/winc-config/src/run.rs:178` |
| 8 | 插件命令模型 `plugin::Command` 已包含 shell/terminal/platforms/stdin/output/save/problemPatterns/runOnSave/when/confirm/requires | `crates/winc-config/src/plugin/command.rs:26` |
| 9 | 插件变量 `ContextVariable` 已有文件、选区、项目根、Git、host 等取值 | `crates/winc-config/src/plugin/variables.rs:9` |
| 10 | 变量解析 `references()` 目前只识别 `${...}` 写法 | `crates/winc-config/src/plugin/variables.rs:97` |
| 11 | 菜单可挂载位置已有 file/folder/tab/editor/selection/project/commit/change/branch/tag/stash/repository | `crates/winc-config/src/plugin/interface.rs:16` |
| 12 | 插件命令的完整标识、来源、输入、平台、条件等由 `PluginCommand` 承载 | `crates/winc-app/src/app/plugins/contributions.rs:98` |
| 13 | 插件命令执行入口为 `run_plugin_command_with` / `run_plugin_command_with_overrides` | `crates/winc-app/src/app/terminal/run/plugin.rs:42,51` |
| 14 | 宏取值集中在 `PluginCommandContext::value()`，行列号由 `position()` 计算 | `crates/winc-app/src/app/terminal/run/plugin.rs:643,660` |
| 15 | 当前选区取值有 64 KiB 上限（`range.len() > 64 * 1024` 与 `slice.len_bytes() <= 64 * 1024`） | `crates/winc-app/src/app/terminal/run/plugin.rs:634,638` |
| 16 | cwd 解析目前按 `${file:dir}`、`${project:root}`、`${plugin:dir}` 字面前缀锚定 | `crates/winc-app/src/app/terminal/run/plugin/variables.rs:145` |
| 17 | 插件命令已进入命令面板 | `crates/winc-app/src/app/input/palette.rs:225,489` |
| 18 | 后台插件命令输出目标已支持 Notify/Popup/Edit/NewDocument/Clipboard/Open/OpenFolder | `crates/winc-app/src/app/plugins/background.rs:22` |
| 19 | 插件输入对话框入口为 `open_plugin_input_run_with_overrides` | `crates/winc-app/src/app/plugins/inputs.rs:218` |
| 20 | 插件快捷键行由 `plugin_key_rows` 提供 | `crates/winc-app/src/app/plugins/key_rows.rs:486` |
| 21 | 设置页已有 Plugins 页面分支，可作为新增 Tools 页的接入点 | `crates/winc-layout/src/settings.rs:811` |
| 22 | 用户级配置路径为 `config_path()`，项目级配置路径为 `project_config_path(root)` | `crates/winc-config/src/config.rs:1445,1458` |
| 23 | 运行配置相关内置动作位于 `Action::RunConfiguration` | `crates/winc-keymap/src/action.rs:515` |
| 24 | i18n 语言文件通过 `include_str!` 编译期打包，当前有 `en-US` 与 `zh-CN` | `crates/winc-i18n/src/catalog.rs:15` |
| 25 | 全量测试命令在 README 中为 `cargo xtask test --all`，xtask 只测改动 crate | `README.md:141-142`、`xtask/src/dev.rs:353` |
| 26 | 仓库当前无 `GLOSSARY.md`、`docs/`、`docs/adr`；`AGENTS.md` 已有 crate 职责表 | 文件检索结果；`AGENTS.md:14-39` |

## 同类实现

- 项目级运行配置：`crates/winc-config/src/run.rs:47,69,167,178`（审批哈希与读取流程可复用）
- 插件命令与宏变量：`crates/winc-config/src/plugin/variables.rs:9,97`、`crates/winc-config/src/plugin/command.rs:26`
- 菜单/快捷键/命令面板/输出回写：`crates/winc-config/src/plugin/interface.rs:16`、`crates/winc-app/src/app/input/palette.rs:225`、`crates/winc-app/src/app/plugins/background.rs:22`
- 无现成 External Tools / `tools.json` 实现（本次检索 `crates/` 无命中）。

## 开放决策（已确认）

| # | 决策 | 结论 | 备选/说明 |
| --- | --- | --- | --- |
| D1 | 配置载体 | 独立 `tools.json`：全局 `config_dir()/tools.json`，项目 `.winc/tools.json` | 不扩展 `.winc/run.json` |
| D2 | v0.1.0 交付范围 | 核心 + 设置页：配置/宏/执行/菜单/快捷键/命令面板/设置页 | IDEA 导入与控制台后续 |
| D3 | `$ModuleFileDir$` / `$ModuleName$` | 不实现 | Winc 无 Module 概念，文档标注 |
| D4 | `$Prompt$` | 一个对话框多字段，按出现顺序每个 `$Prompt$` 一个字段 | 不共用单值 |
| D5 | 项目外文件相对路径 | 回退绝对路径 | 不报错中止 |
| D6 | IDEA `$Macro$` 生效范围 | 外部工具 + 插件命令统一解析，未知 `$...$` 原样保留 | 不仅限外部工具 |
| D7 | `$SelectedText$` 大小上限 | 不设上限，按选区原文传入 | 取消现有 64 KiB 限制 |
| D8 | 控制台输出 | v0.1.0 先复用现有输出模式（terminal/notify/popup/replace 等） | 不新增 `console` |
| D9 | 架构图 | 创建 `docs/architecture.md`，只覆盖本次触及模块并写未覆盖清单 | 已按 architecture-format 创建 |
| D10 | 性能契约 | `perf.skip`：不改启动/滚动/查找等性能路径 | 不跑 `cargo xtask bench` |
| D11 | 测试命令候选 | `cargo test --workspace --locked --no-fail-fast` | 与 CI 全平台命令一致 |
| D12 | 架构检查规则 | 配置 `.rs` 扩展与 Rust crate 分层规则 | 见 gate-config.json |
| D13 | gate overrides | 无额外覆盖，全部使用定义默认 | 仅写入 tools.testCandidates、perf.skip、arch、architecture |
| D14 | 词汇表/ADR 路径 | 保持默认 `GLOSSARY.md` / `docs/adr`，本次不新建、不声称术语/ADR | 现有仓库无这两个路径 |

## 待确认假设

- 假设外部工具在远端项目中的配置读取与执行语义可完全沿用现有运行配置/插件命令路径；本次未运行远端环境验证。
- 假设新增外部工具配置加载与设置页对启动性能无可测影响；本次以 `perf.skip` 声明，未跑基准。

## Gate 配置草稿

已落盘 `features/v0.1.0/001-external-tools/gate-config.json`，内容要点：

- `tools.testCandidates`：`cargo test --workspace --locked --no-fail-fast`
- `tools.testCandidates`：`cargo test --workspace --locked --no-fail-fast`（与 CI 一致）
- `arch`：`.rs` 扩展 + Rust `use` 导入正则 + crate 分层规则（winc-core/winc-config/winc-i18n/winc-layout/winc-keymap）
- `perf.skip`：External Tools 配置/宏/UI 功能，不改启动、滚动、查找等性能路径
- `architecture.file`：`docs/architecture.md`
- `overrides`：无

## 宪章条款清单

项目 `features/constitution.md` 当前条款：

- V1：行为声明必须经验证（测量、脚本复现或测试覆盖），否则标记为 `hypothesis`
- V2：不得硬编码密码、密钥、`api_key` 或 `access_token`，秘密来自环境
- V3：绿色门禁必须真实执行命令或比对证据摘要，空跑不算通过

本次不覆盖宪章条款；确认物不写入 `constitution.articles`。

## 确认物路径

- 术语表：默认 `GLOSSARY.md`（本次不新建、不声称术语）
- ADR：默认 `docs/adr`（本次不新建、不声称 ADR）
- 架构图：`docs/architecture.md`（已创建第一版）
