# project-init · inspect — 项目现状事实表

- 工作树：`/Users/lwf/workspace/myproject/ref/Winc/.tty7/worktrees/fable-lynx`
- 基线：`fable-lynx` @ `a22c012`
- 范围：只记录本工作树已读取或已执行验证的事实，不提出改动建议；不改任何项目文档或配置。

## 1. 技术栈、包管理与命令

| 事实 | 证据 |
| --- | --- |
| Rust Cargo workspace，resolver 3；members `crates/*` + `xtask`，默认成员 `crates/winc` | `Cargo.toml:1-4` |
| edition 2024，最低 rust-version 1.91 | `Cargo.toml:7-8` |
| 许可证 GPL-3.0-or-later，仓库 `DEEIX-AI/Winc`，主页 `winc.si` | `Cargo.toml:10-12` |
| 工具链固定 1.99.1，附带 rustfmt、clippy 组件 | `rust-toolchain.toml:1-4` |
| 包管理为 Cargo（有 `Cargo.lock`；根目录无 `package.json`、`pnpm-workspace.yaml`、`Makefile`、`Justfile`） | 根目录 `ls -la` |
| `cargo xtask` 别名定义为 `run --package xtask --` | `.cargo/config.toml:1-2` |
| 根目录 `rustfmt.toml` 只设 `edition = "2024"`，其余为默认 | `rustfmt.toml:1` |
| 版本号当前 `0.3.1030`，唯一来源根目录 `VERSION`；各 crate 不写版本号 | `VERSION:1`；`crates/winc-version/Cargo.toml:2-3` |
| 构建/运行：`cargo run --release`；`cargo run --release -- PATH` 打开文件或目录 | `README.md:132-133`；`README.zh-CN.md:132-133` |
| 测试（改动 crate）：`cargo xtask test`（macOS/Linux，相对 HEAD） | `README.md:141`；`.github/CONTRIBUTING.md:53` |
| 测试（全部）：`cargo xtask test --all`（macOS/Linux） | `README.md:142`；`.github/CONTRIBUTING.md:65` |
| 测试（Windows）：`cargo test --workspace --locked --no-fail-fast` | `README.md:148`；`.github/CONTRIBUTING.md:72` |
| 格式：`cargo fmt --all --check` | `.github/CONTRIBUTING.md:63`；`.github/workflows/ci.yml:265` |
| Lint：`cargo clippy --workspace --all-targets -- -D warnings`（CI 带 `--locked` 并按受影响包执行） | `README.md:143`；`.github/CONTRIBUTING.md:64`；`.github/workflows/ci.yml:300` |
| 文档：`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`（CI 同设 `RUSTDOCFLAGS=-D warnings`） | `README.md:144`；`.github/CONTRIBUTING.md:66`；`.github/workflows/ci.yml:302-304` |
| 基准：`cargo xtask bench`（启动、内存、滚动对照预算） | `README.md:145`；`xtask/src/main.rs:5` |
| 其它 xtask 子命令：`samples`、`test`、`tidy`、`syntax`、`vim-fixtures`、`bench`、`app`、`icons` 等 | `xtask/src/main.rs:4-27,53-95` |
| 无独立类型检查脚本/命令；Rust 编译检查由 `cargo check`（run.json）与 CI clippy/test 覆盖 | `.winc/run.json:26-27`；`.github/workflows/ci.yml:300,383` |
| `.winc/run.json` 5 个运行配置：run / clean / run SSH / check / test | `.winc/run.json:3-38` |
| CI 触发：PR 到 `dev`、push 到 `dev`、手动；PR 只选受影响 crate 及反向依赖，push `dev` 全量 | `.github/workflows/ci.yml:36-43`；`.github/workflows/ci.yml:85-249` |
| CI 任务：Format（Linux）、lint（clippy + docs，三平台）、test（三平台）；Windows test 另跑 bundled ConPTY 与 SSH 主机测试 | `.github/workflows/ci.yml:253-304,308-394,407-438` |
| 文档叙述中「CI 用 `cargo xtask test`」与工作流不一致：CI 自己计算受影响包后直接运行 `cargo clippy/doc/test` | `.github/workflows/ci.yml:85-249,300,303,383` |

## 2. 顶层目录、源码根、测试根与全量模块清单

