# Implementation — Justfile 大纲识别

## 票据

执行 `.scratch/003-matt/issues/01-just-symbol-rules.md`（唯一票，无阻塞边）。

## TDD 过程（红 → 绿）

1. **红**：先写 `navigation/symbols/tests.rs` 两个用例（配方 → Function、赋值 → Variable；静默配方、属性行、import/mod），运行失败——`recognize` 无 `just` 分支，大纲为空。
2. **绿**：在 `recognize` 加 `"justfile"`（Justfile）分支与三条正则：
   - `JUST_ASSIGN`：顶层 `name := / +=`（含 `export`、`alias` 前缀）→ Variable
   - `JUST_RECIPE`：行首可选 `@` 静默前缀 + 名字 + 可选参数 + 冒号 → Function；参数可含 `=`（默认值）但不含 `:`/`#`，`:=` 赋值不会被误判
   - `JUST_IMPORT`：`import '路径'` / `mod 模块名` → Module（名字含 `/`、`.`）
3. 修正两处后全绿：配方冒号移到可选参数组之后（`build:` 这类无参数配方此前漏识别）；import 名字字符集补 `.`（`shared/flags.just` 完整捕获）。

## 参考的既有实现

- `crates/winc-editor/src/navigation/symbols.rs` makefile 分支（`MAKE_TARGET`，同形的目标行识别）
- 同文件 jai 分支（带专属正则常量 + 语言分支的写法与注释风格）
- 测试组织沿用 `navigation/goto.rs` + `navigation/goto/tests.rs` 的 `#[cfg(test)] mod tests;` 模式

## 关键实现细节

- 语言 id 是 `justfile`（含扩展名全称），分支字符串必须与其一致，否则分支永不命中。
- 配方名 `[A-Za-z_][\w-]*`，`@` 剥离；属性行（`[private]` 等）不产出符号（spec 边界）。
- 顶层全平：level 取行首缩进列（0），`depth` 由主循环按层级栈推导。

## 验证

- `cargo test -p winc-editor --lib navigation::symbols`：2 passed
- `scripts/test.sh`（跳过已知的 git::sync 环境失败用例）：全绿
- `cargo fmt --all`、`cargo clippy --workspace --all-targets -- -D warnings`：通过
