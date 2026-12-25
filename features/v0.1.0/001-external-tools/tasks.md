# Tasks: External Tools 与 IDEA 宏对齐

用户可在全局与项目范围定义外部工具，使用 IDEA 宏，并通过命令面板、菜单、快捷键、按钮与设置页运行与配置。

## 状态

| 任务 | 状态 | 备注 |
| --- | --- | --- |
| T001 全局外部工具最小链路：配置解析、适配插件命令、命令面板与基础执行 | 完成 | 测试文件为新增；应用层集成测试可在 T009 补充 |
| T002 项目工具合并、覆盖、禁用与审批哈希 | 完成 | — |
| T003 IDEA 宏解析与运行期取值：别名、缺失变量、cwd 锚点与选区上限 | 完成 | 插件命令与外部工具共用同一解析入口，需回归现有插件命令测试 |
| T004 Prompt 宏多字段输入对话框 | 完成 | — |
| T005 输出模式与问题定位复用 | 完成 | — |
| T006 菜单、快捷键与按钮入口 | 完成 | — |
| T007 工具设置页：列表、增删改查、变量选择与测试运行 | 完成 | — |
| T008 新增界面文案的英文与简体中文 | 完成 | — |
| T009 端到端回归与冒烟 | 完成 | 集成测试文件为新增 |

## 约定

- 先写失败测试，再实现到绿
- 每个任务对应一条会话任务，完成即关闭
- 设计论证指向 design.md，不在这里复制
- 偏差写入 implementation-notes.md，任务 detail 最多保留一行指针

## Wave 1

- [x] **T001**: 全局外部工具最小链路：配置解析、适配插件命令、命令面板与基础执行
  **覆盖 AC**: AC-01, AC-02, AC-03, AC-04, AC-10
  **文件**: `crates/winc-config/src/external.rs`, `crates/winc-config/src/lib.rs`, `crates/winc-app/src/app/external_tools.rs`, `crates/winc-app/src/app/plugins/contributions.rs`, `crates/winc-app/src/app/terminal/run/plugin.rs`
  **参考实现**: `crates/winc-config/src/run.rs:47`, `crates/winc-config/src/plugin/command.rs:26`, `crates/winc-app/src/app/plugins/contributions.rs:98`, `crates/winc-app/src/app/terminal/run/plugin.rs:42`
  **测试**: `crates/winc-config/src/external/tests.rs`
  **逻辑**: 新增全局 tools.json 的解析、校验与 ExternalTool 结构；将工具转换为伪插件 PluginCommand，使其自动进入命令面板并复用 run_plugin_command_with。无效项只跳过并报告问题，其余工具可用。
  **手动验证**:
  - 在临时配置中放一个有效工具与一个无效项，打开命令面板确认有效工具可见且无效项有提示
  - 触发工具确认按配置执行并产生输出
  **备注**:
  - 测试文件为新增；应用层集成测试可在 T009 补充

## Wave 2

- [x] **T002**: 项目工具合并、覆盖、禁用与审批哈希
  **覆盖 AC**: AC-01, AC-09, AC-10
  **文件**: `crates/winc-config/src/external.rs`, `crates/winc-config/src/external/tests.rs`, `crates/winc-app/src/app/external_tools.rs`
  **参考实现**: `crates/winc-config/src/run.rs:69`, `crates/winc-config/src/run.rs:167`, `crates/winc-config/src/run.rs:178`
  **测试**: `crates/winc-config/src/external/tests.rs`
  **依赖**: T001
  **逻辑**: 读取全局与项目 tools.json，按 id 合并，项目覆盖全局并支持项目禁用；扩展审批哈希覆盖命令、参数、工作目录、环境变量、标准输入、输出、保存范围、平台与显示条件。复用现有运行配置审批记录与确认流程。
  **手动验证**:
  - 配置同名全局与项目工具，确认项目定义生效
  - 项目写禁用后确认全局项消失
  - 修改项目工具字段后再次运行确认出现确认提示

