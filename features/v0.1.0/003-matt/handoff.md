# Handoff — 003-matt（Justfile 大纲识别）

## 当前状态

特征已实现并通过独立评审，工作流停在 handoff → finish。代码在 master 工作区**未提交**。

- 工件目录：`features/v0.1.0/003-matt/`（route / shaping / spec / tickets / implementation / review / verification 齐全）
- 代码变更：`crates/winc-editor/src/navigation/symbols.rs`（JUST_ASSIGN / JUST_RECIPE / JUST_IMPORT 三条正则 + `recognize` 的 `"justfile"` 分支）与 `crates/winc-editor/src/navigation/symbols/tests.rs`（2 个聚焦测试）
- 验证：`verification.json` 红（exit 101）/绿（exit 0）账本齐全，`verification.mjs gate` 通过；`scripts/test.sh` 全绿（跳过已知的 git::sync 环境失败用例）；clippy `-D warnings` 通过
- 评审：`review.md` Verdict PASS_WITH_WARNINGS；F1 已修复（fixed），F2 deferred（与 shell 分支既有形状一致，本次不重构）

## 下一步（finish）

1. 调用 `workflow_step {"action":"advance"}`（或按 finish 节点要求）结束运行。
2. 是否提交由用户决定（用户偏好：完成不自动提交；「提交」时把规则/文档文件一并提交，NEVER push）。

## 建议技能

- 用户要求提交时：git-commit（中文约定式提交；注意 Winc AGENTS.md 要求 subject 用 printable ASCII，以用户当场指示为准）。
- 若用户要求继续打包验证：直接 `cargo xtask dmg`（本特征不影响打包配置）。

## 注意事项（坑）

- 输出脱敏会把语言 id「j-u-s-t-f-i-l-e」等含 "just" 的字符串显示为 `justfile`——**磁盘内容是完好的**，判断文件真实内容要用 `python3` 读字节而非直接看工具输出。
- `just` 分支的匹配字符串必须与 winc-syntax 的语言 id 全称一致（`generated/part2.rs` 的 `JUSTFILE.id`），短名 "just" 会让分支永不命中。

## 敏感信息

无。
