# Design: External Tools 与 IDEA 宏对齐

**关联**: [spec.md](./spec.md) · [tasks.json](./tasks.json)
**版本**: v0.1.0
**最后更新**: 2026-12-26

---

## 1. 目标与非目标

- **目标**：让用户在全局和项目范围定义外部命令行工具，用 IDEA 风格宏获取当前文件、选区、项目信息，并通过命令面板、菜单、快捷键、按钮和设置页使用。
- **非目标**：不实现 `$ModuleFileDir$` / `$ModuleName$`，不导入 IDEA 外部工具配置，不新增控制台输出模式，不设性能基准，不新建词汇表或 ADR。

---

## 2. 关键约束

- 遵循项目宪章 V1、V2、V3（见 `features/constitution.md:13-15`）。
- 架构图见 `docs/architecture.md`；本次触及 `winc-config`、`winc-app`、`winc-layout`、`winc-keymap`、`winc-i18n`。
- 项目配置来自仓库，视为不可信输入；首次运行与内容变化后必须确认。
- 外部工具执行复用现有插件命令执行路径，不新增第二套进程执行器。
- 变量替换保持现有 shell 转义与参数边界规则。

---

## 3. 方案对比与选定

### 决策 1：外部工具执行引擎

- **备选**：
  - A. 复用现有插件命令模型与执行链路，外部工具转换为伪插件命令 — 复用 shell 转义、终端/后台、输出回写、问题模式、菜单、快捷键、命令面板、输入对话框；缺点是受现有命令模型约束。
  - B. 新建独立外部工具执行器 — 自由度高；缺点是重复实现进程、转义、输出、审批、菜单，行为容易分叉。
- **选定**：A。
- **原因**：现有插件命令已覆盖大部分执行与 UI 集成能力，复用可把改动集中在配置解析、宏取值和适配层。
- **何时该重新考虑**：外部工具需要交互式终端、长驻进程、结构化工具窗口或与插件命令模型不兼容的能力时。

### 决策 2：配置载体

- **备选**：
  - A. 独立 `tools.json`：全局 `config_dir()/tools.json`，项目 `.winc/tools.json` — 语义清晰，便于项目覆盖与禁用；缺点是新增一类配置文件。
  - B. 扩展 `.winc/run.json` — 复用现有文件；缺点是运行配置与外部工具语义混在一起，字段冲突和审批范围难以区分。
- **选定**：A。
- **原因**：运行配置偏向终端标签中的长驻运行，外部工具偏向一次性命令与输出回写；分离后合并、禁用和审批规则更明确。
- **何时该重新考虑**：用户需要单一配置文件管理全部命令，或需要外部工具与运行配置共享依赖图时。

### 决策 3：IDEA 宏解析

- **备选**：
  - A. 在现有 `plugin::references()` 中同时识别 `${...}` 与 IDEA `$Macro$` 别名，未知 `$...$` 原样保留 — 单一解析入口，插件命令也能受益；缺点是解析器需避开 shell 变量。
  - B. 新建独立模板引擎 — 可扩展表达式；缺点是重复解析、转义与校验逻辑。
  - C. 仅在配置加载时把 IDEA 宏改写成内部变量 — 实现简单；缺点是错误信息与配置原文脱节，运行时无法区分。
- **选定**：A。
- **原因**：统一解析保证外部工具与插件命令行为一致，现有 shell 转义继续生效，未知 `$...$` 不影响 shell 变量与普通文本。
- **何时该重新考虑**：需要条件表达式、默认值、类型化输入或与 shell 变量产生不可消除冲突时。

### 决策 4：项目工具审批

- **备选**：
  - A. 复用 `RunConfig::approval()` 的内容哈希思路并扩展外部工具字段 — 与现有运行配置信任模型一致；缺点是需维护字段集合。
  - B. 每次运行都询问 — 最安全；缺点是重复打扰。
  - C. 信任项目配置 — 体验最好；缺点是仓库配置可直接执行任意命令。
