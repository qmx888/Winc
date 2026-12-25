# Constitution (project-owned)

This file is a **template**, not the live law. At start the engine copies it to the project's
`features/constitution.md` if that file does not exist, and every gate reads the project copy from
then on. Edit the project file — edits here only affect projects that have not created one yet.

Global law for THIS project. The articles below are generic methodology defaults; a project may
rewrite, add or delete them in its own copy (numbering, count and content are project-owned), and
`gate-config.constitution.articles` can still override individual articles by id for one run. A
design that violates any article of the project copy is a blocker, not a trade-off.

| Article | Rule |
| --- | --- |
| V1 | A behaviour claim in a document must be verified: measured, reproduced by a script, or covered by a test. An unverified claim belongs in memory, marked `hypothesis`. |
| V2 | No hardcoded password, secret, `api_key`, or `access_token`. Secrets come from the environment. |
| V3 | A green gate must mean something really ran: a check executes a real command or compares an evidence digest — an empty-run check is a false pass. |

Each article maps to a machine check where one exists; where it does not, the constitution
check in design review is the enforcement point. "Partially machine-enforced" is the honest
status and must be stated as such. Project articles (package structure, layering, authorisation
flow) are confirmed per project — they do not belong in this shipped default.
