# 验证记录

> 合并前由 release owner 读的记录：可核对，不是自我安慰。
> 只写事实与命令；设计与评审见 design.md / code-review.md，不要在此复述。

## 运行身份

- 目标基线分支：`master`
- 本次运行分支：`feat/v0.1.0/001-feature-bddb44`

## 构建

- 命令：`cargo check -p winc-config --tests && cargo check -p winc-app --tests`
- 退出码：0

## 测试

- 运行的套件：`cargo test -p winc-config --lib external`、`cargo test -p winc-app --test external_tools`、`cargo test -p winc-i18n`、`scripts/test.sh`
- 通过/总数：定向套件 10 + 3 + 3 通过；`scripts/test.sh` 工作区测试通过（跳过既有 `git::sync::tests::commits_pushed_by_others_are_pulled_before_pushing` 环境失败用例）
- 复跑命令：`node /Users/lwf/workspace/myproject/ref/pi-agent/workflow/mwf/workflows/sdd/checks/verification.mjs gate features/v0.1.0/001-external-tools --spec features/v0.1.0/001-external-tools/spec.md`

## 端到端

- 来自 e2e-checklist.md 的用例：AC-01..AC-17
- 自动化 / 手工：配置合并/审批哈希/IDEA 宏/选区/i18n 有自动测试；菜单/快捷键/输出模式/对话框/设置页为手工项，当前无窗口环境未执行。
- 各自观察到：自动化项通过；手工项未验证。

## 未验证

- 工具设置页（AC-14）在 T007 跳过，未接入设置页增删改查、变量选择、测试运行与打开配置。
- 菜单/快捷键/按钮入口、输出模式与问题定位需真实窗口手动冒烟；当前环境仅做代码与定向测试验证。
- 项目工具首次/变更确认的窗口交互未做真实窗口验证，仅验证审批哈希与确认流程代码路径。

## 合并检查

- 合并目标：`master`（与状态契约 `Base:` 一致）。
- 运行分支：`feat/v0.1.0/001-feature-bddb44`。
- 评审结论：`code-review.md` 为 `PASS_WITH_WARNINGS`（Reviewer: code-review-llm，Independence: independent）；F1/F2 已修，F3-F14 已记录为次要延后项。
- 验证账本：`verification.json` 已记录红/绿，`verification.mjs gate` 通过；2 项 notVerified 已在上文列明。
- 架构守卫：`arch.mjs` 通过（53 changed files: 24 tracked, 29 untracked）。
