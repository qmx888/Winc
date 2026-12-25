# Design: 外部工具设置页

**关联**: [spec.md](./spec.md) · [tasks.json](./tasks.json)
**版本**: v0.1.0
**最后更新**: 2026-12-26

---

## 1. 目标与非目标

- **目标**：在设置中增加“工具”页，让用户通过列表与编辑页管理全局/项目外部工具，支持新建、编辑、复制、删除、禁用、变量插入、测试运行与打开配置，并在保存后立即刷新。
- **非目标**：不新增独立编辑器窗口；不改 IDEA 宏语义；不改外部工具执行器与审批模型；不实现导入/导出/市场。

---

## 2. 关键约束

- 遵循项目宪章 V1/V2/V3（行为声明需验证、禁止硬编码密钥、绿门禁需真实执行）。
- 设置页接入必须覆盖 `SettingsPage::ALL`、`listed`、`title`、`sections`、`first`、`Setting::page`、分类图标、搜索与布局分支，否则页面不可见或编译失败。
- `winc-app` 不得直接调用 `std::fs` 写文件；工具配置写回统一由 `winc-config` 提供，设置页只调用服务。
- 项目工具配置属于不可信输入，设置页保存项目工具后，下次运行仍需走既有审批哈希确认。
- 性能：设置页 UI 功能，不改启动/滚动/查找路径，`perf.skip`。

---

## 3. 方案对比与选定

### 决策 1：设置页形态

- **备选**：
  - A. 复用通用 `Setting` 行系统，新增 `SettingsPage::Tools` + 动态工具行 + 编辑子页。
  - B. 仿 Plugins 页新建完整分栏布局（独立 layout/view/input 管线）。
- **选定**：A。
- **原因**：工具数量通常少，列表 + 编辑子页足够；通用行系统已提供选中、滚动、文本输入、开关、动作按钮、命中区域与搜索。完整分栏需要重写大量布局/输入代码，超出 T007 收益。
- **何时该重新考虑**：工具数量达到数百或需要市场/详情分栏时，再升级为 Plugins 式自定义页。

### 决策 2：配置写回

- **备选**：
  - A. 在 `winc-config::external` 增加 `write_tools` / `save_global_tools` / `save_project_tools`，使用现有 `files::write_atomic` 和 `Json` 序列化。
  - B. 在 `winc-app` 直接读文件并写 JSON。
- **选定**：A。
- **原因**：保持配置 crate 为唯一读写方，复用原子写与 JSON 序列化；避免 app 层绕过文件访问约束。
- **何时该重新考虑**：出现多写入者并发或需要文件锁时再扩展。

### 决策 3：编辑草稿与作用域

- **备选**：
  - A. `SettingsState` 内保存 `ToolsState`：合并结果、全局/项目 `LoadedTools`、当前编辑草稿、活动字段。
  - B. 每次操作都重新读盘并只支持整文件文本编辑。
- **选定**：A。
- **原因**：需要新建/编辑/复制/删除/禁用多个操作且保存后立即刷新；草稿可保留未保存输入，保存时按作用域写回对应文件并重新加载。
- **何时该重新考虑**：若编辑器需要多窗口共享同一草稿，再抽成独立状态服务。

### 决策 4：变量选择

- **备选**：
  - A. 编辑子页底部列出可用 IDEA 宏行，点击插入到当前活动文本字段。
  - B. 弹出独立变量选择对话框。
- **选定**：A。
- **原因**：复用通用动作行和现有 `TextField` 光标，代码量小且可键盘/鼠标操作；变量列表直接可见。
- **何时该重新考虑**：变量超过一屏或需要分组搜索时改为选择对话框。

### 决策 5：测试运行

- **备选**：
  - A. 保存当前草稿后刷新插件贡献，再调用现有 `run_plugin_command_by_id` 执行。
  - B. 新建独立执行器直接跑命令。
- **选定**：A。
- **原因**：满足 INV-4，复用项目审批、终端/后台输出、上下文宏与问题定位。
- **何时该重新考虑**：需要在不保存草稿的情况下试运行，可单独构造临时命令。

### 决策 6：打开配置

- **备选**：
  - A. 若文件不存在，先通过配置服务写入空 `{"tools":[]}`，再 `open_path` 打开。
  - B. 只在文件存在时打开，不存在时报错。
- **选定**：A。
- **原因**：用户从设置页进入时通常希望直接编辑配置；空配置便于立即使用。
- **何时该重新考虑**：若项目配置文件不存在且用户未确认创建，可改为询问。

---

## 4. 系统现状（接手必读）

### 4.1 数据流

`设置页打开工具页 → App 加载 winc_config::external::load_merged_tools(root) 与各作用域 LoadedTools → Listed 生成工具行/问题行 → SettingsLayout 计算行与控件 → 点击动作调用 App::settings/tools 方法 → 修改草稿/写回对应 tools.json → refresh_plugins + 重新加载列表 → 视图重绘`

- 入口：`crates/winc-layout/src/settings/pages.rs:20`、`crates/winc-app/src/app/settings.rs:906`。
- 布局：`crates/winc-layout/src/settings.rs:762`。
- 绘制/命中：`crates/winc-app/src/view/settings.rs`、`crates/winc-app/src/app/settings.rs:584`。
- 配置：`crates/winc-config/src/external.rs`。