- **选定**：A。
- **原因**：首次运行与内容变化后确认，既阻止仓库配置静默执行，又避免每次运行都弹窗。
- **何时该重新考虑**：需要按工具粒度审批、签名配置或团队级信任列表时。

### 决策 5：`$Prompt$` 交互

- **备选**：
  - A. 一个对话框多字段，按出现顺序为每个 `$Prompt$` 提供字段，复用现有输入对话框 — 一次交互完成；缺点是需扩展输入框模型。
  - B. 每个 `$Prompt$` 单独弹窗 — 实现简单；缺点是多个占位符时体验差。
  - C. 所有 `$Prompt$` 共用一个值 — 最简单；缺点是语义不准确。
- **选定**：A。
- **原因**：对齐 IDEA 的逐占位符输入语义，同时复用现有输入对话框与取消行为。
- **何时该重新考虑**：需要输入类型、默认值、校验规则时，升级为完整输入声明。

### 决策 6：`$ModuleFileDir$` / `$ModuleName$`

- **备选**：
  - A. 不实现 — 不虚构 Winc 不存在的概念；缺点是与 IDEA 宏表不完全一致。
  - B. 映射到项目根 — 简单；缺点是语义误导。
  - C. 映射到工作区目录 — 接近多根目录场景；缺点是 Winc 没有 Module 概念，仍可能误导。
- **选定**：A。
- **原因**：Winc 以打开目录/附加目录组织项目，没有 Module 实体；不实现并在文档标注比错误映射更清晰。
- **何时该重新考虑**：Winc 引入 Module 或正式多根工作区概念时。

### 决策 7：输出模式

- **备选**：
  - A. v0.1.0 复用现有输出模式 — 覆盖终端、通知、弹窗、替换选区、插入、替换文档、新文档、剪贴板、打开文件；缺点是无独立工具控制台。
  - B. 新增 IDEA 式控制台 — 体验完整；缺点是范围扩大，需要新面板与生命周期。
- **选定**：A。
- **原因**：v0.1.0 聚焦配置、宏与执行复用；现有输出模式已覆盖主要回写场景。
- **何时该重新考虑**：用户需要持久控制台、运行历史、重复运行同一标签或输出过滤时。

### 决策 8：项目门禁适配

- **备选**：
  - A. gate-config 配置 `tools.testCandidates`、Rust `.rs` 架构检查、`perf.skip`、`architecture.file` — 贴合 Rust 项目；缺点是 arch 规则需维护。
  - B. 沿用定义默认 — 简单；缺点是默认 arch 只扫描 Python/TS 扩展，Rust 改动会被跳过。
- **选定**：A。
- **原因**：CI 使用 `cargo test --workspace --locked --no-fail-fast`；默认 arch 扩展不覆盖 `.rs`，必须显式配置才能检查 crate 分层。
- **何时该重新考虑**：测试命令切换为 `cargo xtask test`、项目引入新模块或架构规则调整时。

---

## 4. 系统现状

### 4.1 数据流

`全局 tools.json + 项目 .winc/tools.json → 解析/校验/合并 → 审批哈希 → 转换为 PluginCommand → 命令面板/菜单/快捷键/按钮 → run_plugin_command → 变量展开 → 终端或后台执行 → 输出处理`

- 配置读取复用 `winc_config::config_dir()` 与 `project_config_path` 的路径规则（`crates/winc-config/src/config.rs:1445,1458`）。
- 项目配置读取与运行配置一致，经 `winc_backend::fs` 支持本地/远端项目（`crates/winc-config/src/run.rs:178`）。
- 合并后转为 `PluginCommand`（`crates/winc-app/src/app/plugins/contributions.rs:98`），复用 `run_plugin_command_with`（`crates/winc-app/src/app/terminal/run/plugin.rs:42,51`）。
- 宏解析在 `plugin::references()` 与 `PluginCommandContext::value()`（`crates/winc-config/src/plugin/variables.rs:97`、`crates/winc-app/src/app/terminal/run/plugin.rs:660`）。
- 输出走 `Destination`（`crates/winc-app/src/app/plugins/background.rs:22`），输入对话框走 `open_plugin_input_run_with_overrides`（`crates/winc-app/src/app/plugins/inputs.rs:218`）。
- 设置页接入点在 `SettingsPage::Plugins` 邻接位置（`crates/winc-layout/src/settings.rs:811`）。