| 事实 | 证据 |
| --- | --- |
| 顶层目录：`.agents/ .cargo/ .github/ .mwf/ .pi/ .winc/ crates/ docs/ features/ release/ xtask/` | 根目录 `ls -la` |
| 源码根：`crates/各crate/src/`；辅助入口 `xtask/src/` | `Cargo.toml:3`；根目录结构 |
| 全局可执行入口：`crates/winc/src/main.rs:7` 调用 `winc_app::run()` | `crates/winc/src/main.rs:1-8` |
| 独立二进制入口：`winc-pty`、`winc-server`、`winc-watch` 各有 `src/main.rs` | `crates/winc-pty/src/main.rs:1`；`crates/winc-server/src/main.rs:1`；`crates/winc-watch/src/main.rs:1` |
| 工作区共 22 个模块：`crates/*` 21 个 crate + `xtask` | `Cargo.toml:3`；`ls crates` 共 21 项 |
| 源码 `.rs` 文件共 1813 个（`crates/` 下统计） | `find crates -type f -name '*.rs' \| wc -l` |
| 测试根：同 crate 内 `tests.rs`（216 个）、`src/**/tests/`（`winc-syntax`）及 `crates/*/tests/`（5 个 crate） | `find` 统计；`crates/winc-syntax/src/tests`、`crates/winc-syntax/languages/tests` |
| 有独立 `tests/` 目录的 5 个 crate：`winc-pty`、`winc-server`、`winc-typeset`、`winc-vim`、`winc-watch` | `find crates -maxdepth 2 -type d -name tests` |
| 文档根：`README.md`、`README.zh-CN.md`、`docs/architecture.md`、`release/README.md`、`.github/CONTRIBUTING.md` | 根目录/目录文件列表 |

### 全量模块清单（22）

