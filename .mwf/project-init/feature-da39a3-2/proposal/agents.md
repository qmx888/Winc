# PROJECT KNOWLEDGE BASE

**Generated:** 2026-12-26

## OVERVIEW
Project: **Winc**（桌面编辑器，Rust 编写，基于自研 UI 工具包 CPUI）
Stack: Rust 1.99.1（edition 2024）、Cargo workspace、winit、ropey、cpui-render、Fluent（i18n）
平台: macOS（主开发）、Linux、Windows；许可证 GPL-3.0-or-later

## STRUCTURE
```
crates/            工作区各 crate，按职责拆分
xtask/             开发自动化（测试、基准、打包）
docs/              架构图与被忽略的文档目录
features/          项目文档与功能产物
release/           各平台发布脚本与签名说明
.github/           CI、发布、Issue 模板与贡献指南
.winc/run.json     项目运行配置示例
```

| Crate | 职责 |
| --- | --- |
| `winc` | 可执行入口，仅调用 `winc-app` |
| `winc-app` | 应用层：窗口、事件、视图、输入、平台集成 |
| `winc-editor` | 无界面编辑器逻辑：文档、工作区、Git、格式化 |
| `winc-core` | 文本、编辑、撤销、diff，与界面无关 |
| `winc-syntax` | 语法高亮（`limn` 语法 + 运行时混合 DFA） |
| `winc-search` | 项目搜索、`.gitignore`/`files.exclude` 过滤 |
| `winc-lsp` | LSP/DAP 客户端、服务器生命周期、协议类型 |
| `winc-preview` | 图片、SVG、Markdown、PDF、Word、表格预览 |
| `winc-typeset` | Markdown 预览排版 |
| `winc-pty` | 终端模拟与伪终端辅助进程 |
| `winc-backend` | 本地/远端主机文件系统访问抽象 |
| `winc-server` | SSH 远端服务进程 |
| `winc-watch` | 目录监视（WSL、远端主机） |
| `winc-config` | 配置与状态文件（`.winc/config.json` 等） |
| `winc-i18n` | 界面文案（Fluent，`en-US` + `zh-CN`） |
| `winc-keymap` | 快捷键表与预设 |
| `winc-layout` | 设置页与工作区布局 |
| `winc-theme` | 主题与调色板 |
| `winc-vim` | Vim 模式（无界面）：按键、命令、解析、求值 |
| `winc-emoji` | Emoji 元数据表 |
| `winc-version` | 从 `VERSION` 读取版本号 |
| `xtask` | 开发自动化：测试、基准、打包、样本生成 |

## COMMANDS
| Action | Command |
|--------|---------|
| Build/Run | `cargo run --release`（`-- 路径` 打开文件/目录） |
| Test（改动 crate） | `cargo xtask test`（macOS/Linux，相对 HEAD） |
| Test（全部） | `cargo xtask test --all` |
| Test（Windows） | `cargo test --workspace --locked --no-fail-fast` |
| Format | `cargo fmt --all --check` |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Docs | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` |
| Bench | `cargo xtask bench`（启动、内存、滚动对照预算） |
| Samples | `cargo xtask samples`（生成到 `target/samples/`） |
| 语法生成 | `cargo xtask syntax [--check] [--bless]` |
| Vim 对照用例 | `cargo xtask vim-fixtures [--check] [--full]` |

`cargo xtask` 是 `.cargo/config.toml` 中的别名（`run --package xtask --`）。

## CODING STANDARDS
* **语言**: Rust edition 2024，最低 1.91，工具链固定 1.99.1（`rust-toolchain.toml`）
* **安全**: `unsafe_code = "deny"`；`unsafe` 块必须带 SAFETY 注释
* **文档**: 公开条目必须有文档；`missing_errors_doc`/`missing_panics_doc`/`missing_safety_doc`/`doc_markdown`/`broken_intra_doc_links` 均为 warn，CI 以 `-D warnings` 视为错误
* **格式**: `rustfmt.toml`（默认设置）；注释用正式、中性语气，100 列换行，写「做什么、为什么」不写历史
* **文件访问**: `winc-app`/`winc-editor`/`winc-preview` 禁止直接调用 `std::fs` 与 `Path` 文件方法，统一走 `winc_backend::fs`；`std::fs::canonicalize` 一律用 `winc_config::files::canonicalize`
* **clippy.toml**: 根目录一份 + 上述三 crate 各一份（覆盖根配置），修改根配置时需同步三份（`xtask` 测试检查）
* **依赖**: 不轻易新增依赖，需权衡二进制体积与启动速度
* **测试**: 按行为而非外观编写；每个功能最多 1–2 个聚焦测试；优先保留防数据丢失/写错目标/状态损坏的测试；提交前删除一次性测试
* **提交信息**: `type: subject`（type ∈ build/chore/ci/docs/feat/fix/perf/refactor/revert/style/test，无 scope），subject 用祈使句且仅可打印 ASCII；body 72 列换行
* **PR**: 面向 `dev` 分支，每个 PR 必须关联 Issue 并签署 CLA

## WHERE TO LOOK
* **Source**: `crates/*/src/`
* **Tests**: 同 crate 内 `tests.rs`、`src/**/tests/`、`crates/*/tests/`
* **i18n**: `crates/winc-i18n/locales/{en-US,zh-CN}/`
* **CI**: `.github/workflows/ci.yml`
* **发布**: `release/README.md`、`.github/workflows/release*.yml`
* **贡献指南**: `.github/CONTRIBUTING.md`
* **项目配置示例**: `.winc/run.json`
* **架构说明**: `README.md`（crate 职责表）
* **架构图**: `docs/architecture.md`（模块边界、对外契约、依赖方向）
* **术语表**: `GLOSSARY.md`
* **架构决策**: `docs/adr/`

## NOTES
* 仓库默认分支为 `dev`；`main` 只接受 `dev` 合入，合入即触发版本发布
* 版本号唯一来源是根目录 `VERSION`，crate 的 `Cargo.toml` 不带版本号
* CI 在 `.github/workflows/ci.yml` 中自行计算受影响 crate 及反向依赖，并直接运行 `cargo clippy`、`cargo doc`、`cargo test`；本地用 `cargo xtask test` 测受影响 crate
* Windows 需 `git config --global core.autocrlf false`，测试按 LF 比较
* 远端（SSH）功能涉及 `winc-backend`、`winc-server`，CI 有独立的 Windows SSH 主机测试
* 终端测试会启动本机 shell；字体测试需要等宽与 CJK 字体
* `release/out/`、`target/`、`samples/`、`docs/` 已被 `.gitignore` 忽略
