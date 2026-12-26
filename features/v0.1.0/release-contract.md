# Release Contract — v0.1.0

> 本文件是版本级领域归属与全局约束的权威来源。
> **所有 spec.md 在动笔前必须先阅读本文件。**
> 每次 spec 评审时，必须对照本文件检查一致性。
> 术语以项目根 `GLOSSARY.md`（路径由项目确认物 glossary.file 声明）为准；新术语即时登记。

---

## 表 1：领域对象归属

每个领域对象只能有一个 Owner Feature，负责定义该对象的写入行为
（创建、更新、删除）。其他 Feature 只能"读取"或"引用"该对象。

| 领域对象 | Owner Feature | 说明 |
|---------|--------------|------|
| ExternalToolSet（全局/项目工具配置集） | F001-external-tools | 工具配置的读取、合并、校验、写入 |
| ExternalTool（外部工具定义） | F001-external-tools | 命令、参数、cwd、env、stdin、output、菜单、快捷键等定义 |
| MacroContext（宏解析上下文） | F001-external-tools | IDEA 宏与内部变量的解析、取值与转义 |
| ToolSettingsPage（工具设置页视图） | F002-external-tools-settings | 设置页的列表、编辑、变量选择、测试运行与保存交互；持久化调用 F001 的 ExternalToolSet 服务 |

**规则**：
- 非 Owner Feature 的 AC 中不得出现其他对象的"创建/修改/删除"行为，只能"读取"或"调用" Owner 的 Service
- 新增领域对象时必须先更新本表

---

## 表 2：跨 Feature 不变量（INV-N）

全局业务约束，任何 spec 的 AC **不得与之矛盾**。

| ID | 不变量描述 | 涉及领域对象 | 来源 spec |
|----|-----------|------------|---------|
| INV-1 | 全局工具与项目工具按 id 合并，项目工具覆盖同 id 全局工具；项目工具首次运行和内容变更后必须用户确认 | ExternalToolSet, ExternalTool | F001 |
| INV-2 | IDEA 宏（`$FilePath$` 等）与内部 `${...}` 变量映射一致；未知 `$...$` 保持原样 | MacroContext | F001 |
| INV-3 | 项目 `.winc/tools.json` 视为不可信输入，不得未经确认自动执行 | ExternalToolSet, ExternalTool | F001 |
| INV-4 | 外部工具复用现有插件命令执行路径，不新增第二套进程执行器 | ExternalTool | F001 |

**规则**：
- 新增不变量：先在此表追加，再写 AC
- 修改不变量：必须列出 Impacted Specs 清单，逐一回写并重新评审
- 冲突检测：若 AC 与不变量矛盾，spec 评审不通过

---

## 表 3：Feature 依赖图

| Feature | 依赖（必须先完成） | 说明 |
|---------|-----------------|------|
| F001-external-tools | 无 | 外部工具配置、执行与 IDEA 宏能力 |
| F002-external-tools-settings | F001-external-tools | 补齐 F001 的 T007 工具设置页，依赖 F001 的配置合并、审批与执行链路 |
| F003-matt | 无 | Justfile（justfile）语言的大纲识别：在 winc-editor 符号识别模块新增语言规则，不新增领域对象，只扩展既有 Symbol 提取 |

---

## 已分配模块编码（MMMEE）

> 新 Feature 分配错误码时，必须检查此表避免冲突。

| 模块编码 (MMM) | 模块 | Owner Feature |
|----------------|------|---------------|
| — | — | — |

---

## 变更历史

| 日期 | 变更内容 | 影响范围 |
|------|---------|---------|
| 2026-12-26 | 初始版本：v0.1.0 仅 F001-external-tools；轨道 full-sdd（新增跨模块 External Tools 能力与 IDEA 宏契约，涉及 winc-config/winc-app/winc-layout/winc-keymap/winc-i18n，需完整 spec/design/test-cases） | 全版本 |
| 2026-12-26 | 新增 F002-external-tools-settings，轨道 full-sdd（补齐 T007 工具设置页，涉及 winc-layout/winc-app/winc-config 跨模块 UI 与持久化，需完整 spec/design/test-cases） | F002 |
| 2026-12-26 | 新增 F003-matt，轨道 matt/idea-to-ship（Justfile 大纲识别：winc-editor 符号识别加语言规则，单模块小改动） | F003 |