| 模块名 | 目录 | manifest / 入口证据 | 一句话职责 |
| --- | --- | --- | --- |
| `winc` | `crates/winc/` | `crates/winc/Cargo.toml:2-3`；`crates/winc/src/main.rs:1-8` | 可执行文件入口，仅调用 `winc-app` |
| `winc-app` | `crates/winc-app/` | `crates/winc-app/Cargo.toml:2-3`；`crates/winc-app/src/lib.rs:1` | 桌面程序实现：窗口、布局、圆润风格界面、输入处理 |
| `winc-backend` | `crates/winc-backend/` | `crates/winc-backend/Cargo.toml:2-3`；`crates/winc-backend/src/lib.rs:1` | 文件系统访问入口，区分本机路径与远端主机路径 |
| `winc-config` | `crates/winc-config/` | `crates/winc-config/Cargo.toml:2-3`；`crates/winc-config/src/lib.rs:1` | 用户配置：平台配置路径、JSON 读写、字体设置解析，无 GUI 依赖 |
| `winc-core` | `crates/winc-core/` | `crates/winc-core/Cargo.toml:2-3`；`crates/winc-core/src/lib.rs:1` | 文本内核：位置换算、选区、编辑、撤销、光标移动；无 IO、无线程 |
| `winc-editor` | `crates/winc-editor/` | `crates/winc-editor/Cargo.toml:2-3`；`crates/winc-editor/src/lib.rs:1` | 无界面编辑器：文档、标签、工作区文件树、编辑命令、读写文件 |
| `winc-emoji` | `crates/winc-emoji/` | `crates/winc-emoji/Cargo.toml:2-3`；`crates/winc-emoji/src/lib.rs:1` | emoji 序列规则：合成图形与默认 emoji 显示字符；无依赖 |
| `winc-i18n` | `crates/winc-i18n/` | `crates/winc-i18n/Cargo.toml:2-3`；`crates/winc-i18n/src/lib.rs:1` | 界面文案多语言：Fluent 语言包、语言选择、消息查找与格式化 |
| `winc-keymap` | `crates/winc-keymap/` | `crates/winc-keymap/Cargo.toml:2-3`；`crates/winc-keymap/src/lib.rs:1` | 快捷键动作表、按键解析、预设/自定义绑定、VS Code 与 JetBrains 导入 |
| `winc-layout` | `crates/winc-layout/` | `crates/winc-layout/Cargo.toml:2-3`；`crates/winc-layout/src/lib.rs:1` | 区域几何布局、设置页分区与控件排版、对话框与浮层计算 |
| `winc-lsp` | `crates/winc-lsp/` | `crates/winc-lsp/Cargo.toml:2-3`；`crates/winc-lsp/src/lib.rs:1` | 语言服务器客户端：进程、消息传输与文档同步 |
| `winc-preview` | `crates/winc-preview/` | `crates/winc-preview/Cargo.toml:2-3`；`crates/winc-preview/src/lib.rs:1` | 预览解析与光栅化：图片解码、SVG、Markdown（公式/mermaid）等 |
| `winc-pty` | `crates/winc-pty/` | `crates/winc-pty/Cargo.toml:2-3`；`crates/winc-pty/src/lib.rs:1`、`src/main.rs:1` | 终端：VT 解析、屏幕网格、回滚缓冲、主程序协议与伪终端辅助进程 |
| `winc-search` | `crates/winc-search/` | `crates/winc-search/Cargo.toml:2-3`；`crates/winc-search/src/lib.rs:1` | 查找核心：匹配器、打开文件规则解码、并行遍历与逐块搜索（本机/远端共用） |
| `winc-server` | `crates/winc-server/` | `crates/winc-server/Cargo.toml:2-3`；`crates/winc-server/src/main.rs:1` | 远端主机服务进程：经标准输入输出为本机 winc 执行文件操作 |
| `winc-syntax` | `crates/winc-syntax/` | `crates/winc-syntax/Cargo.toml:2-3`；`crates/winc-syntax/src/lib.rs:1` | 语法高亮：使用 limn 分析文档 |
| `winc-theme` | `crates/winc-theme/` | `crates/winc-theme/Cargo.toml:2-3`；`crates/winc-theme/src/lib.rs:1` | 界面配色、文件类型图标记号、尺寸常量与 VS Code 主题导入 |
| `winc-typeset` | `crates/winc-typeset/` | `crates/winc-typeset/Cargo.toml:2-3`；`crates/winc-typeset/src/lib.rs:1` | Markdown 预览排版：把块排成带位置的文字、图形和图片 |
| `winc-version` | `crates/winc-version/` | `crates/winc-version/Cargo.toml:2-3`；`crates/winc-version/src/lib.rs:1` | 产品版本号：编译时嵌入根目录 `VERSION` 文件 |
| `winc-vim` | `crates/winc-vim/` | `crates/winc-vim/Cargo.toml:2-3`；`crates/winc-vim/src/lib.rs:1` | Vim 模式无界面部分：按键记法、命令表、解析与求值 |
| `winc-watch` | `crates/winc-watch/` | `crates/winc-watch/Cargo.toml:2-3`；`crates/winc-watch/src/lib.rs:1`、`src/main.rs:1` | 在文件所在机器监视目录（WSL/远端），经标准输出向 winc 报告变化 |
| `xtask` | `xtask/` | `xtask/Cargo.toml:2-3`；`xtask/src/main.rs:1` | 开发自动化：测试、清理、基准、样本、语法与 Vim 用例、打包 |

### 既有架构文档覆盖范围

| 事实 | 证据 |
| --- | --- |
| `docs/architecture.md` 存在，共 57 行；已被 `.gitignore:5` 忽略 | `wc -l docs/architecture.md`；`.gitignore:5` |
| 当前只覆盖 5 个模块：`winc-config`、`winc-app`、`winc-layout`、`winc-keymap`、`winc-i18n` | `docs/architecture.md:9-13,15-53` |
| 明确列为「未覆盖」的 17 个模块：`winc`、`winc-core`、`winc-editor`、`winc-syntax`、`winc-search`、`winc-lsp`、`winc-preview`、`winc-pty`、`winc-backend`、`winc-server`、`winc-watch`、`winc-theme`、`winc-typeset`、`winc-vim`、`winc-emoji`、`winc-version`、`xtask` | `docs/architecture.md:55-57` |
| 该文档顶部链接 `../AGENTS.md`，但本工作树根目录没有 `AGENTS.md` | `docs/architecture.md:3`；根目录 `ls -la` |

## 3. 编码风格与约定

