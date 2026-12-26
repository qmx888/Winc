# Verification — Justfile 大纲识别

## 已验证

- **V1（acceptance）**：`cargo test -p winc-editor --lib navigation::symbols`
  - 红：移除 `recognize` 的 Justfile 分支后 2 个用例失败（exit 101），证明测试编码的是本特征的行为
  - 绿：恢复分支后 2 passed（exit 0），覆盖 spec 的三个 Gherkin 场景（配方 → Function；静默配方/属性行；赋值 → Variable 且不与配方混淆）与 import/mod → Module
  - 覆盖文件：`crates/winc-editor/src/navigation/symbols.rs`、`crates/winc-editor/src/navigation/symbols/tests.rs`

## 未验证（notVerified）

- 真机打开 `.just` 文件的人工核对（大纲面板显示、点击跳转到配方行）：本环境无法驱动 GUI；符号提取 seam 的行为已由 V1 覆盖。
- 远端主机的 Justfile：符号提取在本机文本上进行，路径规则一致，但未在远端会话实测。