- [x] **T003**: IDEA 宏解析与运行期取值：别名、缺失变量、cwd 锚点与选区上限
  **覆盖 AC**: AC-05, AC-06, AC-08, AC-11, AC-13, AC-17
  **文件**: `crates/winc-config/src/plugin/variables.rs`, `crates/winc-config/src/plugin/command.rs`, `crates/winc-config/src/plugin/inputs.rs`, `crates/winc-config/src/plugin/discover.rs`, `crates/winc-config/src/plugin/permissions.rs`, `crates/winc-config/src/plugin/main.rs`, `crates/winc-app/src/app/terminal/run/plugin.rs`, `crates/winc-app/src/app/terminal/run/plugin/variables.rs`
  **参考实现**: `crates/winc-config/src/plugin/variables.rs:9`, `crates/winc-config/src/plugin/variables.rs:97`, `crates/winc-app/src/app/terminal/run/plugin.rs:634`, `crates/winc-app/src/app/terminal/run/plugin.rs:643`, `crates/winc-app/src/app/terminal/run/plugin.rs:660`, `crates/winc-app/src/app/terminal/run/plugin/variables.rs:145`
  **测试**: `crates/winc-config/src/plugin/tests.rs`
  **依赖**: T001
  **逻辑**: 在现有 references() 中同时识别 ${...} 与 IDEA $Macro$ 别名，未知 $...$ 原样保留；新增相对路径、扩展名、项目名变量；不实现 Module 宏。运行期取值覆盖全部宏，cwd 锚点改为按 Reference 解析，移除选区 64 KiB 上限，缺失上下文报错且不执行。
  **手动验证**:
  - 逐宏构造命令确认替换值
  - 用项目外文件确认相对路径回退绝对路径
  - 用超过 64 KiB 选区确认完整传入
  - 在无文件/无选区/无项目上下文确认报错且未执行
  **备注**:
  - 插件命令与外部工具共用同一解析入口，需回归现有插件命令测试

- [x] **T006**: 菜单、快捷键与按钮入口
  **覆盖 AC**: AC-03
  **文件**: `crates/winc-config/src/plugin/interface.rs`, `crates/winc-app/src/app/input/palette.rs`, `crates/winc-app/src/app/plugins/key_rows.rs`, `crates/winc-app/src/app/external_tools.rs`
  **参考实现**: `crates/winc-config/src/plugin/interface.rs:16`, `crates/winc-app/src/app/input/palette.rs:225`, `crates/winc-app/src/app/plugins/key_rows.rs:486`
  **测试**: `crates/winc-app/src/app/plugins/contributions/tests.rs`
  **依赖**: T001
  **逻辑**: 把外部工具声明转换为现有菜单、快捷键、按钮与命令面板条目；按平台与 when 条件过滤显示与执行；确保项目工具与全局工具来源可区分。
  **手动验证**:
  - 在编辑器、文件、项目、选区菜单确认工具出现
  - 绑定快捷键并确认仅条件满足时生效
  - 在命令面板搜索并执行

## Wave 3

- [x] **T004**: Prompt 宏多字段输入对话框
  **覆盖 AC**: AC-07, AC-17
  **文件**: `crates/winc-config/src/plugin/variables.rs`, `crates/winc-app/src/app/plugins/inputs.rs`, `crates/winc-app/src/app/plugins/inputs/preview.rs`, `crates/winc-app/src/app/terminal/run/plugin.rs`
  **参考实现**: `crates/winc-app/src/app/plugins/inputs.rs:218`, `crates/winc-app/src/app/terminal/run/plugin.rs:51`
  **测试**: `crates/winc-app/src/app/terminal/run/plugin/tests.rs`
  **依赖**: T003
  **逻辑**: 解析 Reference::Prompt，运行前收集命令中的全部 Prompt 占位符，复用一个输入对话框按出现顺序生成字段；取消时中止且不启动进程；确认后按顺序替换。
  **手动验证**:
  - 配置两个 $Prompt$，确认只弹一个对话框且字段顺序正确
  - 取消对话框确认未执行外部程序