| 事实 | 证据 |
| --- | --- |
| 格式配置仅 edition 2024；注释正式中性、100 列换行，写「做什么/为什么」不写历史 | `rustfmt.toml:1`；`.github/CONTRIBUTING.md:105-106` |
| 公开条目必须有文档（`missing_docs` warn）；rustdoc 链接需有效 | `Cargo.toml:94-102` |
| `unsafe_code = "deny"`；`unsafe` 相关文档 lint（`missing_safety_doc`、`undocumented_unsafe_blocks`）为 warn | `Cargo.toml:94-95,104-112` |
| `Result`/panic 文档 lint：`missing_errors_doc`、`missing_panics_doc`、`doc_markdown` 为 warn | `Cargo.toml:104-112` |
| 根 `clippy.toml` 禁止直接调用 `std::fs::canonicalize` 与 `Path::canonicalize`，要求改用 `winc_config::files::canonicalize` | `clippy.toml:5-9` |
| 三份覆盖配置：`crates/winc-app/clippy.toml`、`crates/winc-editor/clippy.toml`、`crates/winc-preview/clippy.toml` 存在；app 版禁止多种 `std::fs`/`Path` 访问方法，要求经 `winc_backend::fs` | 三个文件存在；`crates/winc-app/clippy.toml:6-31`；根 `clippy.toml:1-3` |
| 实际代码风格：`//!` 模块文档 + 中文注释；Windows 条件属性独立注释 | `crates/winc/src/main.rs:1-5`；`crates/winc-i18n/src/catalog.rs:1-4` |
| 枚举与变体命名：PascalCase，文档注释逐项说明；插件变量枚举 `ContextVariable` | `crates/winc-config/src/plugin/variables.rs:8-33` |
| i18n 文案同时在 `en-US` 与 `zh-CN` `.ftl` 文件，经 `include_str!` 编译期嵌入 | `crates/winc-i18n/src/catalog.rs:10-35`；`.github/CONTRIBUTING.md:103-104` |
| 测试按行为而非外观，每个功能最多 1–2 个聚焦测试；保留防数据丢失/写错目标/状态损坏的测试 | `.github/CONTRIBUTING.md:83-97` |
| 提交信息 `type: subject`，type 固定列表、无 scope、subject 祈使且 printable ASCII、body 72 列 | `.github/CONTRIBUTING.md:108-118` |
| PR 面向 `dev` 且必须关联 Issue 并签 CLA | `.github/CONTRIBUTING.md:10-20,38-41` |
| 依赖需权衡二进制体积与启动速度 | `.github/CONTRIBUTING.md:101-102` |
| `.gitattributes`：Vim fixture 标记 linguist-generated；pty shell 脚本强制 LF | `.gitattributes:1-4` |
| 未发现 `.editorconfig` 或独立缩进/引号配置文件 | 根目录 `ls -la` |

## 4. 既有文档清单与缺失清单

| 项 | 状态 | 证据 |
| --- | --- | --- |
| 工作树根 `AGENTS.md` | 不存在 | 根目录 `ls -la` |
| 子目录 `AGENTS.md` / `CLAUDE.md` / `.cursorrules` / `.cursor/rules` / `.github/copilot-instructions.md` | 均未发现 | `find` |
| 父 checkout `/Users/lwf/workspace/myproject/ref/Winc/AGENTS.md` | 存在（90 行，已由 harness 作为项目指令加载）；不属于本工作树 `a22c012` 文件 | 父目录 `ls`/`wc -l` |
| 父 checkout 对 `AGENTS.md` 的事实核对 | 构建/测试/格式/lint/docs/bench/子命令与配置一致；「CI 用 `cargo xtask test`」与 CI 工作流不符，见第 1 节末行；「默认分支 `dev`」本地无法从 CI 单独验证，仅分支列表有 `dev` | 父 `AGENTS.md:44-90`；`.github/workflows/ci.yml:85-249,300,303,383` |
| `README.md`、`README.zh-CN.md` | 各存在，各 226 行 | `wc -l README.md README.zh-CN.md` |
| `release/README.md` | 存在 | `ls release` |
| `.github/CONTRIBUTING.md` | 存在，167 行 | `wc -l .github/CONTRIBUTING.md` |
| `docs/architecture.md` | 存在，57 行，gitignored；覆盖 5/22 模块，17 个列「未覆盖」 | `wc -l`；`.gitignore:5`；`docs/architecture.md:9-57` |
| `features/constitution.md` | 本工作树不存在（`features/` 为空目录） | `ls -la features` |
| `GLOSSARY.md` | 不存在 | `ls GLOSSARY.md` |
| `docs/adr/` | 不存在 | `ls docs/adr` |
| `features/*` 特性文档 | 无（`features/` 为空） | `find features -type f` 无输出 |
| 父 checkout `features/constitution.md` | 存在，21 行（通用模板） | 父目录 `wc -l` |
| 父 checkout `features/v0.1.0/` 特性产物 | 存在（上一轮/历史 sdd 产物） | 父目录 `ls features/v0.1.0` |
| 当前 run 状态 | `.mwf/runs/feature-da39a3-2/progress.md`：inspect 当前，draft/confirm 待办 | `.mwf/runs/feature-da39a3-2/progress.md:8-12` |

