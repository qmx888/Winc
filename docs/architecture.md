# Architecture

> 通用结构、crate 列表与开发命令见 [AGENTS.md](../AGENTS.md)；本文件只记录模块边界、对外契约、依赖方向与已知脆弱点，不重复 AGENTS.md 的项目通用事实。

## 模块

| 模块 | paths | 职责 | 对外契约 | 依赖方向 | 不得 |
| --- | --- | --- | --- | --- | --- |
| winc | `crates/winc/**` | 可执行文件入口，调用 `winc-app` | 进程入口 `main()` | winc → winc-app | 承载应用逻辑或反向被依赖 |
| winc-app | `crates/winc-app/**` | 应用层窗口、事件、视图、输入、终端、插件与设置 | `run()`、`App`、插件命令与上下文 API | winc-app → 下层 workspace crate | 被下层 crate 依赖 |
| winc-backend | `crates/winc-backend/**` | 本机与远端主机文件系统访问抽象 | `fs`、`remote`、`Target`、`locate`、`ensure_local` | winc-backend → 无 workspace 依赖 | 让上游绕过 `fs` 直接访问本机 `std::fs` |
| winc-config | `crates/winc-config/**` | 用户/项目配置读取、校验、审批哈希、插件变量 | `RunConfig::approval()`、`load_run_configs`、`plugin::references`、`plugin::substitute` | winc-config → winc-backend、winc-syntax、winc-i18n | 依赖 winc-app、winc-editor、winc-layout |
| winc-core | `crates/winc-core/**` | 文本内核：位置换算、选区、编辑事务、撤销、diff、图结构 | `Lines`、`Selection`、`Transaction`、`History`、`EditBuffer`、diff/graph 模块 | winc-core → winc-emoji | 引入 IO、线程或界面依赖 |
| winc-editor | `crates/winc-editor/**` | 无界面编辑器：文档、标签、工作区、编辑命令、Git、格式化 | `Editor`、`Document`、`Workspace`、`PreviewKind`、磁盘读写类型 | winc-editor → winc-backend、winc-config、winc-core、winc-lsp、winc-search、winc-syntax、winc-watch、winc-preview、winc-i18n 等 | 依赖窗口/渲染层或 `winc-app` |
| winc-emoji | `crates/winc-emoji/**` | emoji 序列规则与默认 emoji 显示字符表 | `presentation`、`modifier`、`regional`、`pictographic` | winc-emoji → 无 workspace 依赖 | 引入外部 emoji 数据库或平台依赖 |
| winc-i18n | `crates/winc-i18n/**` | 界面文案、Fluent 语言包与语言选择 | `t!` 宏、`format`、`Locale`、`catalog` 资源 | winc-i18n → 无 workspace 依赖 | 依赖其他 workspace crate |
| winc-keymap | `crates/winc-keymap/**` | 动作枚举、键位表、预设与键位导入 | `Action`、`Keymap`、`KeyCode`、`Stroke`、`When` | winc-keymap → winc-config、winc-i18n、winc-preview | 依赖 winc-app 或界面层 |
| winc-layout | `crates/winc-layout/**` | 设置页、工作区、对话框与浮层几何布局 | `SettingsPage`、`SettingsView`、`SettingsLayout::compute` | winc-layout → winc-config、winc-core、winc-i18n、winc-keymap、winc-lsp、winc-syntax、winc-theme、winc-version | 依赖 winc-app 或绘制窗口 |
| winc-lsp | `crates/winc-lsp/**` | LSP/DAP 客户端、服务器生命周期、RPC 与协议类型 | `Client`、`Server`、`Position`、`auto_servers`、`protocol::*` | winc-lsp → winc-watch | 引入编辑器的文档模型或界面依赖 |
| winc-preview | `crates/winc-preview/**` | 图片/SVG/Markdown/PDF/Word/表格的解析与光栅化 | `image::load`、`markdown::parse`、`svg::parse`、`table`、`docx`、`pdf` | winc-preview → winc-backend、winc-core、winc-i18n | 依赖编辑器或 GUI |
| winc-pty | `crates/winc-pty/**` | 终端 VT 解析、屏幕网格、回滚、协议与伪终端辅助进程 | `Terminal`、`Frame`、`Event`、`width`、`protocol` | winc-pty → winc-emoji、winc-version | 直接依赖编辑器或应用层 |
| winc-search | `crates/winc-search/**` | 查找核心、文件解码识别、目录遍历与并行搜索 | `Query`、`Searcher`、`search_parallel`、`search_file`、`host` 服务命令 | winc-search → winc-backend、winc-core | 依赖编辑器或 GUI |
| winc-server | `crates/winc-server/**` | 远端主机服务进程，经标准输入输出执行文件/搜索/监视操作 | `main()`、`answer()`、`from_stdin`、`host` 命令入口 | winc-server → winc-backend、winc-search、winc-watch 等 | 监听网络端口或写本地状态文件 |
| winc-syntax | `crates/winc-syntax/**` | limn 语法与运行时混合 DFA 的词法高亮 | `Highlighter`、`highlight_block`、`LanguageRegistry`、`Language` | winc-syntax → winc-core | 依赖编辑器、GUI 或网络 |
| winc-theme | `crates/winc-theme/**` | 主题配色、文件类型图标记号、尺寸常量与 VS Code 主题导入 | `Palette`、`ViewFonts`、`file_kind`、主题加载 API | winc-theme → winc-config、winc-core、winc-syntax | 依赖 winc-app 或编辑流程 |
| winc-typeset | `crates/winc-typeset/**` | Markdown 预览排版，把块排成文字、图形与图片项 | `LaidBlock`、`Scroller`、`Cx`、`ImageSlot` | winc-typeset → winc-core、winc-emoji、winc-preview、winc-syntax、winc-i18n | 依赖窗口绘制或编辑器状态 |
| winc-version | `crates/winc-version/**` | 编译时嵌入根目录 `VERSION` 产品版本号 | `VERSION` 常量 | winc-version → 无 workspace 依赖 | 写入发布版本以外的状态 |
| winc-vim | `crates/winc-vim/**` | 无界面 Vim 模式：按键记法、命令表、解析与求值 | `Vim`、`Parser`、`Shared`、`Host`、`Key`、`Command` | winc-vim → 无 workspace 依赖 | 依赖窗口、渲染或编辑器 |
| winc-watch | `crates/winc-watch/**` | 在文件所在机器监视目录，经标准输出报告变化 | `run`、`watch_tree`、`notify` 事件模型 | winc-watch → 无 workspace 依赖 | 写入被监视目录或监听网络 |
| xtask | `xtask/**` | 开发自动化：受影响 crate 测试、清理、基准、样本、语法与 Vim 用例、打包 | `main()`、`dev::test`、`dev::tidy`、`samples::samples`、`bench::bench`、`vim::fixtures`、`syntax::run` | xtask → winc-config、winc-version、winc-preview、winc-vim、winc-syntax | 被产品 crate 反向依赖 |