- [x] **T005**: 输出模式与问题定位复用
  **覆盖 AC**: AC-04, AC-11, AC-12
  **文件**: `crates/winc-app/src/app/plugins/background.rs`, `crates/winc-app/src/app/terminal/run/plugin.rs`
  **参考实现**: `crates/winc-app/src/app/plugins/background.rs:22`, `crates/winc-app/src/app/terminal/run/plugin.rs:42`
  **测试**: `crates/winc-app/src/app/terminal/run/plugin/tests.rs`
  **依赖**: T001, T003
  **逻辑**: 确认外部工具复用现有输出目标（通知、弹窗、替换选区、插入、替换文档、新文档、剪贴板、打开文件）与问题模式；补充外部工具场景下输出为空或进程失败的可观察提示；不新增 console 输出模式。
  **手动验证**:
  - 逐个验证输出模式结果
  - 让工具输出匹配问题模式并点击定位
  - 用含空格/引号/换行的值验证参数边界

## Wave 4

- [x] **T007**: 工具设置页：列表、增删改查、变量选择与测试运行
  **覆盖 AC**: AC-14
  **文件**: `crates/winc-layout/src/settings.rs`, `crates/winc-layout/src/settings/tools.rs`, `crates/winc-app/src/app/settings.rs`, `crates/winc-app/src/app/settings/tools.rs`
  **参考实现**: `crates/winc-layout/src/settings.rs:811`
  **测试**: `crates/winc-layout/src/settings/tests.rs`
  **依赖**: T002, T006
  **逻辑**: 新增工具设置页：区分全局与项目工具，支持新建、编辑、复制、删除、禁用、变量选择、测试运行与打开配置；保存后立即刷新列表；显示配置问题。
  **手动验证**:
  - 在设置页完成新建/编辑/复制/删除/禁用
  - 插入变量并测试运行
  - 打开配置文件并确认路径正确

## Wave 5

- [x] **T008**: 新增界面文案的英文与简体中文
  **覆盖 AC**: AC-15
  **文件**: `crates/winc-i18n/locales/en-US/tools.ftl`, `crates/winc-i18n/locales/zh-CN/tools.ftl`, `crates/winc-i18n/src/catalog.rs`, `crates/winc-i18n/src/tests.rs`
  **参考实现**: `crates/winc-i18n/src/catalog.rs:15`
  **测试**: `crates/winc-i18n/src/tests.rs`
  **依赖**: T007
  **逻辑**: 为工具设置页、错误提示、变量说明、确认文案补齐 en-US 与 zh-CN 语言文件，并加入 catalog 打包清单。
  **手动验证**:
  - 切换英文与简体中文检查新增文案
  - 确认无缺失键或回退键名

## Wave 6

- [x] **T009**: 端到端回归与冒烟
  **覆盖 AC**: AC-16
  **文件**: `crates/winc-app/tests/external_tools.rs`
  **参考实现**: `crates/winc-app/src/app/terminal/run/plugin.rs:42`, `crates/winc-app/src/app/input/palette.rs:225`
  **测试**: `crates/winc-app/tests/external_tools.rs`
  **依赖**: T004, T005, T006, T007, T008
  **逻辑**: 覆盖外部工具从配置到执行的关键端到端路径，并对现有运行配置、插件命令、命令面板、菜单、快捷键与设置页做回归冒烟；确保无新增错误提示。
  **手动验证**:
  - 运行 cargo test --workspace --locked --no-fail-fast
  - 手动冒烟现有命令面板、菜单、快捷键、设置页与运行配置
  **备注**:
  - 集成测试文件为新增

## 实际偏差记录

> 只留一行指针，完整记录在 `implementation-notes.md`；推翻已确认决策的偏差先回用户确认。