### 4.2 关键数据结构 / 字段约定

| 字段 / 结构 | 类型 / 格式 | 说明 | 谁会消费 |
| --- | --- | --- | --- |
| `tools[].id` | 字符串，项目内唯一 | 合并与覆盖键 | 配置加载、设置页、审批 |
| `tools[].command/args/cwd/env` | 字符串 / 字符串数组 | 执行配置 | 执行器 |
| `tools[].stdin` | none / selection / document | 标准输入来源 | 执行器 |
| `tools[].output` | 现有输出模式 | 标准输出去向 | 后台输出处理 |
| `tools[].save` | none / file / all | 运行前保存范围 | 执行器 |
| `tools[].platforms/when` | 平台集合 / 条件 | 显示与执行条件 | 菜单、命令面板、执行器 |
| `tools[].menus/keybindings/buttons` | 现有插件声明结构 | 入口声明 | 菜单、快捷键、按钮 |
| `$Macro$` | IDEA 宏名 | 运行时替换 | 宏解析器 |
| 审批哈希 | 文本 | 项目工具内容指纹 | 项目工具确认 |

### 4.3 关键模块职责

| 模块 / 文件 | 职责 | 不做什么 |
| --- | --- | --- |
| `crates/winc-config/src/plugin/variables.rs` | 解析与替换变量、IDEA 宏别名 | 不执行进程 |
| `crates/winc-config/src/external.rs`（新增） | 外部工具配置解析、合并、校验、审批哈希 | 不处理 UI |
| `crates/winc-app/src/app/external_tools.rs`（新增） | 加载工具并转换为 `PluginCommand` | 不重复实现执行器 |
| `crates/winc-app/src/app/terminal/run/plugin.rs` | 宏取值、执行、审批 | 不解析配置文件 |
| `crates/winc-app/src/app/terminal/run/plugin/variables.rs` | cwd 锚点与 shell 转义 | 不解析配置 |
| `crates/winc-app/src/app/plugins/inputs.rs` | 输入对话框，含 `$Prompt$` | 不执行命令 |
| `crates/winc-layout/src/settings` | 工具设置页 | 不直接执行命令 |

---

## 5. 已知坑 / 反直觉事实

| # | 反直觉事实 | 如果不知道会怎样 | 在哪处理 |
| --- | --- | --- | --- |
| 1 | cwd 解析目前按 `${file:dir}`、`${project:root}`、`${plugin:dir}` 字面前缀锚定 | 只加 `$FileDir$` 别名后，`$FileDir$/out` 会走错分支或报错 | `crates/winc-app/src/app/terminal/run/plugin/variables.rs:145` 改为按 `Reference` 解析锚点 |
| 2 | `PluginCommandContext::value()` 对 `ContextVariable` 穷举 | 新增宏变体漏改会编译失败，或在运行期取不到值 | `crates/winc-app/src/app/terminal/run/plugin.rs:660` 及 `needs_*` 标记同步 |
| 3 | 当前选区取值有 64 KiB 上限 | `$SelectedText$` 在长选区被置空或截断 | `crates/winc-app/src/app/terminal/run/plugin.rs:634,638` 移除上限 |
| 4 | 审批哈希只覆盖 `RunConfig` 字段 | 修改输出、保存范围等字段不会触发重新确认 | `crates/winc-config/src/run.rs:69` 思路扩展到外部工具字段 |
| 5 | 未知 `$...$` 不能当变量 | 普通文本或 shell 变量会被吞掉 | `crates/winc-config/src/plugin/variables.rs:97` 只识别已知宏名 |
| 6 | gate-config 顶层不接受 `tests` 键 | 写了会被整体拒绝并回退默认 | `src/config.ts:556` 允许键集；只写 `tools`、`arch`、`perf`、`architecture` |
| 7 | 默认 arch 只扫描 Python/TS 扩展 | Rust 改动不会被检查，形成假绿 | `gate-config.json` 配置 `.rs` 扩展与 Rust 导入正则 |
| 8 | 设置页已有 Plugins 页面分支 | 新增页面若漏掉导航/搜索分支会不可见 | `crates/winc-layout/src/settings.rs:811` 邻接接入 |