## winc

- **职责**：`winc` 可执行文件入口，仅调用 `winc_app::run()`。
- **对外契约**：进程入口 `main()`（`crates/winc/src/main.rs:6`）。
- **依赖方向**：只依赖 `winc-app`（`crates/winc/Cargo.toml:12-15`）。
- **已知脆弱点**：`crates/winc/src/main.rs:4` 的 Windows `windows_subsystem` 属性决定不弹控制台；`crates/winc/src/main.rs:7` 是唯一启动调用。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-app

- **职责**：应用层窗口、事件循环、视图、输入处理、终端与后台命令、插件命令适配和设置状态。
- **对外契约**：`run()`（`crates/winc-app/src/lib.rs:73`）、`App`（`crates/winc-app/src/app.rs:913`）、`run_plugin_command_with`（`crates/winc-app/src/app/terminal/run/plugin.rs:42`）、`PluginCommand`（`crates/winc-app/src/app/plugins/contributions.rs:98`）、`PluginCommandContext::value`（`crates/winc-app/src/app/terminal/run/plugin.rs:660`）。
- **依赖方向**：可依赖下层 crate；`xtask/src/dev.rs:30` 的 `LAYERS` 固定其允许的内部依赖并禁止下层反向依赖。
- **已知脆弱点**：`crates/winc-app/src/app/terminal/run/plugin.rs:634` 选区变量上限 64 KiB；`crates/winc-app/src/app/terminal/run/plugin.rs:660` 的 `value()` 对 `ContextVariable` 穷举；`crates/winc-app/src/app/terminal/run/plugin/variables.rs:88-99` 的工作目录变量按字面锚点解析。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-backend

