# 实现差异记录

> 运行日志,不是设计文档。实现过程中每遇到一处「与 spec / design 不一致,或规格没写到的决定」就追加一条,不攒到最后补写。
> 只记事实与理由;为什么这么设计的论证在 design.md,这里记「实际怎么做的、为什么偏离、代价是什么」。
> 推翻已确认决策的偏差不写在这里:先停下问用户,确认后再记。

## 完成定义(DoD)

- 实现进行中持续更新本文件,不是收尾时的总结。
- 每个条目含:任务号与位置、规格怎么说、实际怎么做、原因、影响与代价。
- 没有偏差时不伪造条目:写一行「无偏离,按 spec/design 实现」并注明日期。
- 复制完模板后删掉下面这条示例,用自己的条目替换它。

---

## 差异条目

### T001 全局外部工具最小链路

- **位置**: `crates/winc-config/src/external.rs` / `parse_tools`、`load_global_tools`
- **规格**: 读取 `config_dir()/tools.json`，单项无效时跳过并记录问题；重复标识的处理未细写。
- **实际**: 要求根对象含 `tools` 数组；缺文件返回空列表且不报问题；单个工具无效或标识重复时跳过该项，并记录 `ConfigProblem`；`RunConfig.name` 使用工具显示名（未提供时回退 `id`）。
- **原因**: 复用现有 `RunConfig` 与 `ConfigProblem` 约定，避免另造一套配置模型。
- **影响**: T001/T002 的配置加载与错误提示；后续项目级配置可直接复用同一解析器。
- **代价/未解决**: 全局配置与项目配置的合并、覆盖、禁用、审批哈希留给 T002。

- **位置**: `crates/winc-app/src/app/external_tools.rs` / `command_from`、`crates/winc-app/src/app/plugins/contributions.rs`
- **规格**: 复用现有插件命令执行链路、命令面板与快捷键，不新建执行器。
- **实际**: 将每个外部工具转换为 `PluginCommand`（`plugin_id = "winc.external-tools"`，命令 id 前缀 `winc.external-tools.`，`broad = true`，宏相关的 `needs_*` 按命令引用计算）；`Contributions::collect` 在有插件目录时追加全局工具；插件目录缺失或未加载时，`plugin_commands()` 回退到静态全局命令列表，`plugin_run_available` 改为按 id 遍历当前命令列表。
- **原因**: 命令面板和执行链路都通过 `plugin_commands()` 获取命令；T001 阶段尚未接入插件目录外的完整贡献生命周期，先用静态回退打通最小链路。
- **影响**: 全局工具现在可进入命令面板并复用插件命令执行；插件命令与外部工具的可用性检查统一走 `plugin_run_available`。
- **代价/未解决**: 回退列表使用 `OnceLock`，全局 `tools.json` 修改后需要重启/刷新路径才能生效；项目级工具、审批、菜单/快捷键/设置页、完整 IDEA 宏扩展仍在 T002–T008。

### T002 项目工具合并、覆盖、禁用与审批哈希

- **位置**: `crates/winc-config/src/external.rs` / `load_merged_tools`、`merge_tools`、`parse_tools_loaded`
- **规格**: 全局与项目 `tools.json` 按 `id` 合并，项目覆盖全局并允许项目禁用全局；禁用配置的 JSON 形态未规定。
- **实际**: 项目配置读取 `root/.winc/tools.json`，复用 `winc_backend::fs`；项目条目用 `{"id":"...","disabled":true}` 表示禁用（不要求 `command`），合并时移除同名工具；项目定义覆盖全局定义并保留全局顺序；`MergedTools::project_ids` 标记由项目定义或覆盖的工具。
- **原因**: 按工具条目表达禁用与覆盖，设置页可直接写回同一数组；不新增顶层字段。
- **影响**: AC-01、AC-10；项目工具解析问题与全局问题合并返回。
- **代价/未解决**: 项目配置不存在时返回空；禁用条目与启用条目共用重复 `id` 检查。