### 4.2 关键数据结构 / 字段约定

| 字段 / 结构 | 类型 / 格式 | 说明 | 谁会消费 |
|---|---|---|---|
| `tools.json` | `{"tools":[{"id","name","command","args","cwd","env","disabled",...}]}` | 全局/项目工具配置 | `winc-config::external`、设置页 |
| `SettingsPage::Tools` | 枚举成员 | 工具设置分类 | 布局、视图、导航 |
| `Listed.tools` | `ToolRowListed` 列表 | 列表行的名称/范围/命令摘要/启用状态 | 布局/绘制 |
| `Listed.tool_page` | 可选索引 | 当前打开的编辑子页索引 | 布局/绘制/键盘 |
| `ToolsState` | App 设置状态 | 草稿、作用域加载结果、活动字段 | 设置页操作 |

### 4.3 关键模块职责

| 模块 / 文件 | 职责 | 不做什么 |
|---|---|---|
| `crates/winc-config/src/external.rs` | 读写/合并/序列化 tools.json | 不涉及 UI |
| `crates/winc-layout/src/settings/pages.rs` | 工具页分类、标题、sections、first | 不执行命令/写文件 |
| `crates/winc-layout/src/settings/tools.rs` | 工具行/编辑字段/动作枚举与 Listed 生成 | 不读磁盘 |
| `crates/winc-layout/src/settings.rs` | 新 Setting 变体的布局与控件 | 不保存状态 |
| `crates/winc-app/src/app/settings/tools.rs` | 加载、草稿、增删改查、变量、测试、打开配置 | 不直接写文件 |
| `crates/winc-app/src/app/settings.rs` | 设置页调度、字段编辑/开关/动作分发 | 不实现工具业务 |
| `crates/winc-app/src/view/settings.rs` | 工具页标题/图标/行绘制 | 不写配置 |
| `crates/winc-i18n/locales/*/tools.ftl` | 工具页文案 | 不含逻辑 |

---

## 5. 已知坑 / 反直觉事实

| # | 反直觉事实 | 如果不知道会怎样 | 在哪处理 |
|---|---|---|---|
| 1 | `SettingsPage::ALL` 长度固定为 15，新增页必须同步长度与顺序 | 分类栏缺页或数组越界 | `crates/winc-layout/src/settings/pages.rs:73` |
| 2 | `SettingsLayout::compute` 与视图图标/标题都是穷举匹配 | 漏掉 `Tools` 分支编译失败或页面空白 | `settings.rs:811`、`view/settings.rs:246` |
| 3 | `Setting::page()` 必须把新 Setting 变体映射到 `Tools` | 搜索结果/键盘导航跳到错误页 | `settings/pages.rs:655` |
| 4 | `settings_show_page` 会选中 `page.first()` 并重置滚动 | `first()` 必须返回工具页有效首项 | `app/settings.rs:906` |
| 5 | `winc-app` 禁止直接 `std::fs` 写文件 | arch guard/规范违规 | 通过 `winc_config::external` 写回 |
| 6 | 项目工具保存后审批哈希变化 | 下次运行必须重新确认，不能绕过 | `ExternalTool::approval` / `approval_key` |
| 7 | `tools.json` 的禁用项是独立 `disabled: true` 条目 | 只保存 enabled 工具会丢失禁用状态 | `write_tools` 同时写 disabled 列表 |

---

## 6. 对外契约与依赖

### 6.1 我提供给别人的（Outgoing）

| 契约 | 形式 | 谁在用 |
|---|---|---|
| `write_tools` / `save_global_tools` / `save_project_tools` | `winc-config` Rust API | 设置页、未来 CLI |
| `SettingsPage::Tools` | `winc-layout` 枚举 | 设置页导航/布局/视图 |

### 6.2 我依赖别人的（Incoming）

| 依赖 | 形式 | 风险点 |
|---|---|---|
| `ExternalTool` / `RunConfig` 字段 | `winc-config` 结构 | 修改字段需同步序列化与设置页 |
| `run_plugin_command_by_id` / `refresh_plugins` | `winc-app` 内部 API | 贡献刷新时序影响测试运行 |
| 插件审批与宏解析 | 上游外部工具能力 | 不得绕过或改写语义 |

---

## 7. 测试与可观测

- `winc-config`：全局/项目读写、禁用项保留、无效 JSON 不覆盖、项目覆盖合并。
- `winc-layout`：工具页 `ALL/listed/title/first`、sections 行生成、Setting page 映射、布局行存在。
- `winc-app`：草稿新建/编辑/复制/删除/禁用、变量插入、打开配置创建空文件、保存后刷新；测试运行走现有执行路径。
- 手动冒烟：打开设置→工具页→新建全局工具→编辑字段/插入变量→保存→列表刷新→测试运行→打开配置；项目工具需在打开目录后操作并确认审批。

---

## 8. 后续改进 / 不打算做的事

- 暂不支持工具拖拽排序、分组/标签、导入导出。
- 若设置页工具数量增长，再考虑分栏详情页与搜索筛选。

---

## 修订历史

| 日期 | 改动 | 触发原因 |
|---|---|---|
| 2026-12-26 | 初版 | 补齐 T007 |