- **职责**：统一本机与远端主机文件系统访问，远端文件用虚拟路径表示。
- **对外契约**：`fs`（`crates/winc-backend/src/lib.rs:11`）、`remote`（`crates/winc-backend/src/lib.rs:17`）、`Target`（`crates/winc-backend/src/target.rs:28`）、`locate`（`crates/winc-backend/src/path.rs:121`）、`ensure_local`（`crates/winc-backend/src/path.rs:163`）、`fs::metadata`（`crates/winc-backend/src/fs.rs:209`）。
- **依赖方向**：无 workspace crate 依赖，是文件访问最底层抽象。
- **已知脆弱点**：`crates/winc-backend/src/path.rs:121` 与 `crates/winc-backend/src/path.rs:163` 决定本机/远端边界；绕过 `fs` 直接调用 `std::fs` 会破坏远端路径语义。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-config

- **职责**：读取用户级与项目级配置，解析运行配置、插件命令变量，计算审批哈希。
- **对外契约**：`RunConfig`（`crates/winc-config/src/run.rs:47`）、`RunConfig::approval()`（`crates/winc-config/src/run.rs:69`）、`load_run_configs`（`crates/winc-config/src/run.rs:178`）、`plugin::references`（`crates/winc-config/src/plugin/variables.rs:97`）、`plugin::substitute`（`crates/winc-config/src/plugin/variables.rs:206`）。
- **依赖方向**：依赖 `winc-backend`、`winc-syntax`、`winc-i18n`；不得依赖 `winc-app`、`winc-editor`、`winc-layout`。
- **已知脆弱点**：`crates/winc-config/src/plugin/variables.rs:97` 只解析 `${...}`，新增宏须保留未知片段；`crates/winc-config/src/run.rs:69` 审批哈希字段集合变化会触发重新确认。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-core

- **职责**：文本内核，提供位置换算、选区、编辑事务、撤销、diff、图结构和整理文字命令。
- **对外契约**：公开导出 `Lines`、`LineEnding`、`Selection`、`Transaction`、`History`、`EditBuffer`（`crates/winc-core/src/lib.rs:14-19`）；事务应用与撤销（`crates/winc-core/src/editing/edit.rs:34`、`crates/winc-core/src/editing/edit/history.rs:322`）。
- **依赖方向**：只依赖 `winc-emoji` 与外部文本库；无 IO、无线程。
- **已知脆弱点**：`crates/winc-core/src/text/lines.rs:27` 只认 LF、CRLF、CR 三种换行；`crates/winc-core/src/editing/edit/history.rs:322` 的撤销与选区恢复必须保持事务一致性。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-editor

- **职责**：无界面编辑器，管理打开文档、标签、工作区、编辑命令、查找、格式化、Git 与预览元数据。
- **对外契约**：`Editor`（`crates/winc-editor/src/lib.rs:80`）、`open`（`crates/winc-editor/src/lib.rs:204`）、`PreviewKind`（`crates/winc-editor/src/document.rs:294`）、`Content`/`LargeText`/`DiskRead` 等导出。
- **依赖方向**：依赖 `winc-backend`、`winc-config`、`winc-core`、`winc-lsp`、`winc-search`、`winc-syntax`、`winc-watch`、`winc-preview`、`winc-i18n` 等下层 crate；不依赖 GUI。
- **已知脆弱点**：`crates/winc-editor/src/document.rs:294` 的 `PreviewKind` 枚举与预览模式分支需同步；`crates/winc-editor/src/lib.rs:204` 的打开路径要经过后端与编码判断。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-emoji

