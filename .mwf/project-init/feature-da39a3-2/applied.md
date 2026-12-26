# Apply 记录

## 落盘结果

- `apply.mjs`：`apply ok: 8 target(s), 8 changed (AGENTS.md, docs/architecture.md, features/constitution.md, GLOSSARY.md, mwf.config.json, .agents/rules/winc-config.md, .agents/rules/winc-app.md, .agents/rules/winc-i18n.md)`

## 写入/更新的真实路径

- `AGENTS.md`
- `docs/architecture.md`（被 `.gitignore` 忽略，落盘在本地工作树）
- `features/constitution.md`
- `GLOSSARY.md`
- `mwf.config.json`
- `.agents/rules/winc-config.md`
- `.agents/rules/winc-app.md`
- `.agents/rules/winc-i18n.md`

## 复核结果

- `applied.mjs`：`applied ok: AGENTS.md, docs/architecture.md, features/constitution.md, GLOSSARY.md, 3 rule file(s), mwf.config.json`
- 提案校验：`proposal ok: architecture=docs/architecture.md, articles=5, terms=5, rules=3 (harvest), routing=trail`
- 未执行代码改动、生产测试、git commit。