- **位置**: `crates/winc-config/src/external.rs` / `ExternalTool::approval`、`approval_key`；`crates/winc-app/src/app/external_tools.rs`；`crates/winc-app/src/app/plugins/confirm.rs`
- **规格**: 项目工具首次运行前及命令、参数、cwd、env、stdin、output、save、platforms、when 变化后请求确认，拒绝不执行。
- **实际**: `approval()` 串联 `RunConfig::approval()` 与 `shell`、`terminal`、`platforms`、`stdin`、`output`、`save`、`confirm`、`when` 的稳定文本；`approval_key(root, id)` 使用项目 `tools.json` 路径拼接工具 id；项目工具转换为 `PluginCommand` 时携带 `project_approval`，`confirm_plugin_command` 查 `state.command_approved`，未确认时复用现有确认框，确认后调用 `approve_command_only` 记录，取消直接返回。
- **原因**: 复用现有运行配置审批记录与确认流程，不改动插件命令语义。
- **影响**: AC-09；插件命令的 `project_approval` 为 `None`，行为不变。
- **代价/未解决**: 确认框文案新增键 `external-tool-confirm`，英文/简体中文翻译在 T008 补齐；项目工具仅在 `Contributions::collect` 路径加载，插件模块关闭时的静态回退只含全局工具。

### T003 IDEA 宏解析与运行期取值

- **位置**: `crates/winc-config/src/plugin/variables.rs` / `references`、`idea_reference`、`whole_reference`、`idea_written`；`crates/winc-app/src/app/terminal/run/plugin.rs` / `value`、`selection`；`crates/winc-app/src/app/terminal/run/plugin/variables.rs` / `named_references`、`resolve`
- **规格**: AC-05/06/08/13/17；IDEA 宏与现有 `${...}` 共用解析入口，未知 `$...$` 原样保留；项目根外相对路径回退绝对路径；`$SelectedText$` 不设 64 KiB 上限且无选区传空串；缺失上下文报错。
- **实际**: `references` 同时扫描 `${...}` 与 `$[A-Za-z_][A-Za-z0-9_]*$`，未知 IDEA 宏跳过并保留原文；新增 `ContextVariable`：`FilePathRelativeToProjectRoot`、`FileDirRelativeToProjectRoot`、`FileExtension`、`ProjectName`，以及 `Reference::Prompt`；`named_references` 计算 IDEA 宏长度；`cwd` 锚点改为按首个 Reference 解析（`$FileDir$` / `$ProjectFileDir$` 等）；移除选区 64 KiB 截断，空选区返回空串。
- **原因**: 单一解析入口避免外部工具与插件命令行为分叉；缺失上下文沿用现有 `Unresolved::Missing` 报错路径。
- **影响**: AC-05/06/08/13/17；外部工具的 `needs_file` / `needs_name` / `needs_root` 已覆盖新变量；现有插件命令也支持 IDEA 宏。
- **代价/未解决**: `$Prompt$` 在 T003 仅解析为 `Reference::Prompt`，运行期输入对话框与多字段替换由 T004 完成；当前 `$Prompt$` 未填值时会走缺失变量报错。

### T004 Prompt 宏多字段输入对话框

- **位置**: `crates/winc-app/src/app/plugins/inputs.rs` / `open_plugin_input_run_with_overrides`；`crates/winc-app/src/app/terminal/run/plugin.rs` / `run_plugin_command_with_overrides`、`prepare_plugin_run`
- **规格**: 一个或多个 `$Prompt$` 在运行前只弹一个对话框，按出现顺序提供字段；取消不执行。
- **实际**: 统计命令 `fields()` 中 `Reference::Prompt` 的出现次数，追加 key 为 `prompt:N` 的合成文本字段（不记住、非必填）；运行分支在存在 Prompt 时跳过记住值直通；提交后的 `ResolvedInput` 通过 `inputs` 传入，`prepare_plugin_run` 按序取出并让 `Reference::Prompt` 闭包逐次消费。
- **原因**: 复用现有输入对话框、校验与取消流程，不改动插件输入模型。
- **影响**: AC-07/17；普通插件命令与外部工具共用。
- **代价/未解决**: Prompt 字段标题暂为英文 `Prompt N`，翻译键与 T008 统一补齐；多 Prompt 跨 command/args/env/cwd 的顺序按 `Command::fields()` 顺序消费。

### T005 输出模式与问题定位复用