- **职责**：提供 emoji 序列与默认 emoji 显示字符规则，供文本、渲染和终端共用。
- **对外契约**：`VS15`/`VS16`/`ZWJ`/`KEYCAP`（`crates/winc-emoji/src/lib.rs:8-14`）、`presentation`（`:99`）、`modifier`（`:116`）、`regional`（`:121`）、`pictographic`（`:137`）。
- **依赖方向**：无 workspace 依赖。
- **已知脆弱点**：`crates/winc-emoji/src/lib.rs:20` 的 `PRESENTATION` 表紧贴 Unicode 16 码点范围，调整 Unicode 版本时需整体核对。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-i18n

- **职责**：Fluent 语言包、界面语言选择与消息查找格式化。
- **对外契约**：`set_locale`（`crates/winc-i18n/src/lib.rs:48`）、`locale`（`:129`）、`format`（`:246`）、`t!` 宏（`:298`）、`catalog` 编译期资源（`crates/winc-i18n/src/catalog.rs:10-35`）。
- **依赖方向**：无 workspace 依赖。
- **已知脆弱点**：`crates/winc-i18n/src/catalog.rs:13-15` 用 `include_str!` 同时嵌入 `zh-CN` 与 `en-US`，新增文案需两份语言包齐全。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-keymap

- **职责**：动作枚举、按键与修饰键表示、平台预设、键位查找与导入。
- **对外契约**：`Action`（`crates/winc-keymap/src/action.rs:18`）、`KeyCode`/`Context`/`When`/`Lookup`（`crates/winc-keymap/src/lib.rs:111,427,473,715`）、`Key` 与 `Stroke` 解析。
- **依赖方向**：依赖 `winc-config`、`winc-i18n`、`winc-preview`；不得依赖 `winc-app`。
- **已知脆弱点**：`crates/winc-keymap/src/action.rs:515` 的 `RunConfiguration` 邻接动作区；新增动作需同步 `Action::ALL` 与命令面板/键位测试。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-layout

- **职责**：设置页、工作区、对话框与浮层几何布局计算。
- **对外契约**：`SettingsPage`（`crates/winc-layout/src/settings/pages.rs:20`）、`SettingsView`（`crates/winc-layout/src/settings.rs:634`）、`SettingsLayout`（`crates/winc-layout/src/settings.rs:699`）、`SettingsLayout::compute`（`:762`）。
- **依赖方向**：依赖配置、核心、i18n、键位、LSP、语法、主题、版本等下层 crate；不得依赖 `winc-app`。
- **已知脆弱点**：`crates/winc-layout/src/settings/pages.rs:20` 的 `SettingsPage::ALL` 与 `crates/winc-layout/src/settings.rs:800-810` 的页面分支必须同步增删。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-lsp

- **职责**：按需启动语言服务器与调试适配器客户端，管理进程、RPC、协议类型和文档同步。
- **对外契约**：`Client`（`crates/winc-lsp/src/client.rs:172`）、`dap::Client`（`crates/winc-lsp/src/dap.rs:44`）、`Server`（`crates/winc-lsp/src/server.rs:8`）、`auto_servers`（`:214`）、`Position`（`crates/winc-lsp/src/position.rs:21`）。
- **依赖方向**：依赖 `winc-watch`；进程与消息传输由本 crate 自管。
- **已知脆弱点**：`crates/winc-lsp/src/server.rs:214` 自动服务器选择、`crates/winc-lsp/src/client.rs:172` 生命周期与退出清理需保持双端协议一致。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-preview