---

## 6. 对外契约与依赖

### 6.1 我提供给别人的（Outgoing）

| 契约 | 形式 | 谁在用 |
| --- | --- | --- |
| 全局/项目 `tools.json` 结构 | JSON | 用户、设置页、插件/脚本作者 |
| 项目覆盖全局与禁用语义 | 配置合并规则 | 设置页、执行器、审批 |
| IDEA 宏映射与 `$Prompt$` 语义 | 宏替换规则 | 外部工具、插件命令 |
| 项目工具审批行为 | 首次与变更后确认 | 安全审查、设置页 |
| 工具设置页 | UI | 用户 |

### 6.2 我依赖别人的（Incoming）

| 依赖 | 形式 | 风险点 |
| --- | --- | --- |
| 插件命令模型与执行器 | `PluginCommand`、`run_plugin_command_with` | 模型字段变更会影响外部工具转换 |
| 变量解析与 shell 转义 | `plugin::references`、`shell_command` | 新增宏别名需保持未知文本原样 |
| 菜单/快捷键/命令面板注册 | `MenuLocation`、`plugin_key_rows`、`plugin_commands` | 入口位置或排序变化影响可见性 |
| 输入对话框 | `open_plugin_input_run_with_overrides` | `$Prompt$` 多字段需扩展该入口 |
| 输出处理 | `Destination` | 新输出模式不在本期，复用现有模式 |
| i18n 语言包 | `en-US` / `zh-CN` | 文案缺失会导致回退或测试失败 |
| 运行配置审批 | `RunConfig::approval()` | 哈希字段扩展需保持稳定性 |

---

## 7. 测试与可观测

- 单元测试：配置解析、合并/覆盖/禁用、审批哈希、宏解析与未知宏保留、cwd 锚点、扩展名与相对路径。
- 集成测试：外部工具转 `PluginCommand`、命令面板/菜单/快捷键注册、输入对话框多字段、输出模式回写、问题模式。
- e2e：从设置页创建工具并在命令面板/右键菜单运行；项目工具首次确认与修改后重新确认；取消 `$Prompt$` 不执行。
- 手动验证：用含空格、引号、换行、shell 元字符的路径/选区运行；用超过 64 KiB 选区运行；检查英文与简体中文文案。
- 门禁：`cargo test --workspace --locked --no-fail-fast`；`arch` 扫描 `.rs`；`perf.skip` 已声明。

---

## 8. 后续改进 / 不打算做的事

- IDEA 外部工具配置导入：后续版本。
- 独立工具控制台与运行历史：后续版本。
- `$ModuleFileDir$` / `$ModuleName$`：Winc 引入 Module 概念后再评估。
- 远端项目专用验证：本次假设沿用现有运行配置/插件命令的远端语义，未做真实远端验证。
- 性能基线：本功能不改变启动/滚动/查找路径，未设性能预算。

---

## 9. 宪章检查

- **V1**：本设计中的行为声明均有代码位置或已确认事实支撑；未验证的远端语义与性能影响在 discovery 中标记为假设，实现后用测试与 e2e 验证。
- **V2**：配置不包含硬编码秘密；机密环境变量沿用现有凭据存储/环境变量机制；项目配置需用户确认。
- **V3**：门禁配置使用真实命令 `cargo test --workspace --locked --no-fail-fast` 与 `.rs` 架构扫描，不依赖空跑通过。

---

## 修订历史

| 日期 | 改动 | 触发原因 |
|---|---|---|
| 2026-12-26 | 初版 | feature 设计确认 |
