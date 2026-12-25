# 验证记录

> 合并前由 release owner 读的记录：可核对，不是自我安慰。

## 运行身份

- 目标基线分支：`master`
- 本次运行分支：`feat/v0.1.0/002-external-tools-settings`

## 构建

- 命令：`cargo check -p winc-layout -p winc-app --tests`
- 退出码：0

## 测试

- 运行的套件：`cargo test -p winc-config --lib external`、`cargo test -p winc-layout --lib settings::tools`、`cargo test -p winc-i18n`
- 通过/总数：external 13 通过；settings::tools 3 通过；winc-i18n 3 通过
- 复跑命令：`node /Users/lwf/workspace/myproject/ref/pi-agent/workflow/mwf/workflows/sdd/checks/verification.mjs gate features/v0.1.0/002-external-tools-settings --spec features/v0.1.0/002-external-tools-settings/spec.md`

## 端到端

- 来自 e2e-checklist.md 的用例：AC-01..AC-13
- 自动化 / 手工：配置写回、禁用项往返、工具页映射、变量列表、i18n 有自动测试；菜单/设置页绘制、变量点击插入、测试运行与打开配置需真实窗口手动冒烟。
- 各自观察到：自动化项通过；手工项未在当前无窗口环境执行。

## 未验证

- 工具设置页新建/编辑/复制/删除/禁用、变量插入、测试运行与打开配置的真实窗口交互未手工冒烟。
- 无项目时项目工具操作提示仅做代码路径核对，未做窗口验证。
- 完整工作区回归（`scripts/test.sh` 或 `cargo test --workspace`）在本轮未跑。

## 合并检查

- 合并目标：`master`（与状态契约 `Base:` 一致）。
- 运行分支：`feat/v0.1.0/002-external-tools-settings`。
- 评审结论：`code-review.md` 为 `PASS_WITH_WARNINGS`（Reviewer: code-review-llm，Independence: independent）；F1–F5 为次要延后项。
- 验证账本：`verification.json` 已记录红/绿，`verification.mjs gate` 通过；2 项 notVerified 已列明。
- 架构守卫：`arch.mjs` 通过（50 changed files: 30 tracked, 20 untracked）。