- **职责**：图片、SVG、Markdown、PDF、Word、表格等预览内容的解析与光栅化。
- **对外契约**：`image::decode_bytes`（`crates/winc-preview/src/image.rs:470`）、`markdown::parse`（`crates/winc-preview/src/markdown.rs:417`）、`svg::load`（`crates/winc-preview/src/svg.rs:151`）、`docx::load`（`crates/winc-preview/src/docx.rs:65`）、`epub::load`（`crates/winc-preview/src/epub.rs:70`）。
- **依赖方向**：依赖 `winc-backend`、`winc-core`、`winc-i18n`；不依赖编辑器和 GUI。
- **已知脆弱点**：`crates/winc-preview/src/image.rs:470` 的字节上限解码、`crates/winc-preview/src/markdown.rs:417` 的解析选项与 `crates/winc-preview/src/pdf/` 平台实现需分别核对。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-pty

- **职责**：终端仿真、VT 解析、屏幕网格、回滚缓冲、主程序协议与伪终端辅助进程。
- **对外契约**：`Terminal`（`crates/winc-pty/src/term.rs:81`）、`Frame`（`crates/winc-pty/src/protocol.rs:294`）、`Event`/`Color`/`Style`、`width`、`strip_ansi`（`crates/winc-pty/src/lib.rs:21`）。
- **依赖方向**：依赖 `winc-emoji`、`winc-version`；平台代码隔离在 `helper/` 与目标依赖后。
- **已知脆弱点**：`crates/winc-pty/src/protocol.rs:294` 的帧协议与 `crates/winc-pty/src/main.rs:1-18` 辅助进程入口需两端同步；终端宽度由 `crates/winc-pty/src/lib.rs` 与 emoji 规则共同决定。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-search

- **职责**：文件内/项目搜索的匹配、编码识别、目录遍历与并行执行，本机和远端共用协议。
- **对外契约**：`Query`（`crates/winc-search/src/query.rs:13`）、`Searcher`（`crates/winc-search/src/engine.rs:174`）、`search_parallel`（`:218`）、`search_file`（`crates/winc-search/src/scan.rs:31`）、`host::search/files/dirs`（`crates/winc-search/src/host.rs:329,398,619`）。
- **依赖方向**：依赖 `winc-backend`、`winc-core`；不依赖编辑器或 GUI。
- **已知脆弱点**：`crates/winc-search/src/host.rs:29` 的 `COMMANDS` 与 `crates/winc-search/src/query.rs:13` 的过滤条件变化会影响本机/远端结果一致性。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-server

- **职责**：运行在远端主机上的服务进程，经标准输入输出为本机执行文件、搜索和监视操作。
- **对外契约**：`main()`（`crates/winc-server/src/main.rs:18`）、`answer()`（`:64`）、`from_stdin`（`:80`）、`host::run`（`crates/winc-server/src/host.rs:39`）。
- **依赖方向**：依赖 `winc-backend`、`winc-search`、`winc-watch` 等；不监听端口。
- **已知脆弱点**：`crates/winc-server/src/main.rs:18-60` 的命令分派必须与 `winc-search::host::COMMANDS`、`winc-watch` 和 askpass 协议同步。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-syntax

- **职责**：基于 limn 语法和运行时混合 DFA 的文档词法高亮与括号/语言检测。
- **对外契约**：`Highlighter`（`crates/winc-syntax/src/lib.rs:41`）、`highlight_block`（`crates/winc-syntax/src/limn_cache.rs:1174`）、`LanguageRegistry`（`crates/winc-syntax/src/runtime.rs:75`）、`Language`/`Token`。
- **依赖方向**：依赖 `winc-core`；不依赖编辑器或界面。
- **已知脆弱点**：`crates/winc-syntax/src/limn_cache.rs:1174` 的分块缓存和 `crates/winc-syntax/src/runtime.rs:75` 的运行时语言注册需在语言定义变化时同步。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-theme

- **职责**：深色/浅色配色、字号尺寸、文件类型图标与 VS Code 主题导入。
- **对外契约**：`Palette`（`crates/winc-theme/src/lib.rs:37`）、`ViewFonts`（`:772`）、`file_kind`（`crates/winc-theme/src/kinds.rs:152`）、主题列表加载（`crates/winc-theme/src/list.rs:254`）。
- **依赖方向**：依赖 `winc-config`、`winc-core`、`winc-syntax`；不依赖 `winc-app`。
- **已知脆弱点**：`crates/winc-theme/src/kinds.rs:152` 的文件类型映射与 `crates/winc-theme/src/list.rs:254` 的外部主题加载需保持文件名和配色字段一致。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-typeset