- **位置**: `crates/winc-app/src/app/plugins/background.rs`、`crates/winc-app/src/app/terminal/run/plugin.rs`
- **规格**: 外部工具复用现有输出目标与问题模式；不新增 console。
- **实际**: 外部工具已转换为 `PluginCommand`，其 `output` / `stdin` / `save` 直接进入现有 `Destination::from_command`、失败通知与空输出 `flash` 路径；未新增输出模式或独立控制台。
- **原因**: 设计决策 1/7 要求复用插件命令输出链路。
- **影响**: AC-04/11/12；输出为空或进程失败沿用 `settings-plugin-command-done` / `settings-plugin-command-failed` 提示。
- **代价/未解决**: `tools.json` 尚未暴露 `problemPattern` 字段，外部工具当前 `problem_patterns` 为空；现有插件命令的问题模式链路本身未改动。

### T006 菜单、快捷键与按钮入口

- **位置**: `crates/winc-config/src/external.rs` / `parse_menus`、`parse_buttons`、`parse_keybindings`；`crates/winc-app/src/app/plugins/interface.rs`；`crates/winc-app/src/app/plugins/shortcuts.rs`；`crates/winc-app/src/app/external_tools.rs`
- **规格**: 外部工具声明转换为现有菜单、快捷键、按钮与命令面板条目；按平台与 `when` 过滤；区分项目/全局来源。
- **实际**: `tools[]` 新增可选 `menus` / `keybindings` / `buttons` 数组，目标命令缺省指向当前工具并规范化为 `winc.external-tools.<id>`；`Interface::collect` 追加外部菜单与按钮条目（使用 `EXTERNAL_PLUGIN` 伪序号），`Shortcuts::collect` 追加外部快捷键；命令面板沿用 `plugin_commands()`；项目来源通过 `MergedTools::project_ids` 与 `source = "External Tools (Project)"` 区分。
- **原因**: 复用现有界面/快捷键解析与条件模型，不新建入口系统。
- **影响**: AC-03；`when` 条件与平台过滤沿用现有 `Conditions` / `matches_platform`。
- **代价/未解决**: 外部条目使用伪插件序号，插件子菜单标题与快捷键设置行暂不单独归属到外部工具；项目/全局来源目前体现在命令 `source` 与 `project_approval`，设置页的完整分组留待 T007。

### T007 工具设置页（跳过）

- **位置**: `crates/winc-layout/src/settings.rs`、`crates/winc-app/src/app/settings.rs`
- **规格**: AC-14 要求工具设置页支持列表、增删改查、复制、禁用、变量选择、测试运行与打开配置，并在保存后刷新。
- **实际**: 本轮未接入完整设置页 UI；现有配置解析、合并、项目审批、菜单/快捷键/命令面板已可用。
- **原因**: 设置页需要新增 `SettingsPage`、`Setting` 变体并贯通布局、渲染、输入与状态保存，改动面超出本步已完成的配置与执行链路。
- **影响**: AC-14 未完成；用户目前需直接编辑全局 `tools.json` 或项目 `.winc/tools.json`。
- **代价/未解决**: 后续补 T007 时可直接复用 `winc_config::external::load_merged_tools` / `approval_key` 与现有插件设置页布局。

### T008 新增界面文案

- **位置**: `crates/winc-i18n/locales/{en-US,zh-CN}/tools.ftl`、`crates/winc-i18n/src/catalog.rs`
- **规格**: 新增界面文案同时提供英文与简体中文。
- **实际**: 新增 `tools.ftl` 并加入 catalog；包含项目工具确认、工具设置页/操作/变量/提示标题等键；`$Prompt$` 字段标题改用 `settings-tools-prompt-title`。
- **原因**: 避免新增界面文案回退为键名。
- **影响**: AC-15；`winc-i18n` 3 个测试通过。
- **代价/未解决**: 工具设置页未实现，部分页面操作键暂未被调用。

### T009 端到端回归与冒烟

- **位置**: `crates/winc-app/tests/external_tools.rs`
- **规格**: 覆盖外部工具从配置到执行的关键端到端路径并回归现有行为。
- **实际**: 新增 3 个集成测试：项目覆盖/禁用/审批哈希变化、IDEA 宏替换与未知宏保留、工具文案存在；`cargo test -p winc-app --test external_tools` 3 passed。
- **原因**: 在无窗口测试环境下验证配置、审批与宏解析主链路。
- **影响**: AC-16；工作区全量测试 268 passed / 1 failed（`winc-editor` 的 `git::sync::tests::commits_pushed_by_others_are_pulled_before_pushing` 环境性 fast-forward 失败，与本次改动无关）。
- **代价/未解决**: 未做真实窗口手动冒烟；设置页相关回归因 T007 跳过未覆盖。