## 5. 规则目录与配置声明

| 项 | 状态 / 事实 | 证据 |
| --- | --- | --- |
| `.agents/rules/` | 目录存在，0 个规则文件 | `ls -la .agents/rules` |
| `.claude/rules/` | 不存在 | `ls .claude` 报 No such file |
| `.pi/rules/` | 不存在；`.pi/` 仅有空 `tasks/` | `ls .pi`；`ls .pi/rules` 报 No such file |
| `mwf.config.json` | 不存在 | `ls mwf.config.json` 报 No such file |
| `features/mwf.json` | 不存在 | `features/` 为空；`find` 无结果 |
| `routing.mode` | 无配置文件，无声明可读 | 同上 |
| `gate-config.architecture.file` | 本工作树无任何 `gate-config.json` | `find . -name gate-config.json` 无输出 |
| `gate-config.rules.dir` | 本工作树无任何 `gate-config.json` | 同上 |
| 其它手写配置段 | 未发现 | 同上 |
| 规则目录候选证据 | 现有目录只有 `.agents/rules/`（空） | 根目录 `ls -la` |

## 6. 可复用事实与归属

| 主题 | 已写位置 |
| --- | --- |
| 技术栈、平台、许可证、启动/内存指标 | `README.md:27-68`；`README.zh-CN.md:27-68` |
| crate 职责表 | `README.md:152-174`；各 crate `Cargo.toml:2-3` |
| 构建/测试/格式/lint/docs/bench 命令 | `README.md:127-148`；`.github/CONTRIBUTING.md:48-76` |
| 编码规范、测试原则、提交信息 | `.github/CONTRIBUTING.md:78-116` |
| CI 检查顺序、受影响包判定、平台矩阵 | `.github/workflows/ci.yml:32-465` |
| 5 个模块的职责/契约/依赖/脆弱点 | `docs/architecture.md:9-53` |
| 其余 17 个模块的架构事实 | 无（文档列为未覆盖） |
| 领域术语表 | 无（缺 `GLOSSARY.md`） |
| 架构决策记录 | 无（缺 `docs/adr/`） |
| 项目宪章条款 | 本工作树无 `features/constitution.md` |
| 模块级规则 | 无（`.agents/rules/` 为空） |
| 项目运行配置示例 | `.winc/run.json:1-40` |
| `cargo xtask` 别名与子命令 | `.cargo/config.toml:1-2`；`xtask/src/main.rs:4-27,53-95` |

## 7. 本次需要新建/更新的项（事实缺口，不含方案）

| 项 | 现状 | 依据 |
| --- | --- | --- |
| 根 `AGENTS.md` | 本工作树缺失；父 checkout 有上一轮版本但未随 `a22c012` 进入本树 | 根目录 `ls`；父目录 `ls` |
| 架构文档 | `docs/architecture.md` 存在但只覆盖 5/22 模块，且被 `.gitignore:5` 忽略；顶部链接指向缺失的 `../AGENTS.md` | `docs/architecture.md:3,9-57`；`.gitignore:5` |
| 宪章 | 本工作树缺 `features/constitution.md` | `features/` 为空 |
| 术语表 | 缺 `GLOSSARY.md` | `ls GLOSSARY.md` 报 No such file |
| ADR | 缺 `docs/adr/` | `ls docs/adr` 报 No such file |
| 模块规则 | `.agents/rules/` 为空 | `ls -la .agents/rules` |
| 初始化配置 | 缺 `mwf.config.json` 与 `features/mwf.json` | 两文件均不存在 |
| 文档指针对齐 | 父 `AGENTS.md` 的 WHERE TO LOOK 未指向 `docs/architecture.md`，且 CI 执行方式描述有偏差（见第 1、4 节） | 父 `AGENTS.md:73-81,86`；`.github/workflows/ci.yml:300,303,383` |