- **职责**：将解析后的 Markdown 块排成文字、图形、图片和可滚动项。
- **对外契约**：`LaidBlock`（`crates/winc-typeset/src/lib.rs:60`）、`Scroller`（`:102`）、`Cx`（`:658`）、`ImageSlot`（`:18`）。
- **依赖方向**：依赖 `winc-core`、`winc-emoji`、`winc-preview`、`winc-syntax`、`winc-i18n`；不依赖窗口绘制。
- **已知脆弱点**：`crates/winc-typeset/src/lib.rs:60` 的 `LaidBlock` 项索引与 `crates/winc-typeset/src/lib.rs:238` 的 `uses_any` 图片/路径释放逻辑需保持缓存一致。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-version

- **职责**：把仓库根目录 `VERSION` 在产品编译时嵌入为版本常量。
- **对外契约**：`VERSION`（`crates/winc-version/src/lib.rs:8`）。
- **依赖方向**：无 workspace 依赖。
- **已知脆弱点**：`crates/winc-version/src/lib.rs:8` 通过 `include_str!` 读取根目录 `VERSION`，缺失或格式变化会直接导致编译失败。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-vim

- **职责**：Vim 模式的无界面部分：按键记法、命令表、命令解析与文本求值。
- **对外契约**：`Vim`（`crates/winc-vim/src/vim.rs:146`）、`Shared`（`:99`）、`Parser`（`crates/winc-vim/src/parser.rs:127`）、`Host` 与 `Command` 类型。
- **依赖方向**：无 workspace 依赖，不依赖编辑器、渲染或窗口。
- **已知脆弱点**：`crates/winc-vim/src/parser.rs:127` 的命令解析与 `crates/winc-vim/src/vim.rs:146` 的状态求值需同步命令表；`crates/winc-vim/src/fixture.rs:105` 的对照文件格式变更需更新 fixture。
- **最后核对**：2026-12-26 @ `a22c012`

## winc-watch

- **职责**：监视 WSL/远端主机目录，把变化经标准输出报告给 winc。
- **对外契约**：`run`（`crates/winc-watch/src/lib.rs:68`）、`watch_tree`（`:137`）、`notify` 事件与帮助进程入口（`crates/winc-watch/src/main.rs:1-18`）。
- **依赖方向**：无 workspace 依赖；仅依赖系统提供的通知库。
- **已知脆弱点**：`crates/winc-watch/src/lib.rs:31` 的 `RESCAN_INTERVAL`、`:35` 的 `BATCH` 与消息协议决定重扫和批处理行为；超队列与错误路径见 `crates/winc-watch/src/lib.rs:203`。
- **最后核对**：2026-12-26 @ `a22c012`

## xtask

- **职责**：开发自动化命令入口：受影响 crate 测试、清理、基准、样本、语法生成、Vim 对照与打包辅助。
- **对外契约**：`main()`（`xtask/src/main.rs:50`）、`dev::test`（`xtask/src/dev.rs:361`）、`dev::tidy`（`:444`）、`samples::samples`（`xtask/src/samples.rs:23`）、`bench::bench`（`xtask/src/bench.rs:41`）、`vim::fixtures`（`xtask/src/vim.rs:47`）、`syntax::run`（`xtask/src/syntax.rs:184`）。
- **依赖方向**：依赖 `winc-config`、`winc-version`、`winc-preview`、`winc-vim`、`winc-syntax`；不被产品 crate 依赖。
- **已知脆弱点**：`xtask/src/dev.rs:30` 的 `LAYERS` 是 workspace 依赖分层校验源；新增内部依赖必须在此登记，否则 `cargo xtask test` 失败。
- **最后核对**：2026-12-26 @ `a22c012`

## 未覆盖

- 无
