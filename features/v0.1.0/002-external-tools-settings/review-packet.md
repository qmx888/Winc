## Review packet (full)

Base: master · this is the first review of this run: every changed file is in scope.

Changed files (48):

- crates/winc-app/src/app/external_tools.rs
- crates/winc-app/src/app/plugins.rs
- crates/winc-app/src/app/plugins/confirm.rs
- crates/winc-app/src/app/plugins/contributions/tests.rs
- crates/winc-app/src/app/plugins/inputs/validate.rs
- crates/winc-app/src/app/plugins/shortcuts.rs
- crates/winc-app/src/app/settings.rs
- crates/winc-app/src/app/settings/fields.rs
- crates/winc-app/src/app/settings/formatters.rs
- crates/winc-app/src/app/settings/tools.rs
- crates/winc-app/src/app/terminal/run/plugin/tests.rs
- crates/winc-app/src/app/terminal/run/plugin/variables.rs
- crates/winc-app/src/view/settings.rs
- crates/winc-app/tests/external_tools.rs
- crates/winc-config/src/external.rs
- crates/winc-config/src/external/tests.rs
- crates/winc-config/src/lib.rs
- crates/winc-config/src/plugin.rs
- crates/winc-config/src/plugin/interface.rs
- crates/winc-config/src/plugin/scope.rs
- crates/winc-config/src/plugin/snippets.rs
- crates/winc-config/src/plugin/tests.rs
- crates/winc-config/src/plugin/variables.rs
- crates/winc-i18n/locales/en-US/tools.ftl
- crates/winc-i18n/locales/zh-CN/tools.ftl
- crates/winc-layout/src/settings.rs
- crates/winc-layout/src/settings/controls.rs
- crates/winc-layout/src/settings/listed.rs
- crates/winc-layout/src/settings/names.rs
- crates/winc-layout/src/settings/pages.rs
- crates/winc-layout/src/settings/tools.rs
- features/v0.1.0/002-external-tools-settings/code-review.md
- features/v0.1.0/002-external-tools-settings/design.md
- features/v0.1.0/002-external-tools-settings/discovery.md
- features/v0.1.0/002-external-tools-settings/e2e-checklist.md
- features/v0.1.0/002-external-tools-settings/gate-config.json
- features/v0.1.0/002-external-tools-settings/implementation-notes.md
- features/v0.1.0/002-external-tools-settings/review-fast.json
- features/v0.1.0/002-external-tools-settings/review-packet.md
- features/v0.1.0/002-external-tools-settings/review.md
- features/v0.1.0/002-external-tools-settings/rules-policy.json
- features/v0.1.0/002-external-tools-settings/spec.md
- features/v0.1.0/002-external-tools-settings/tasks.json
- features/v0.1.0/002-external-tools-settings/tasks.md
- features/v0.1.0/002-external-tools-settings/test-cases.md
- features/v0.1.0/002-external-tools-settings/verification.json
- features/v0.1.0/002-external-tools-settings/verification.md
- features/v0.1.0/release-contract.md

### git diff --stat

```
 crates/winc-app/src/app/external_tools.rs          |  18 +-
 crates/winc-app/src/app/plugins.rs                 |  15 +-
 crates/winc-app/src/app/plugins/confirm.rs         |   5 +-
 .../src/app/plugins/contributions/tests.rs         |   2 +-
 crates/winc-app/src/app/plugins/inputs/validate.rs |   5 +-
 crates/winc-app/src/app/plugins/shortcuts.rs       |  10 +-
 crates/winc-app/src/app/settings.rs                |   6 +
 crates/winc-app/src/app/settings/fields.rs         |  34 +-
 crates/winc-app/src/app/settings/formatters.rs     |   7 +
 .../winc-app/src/app/terminal/run/plugin/tests.rs  |  14 +-
 .../src/app/terminal/run/plugin/variables.rs       |   1 -
 crates/winc-app/src/view/settings.rs               |   7 +
 crates/winc-app/tests/external_tools.rs            |  26 +-
 crates/winc-config/src/external.rs                 | 357 +++++++++++++++++++--
 crates/winc-config/src/external/tests.rs           | 119 ++++++-
 crates/winc-config/src/lib.rs                      |   2 +-
 crates/winc-config/src/plugin.rs                   |   3 +-
 crates/winc-config/src/plugin/interface.rs         |   2 +-
 crates/winc-config/src/plugin/scope.rs             |   5 +-
 crates/winc-config/src/plugin/snippets.rs          |   2 +-
 crates/winc-config/src/plugin/tests.rs             |  52 ++-
 crates/winc-config/src/plugin/variables.rs         |   3 +-
 crates/winc-i18n/locales/en-US/tools.ftl           |  17 +
 crates/winc-i18n/locales/zh-CN/tools.ftl           |  17 +
 crates/winc-layout/src/settings.rs                 |  10 +
 crates/winc-layout/src/settings/controls.rs        |  17 +-
 crates/winc-layout/src/settings/listed.rs          |   6 +
 crates/winc-layout/src/settings/names.rs           |   4 +
 crates/winc-layout/src/settings/pages.rs           |  11 +-
 features/v0.1.0/release-contract.md                |   5 +-
 30 files changed, 679 insertions(+), 103 deletions(-)
```

### git diff -U0 (code)

```
diff --git a/crates/winc-app/src/app/external_tools.rs b/crates/winc-app/src/app/external_tools.rs
index d7bee46..742319c 100644
--- a/crates/winc-app/src/app/external_tools.rs
+++ b/crates/winc-app/src/app/external_tools.rs
@@ -37,6 +37 @@ pub(super) fn append(
-        let entry = command_from(
-            tool,
-            row,
-            merged.project_ids.contains(&tool.id),
-            root,
-        );
+        let entry = command_from(tool, row, merged.project_ids.contains(&tool.id), root);
@@ -128,2 +123 @@ fn command_from(
-                )
-                    | Reference::Nearest(_)
+                ) | Reference::Nearest(_)
@@ -152,3 +146,3 @@ fn command_from(
-        needs_line: has(&|reference| {
-            matches!(reference, Reference::Context(value) if value.is_position())
-        }),
+        needs_line: has(
+            &|reference| matches!(reference, Reference::Context(value) if value.is_position()),
+        ),
@@ -167 +161 @@ fn command_from(
-}
\ No newline at end of file
+}
diff --git a/crates/winc-app/src/app/plugins.rs b/crates/winc-app/src/app/plugins.rs
index a079eb8..3871864 100644
--- a/crates/winc-app/src/app/plugins.rs
+++ b/crates/winc-app/src/app/plugins.rs
@@ -895,8 +895,7 @@ impl App {
-            let (mut active, notes, syntax) =
-                Contributions::collect(
-                    plugins,
-                    &self.config,
-                    &self.state,
-                    platform,
-                    self.editor.root(),
-                );
+            let (mut active, notes, syntax) = Contributions::collect(
+                plugins,
+                &self.config,
+                &self.state,
+                platform,
+                self.editor.root(),
+            );
diff --git a/crates/winc-app/src/app/plugins/confirm.rs b/crates/winc-app/src/app/plugins/confirm.rs
index 21958ff..3ef6af0 100644
--- a/crates/winc-app/src/app/plugins/confirm.rs
+++ b/crates/winc-app/src/app/plugins/confirm.rs
@@ -55 +55,4 @@ impl App {
-            t!("external-tool-confirm", name = command.command.run.name.as_str())
+            t!(
+                "external-tool-confirm",
+                name = command.command.run.name.as_str()
+            )
diff --git a/crates/winc-app/src/app/plugins/contributions/tests.rs b/crates/winc-app/src/app/plugins/contributions/tests.rs
index 1fedf99..0e01cb7 100644
--- a/crates/winc-app/src/app/plugins/contributions/tests.rs
+++ b/crates/winc-app/src/app/plugins/contributions/tests.rs
@@ -166 +166 @@ fn load_plugin_localization_rejects_symlinks_and_oversized_files() {
-}
\ No newline at end of file
+}
diff --git a/crates/winc-app/src/app/plugins/inputs/validate.rs b/crates/winc-app/src/app/plugins/inputs/validate.rs
index 9942354..ce0af38 100644
--- a/crates/winc-app/src/app/plugins/inputs/validate.rs
+++ b/crates/winc-app/src/app/plugins/inputs/validate.rs
@@ -55 +55,4 @@ pub(in crate::app::plugins) fn input_default(
-                Reference::Input(_) | Reference::Nearest(_) | Reference::Unknown(_) | Reference::Prompt => None,
+                Reference::Input(_)
+                | Reference::Nearest(_)
+                | Reference::Unknown(_)
+                | Reference::Prompt => None,
diff --git a/crates/winc-app/src/app/plugins/shortcuts.rs b/crates/winc-app/src/app/plugins/shortcuts.rs
index 8a7ba17..ffe599f 100644
--- a/crates/winc-app/src/app/plugins/shortcuts.rs
+++ b/crates/winc-app/src/app/plugins/shortcuts.rs
@@ -396,5 +396,5 @@ impl Shortcuts {
-                let inserted = out
-                    .keys
-                    .entry(keys.0)
-                    .or_default()
-                    .insert(keys, entry, None, &|_| false);
+                let inserted =
+                    out.keys
+                        .entry(keys.0)
+                        .or_default()
+                        .insert(keys, entry, None, &|_| false);
diff --git a/crates/winc-app/src/app/settings.rs b/crates/winc-app/src/app/settings.rs
index af401e6..c3dec3b 100644
--- a/crates/winc-app/src/app/settings.rs
+++ b/crates/winc-app/src/app/settings.rs
@@ -22,0 +23 @@ mod switches;
+pub(in crate::app) mod tools;
@@ -174,0 +176,2 @@ pub struct SettingsState {
+    /// 工具设置页的配置与编辑状态。
+    pub(crate) tools: tools::ToolsState,
@@ -935,0 +939,3 @@ impl App {
+        if page == SettingsPage::Tools {
+            self.tools_page_opened();
+        }
diff --git a/crates/winc-app/src/app/settings/fields.rs b/crates/winc-app/src/app/settings/fields.rs
index 200b90c..bb015d8 100644
--- a/crates/winc-app/src/app/settings/fields.rs
+++ b/crates/winc-app/src/app/settings/fields.rs
@@ -15,0 +16,21 @@ impl App {
+        if let Setting::ToolField(tool_field) = setting {
+            let text = self
+                .settings
+                .tools
+                .draft
+                .as_ref()
+                .map(|draft| draft.field_text(tool_field))
+                .unwrap_or_default();
+            let mut text_field = TextField::multiline();
+            text_field.set_text(&text);
+            text_field.select_all();
+            self.settings.tools.active_field = tool_field;
+            self.settings.selected = setting;
+            self.settings.editing = Some((setting, text_field));
+            self.settings.editing_original = Some(text);
+            self.settings.error = None;
+            self.set_focus(Focus::Setting);
+            self.reset_blink();
+            self.request_redraw();
+            return;
+        }
@@ -121,0 +143,12 @@ impl App {
+        if let Setting::ToolField(tool_field) = setting {
+            if let Some(draft) = &mut self.settings.tools.draft {
+                draft.set_field(tool_field, &text);
+            }
+            self.settings.tools.active_field = tool_field;
+            self.settings.editing = None;
+            self.settings.editing_original = None;
+            self.settings.error = None;
+            self.set_focus(Focus::Settings);
+            self.request_redraw();
+            return;
+        }
@@ -123 +155,0 @@ impl App {
-
diff --git a/crates/winc-app/src/app/settings/formatters.rs b/crates/winc-app/src/app/settings/formatters.rs
index 4e5d4cd..1fc26a0 100644
--- a/crates/winc-app/src/app/settings/formatters.rs
+++ b/crates/winc-app/src/app/settings/formatters.rs
@@ -654,0 +655,7 @@ impl App {
+        match setting {
+            Setting::Tool(index) => return self.open_tool_editor(index),
+            Setting::ToolAction(action) => return self.tool_action(action),
+            Setting::ToolField(_) => return self.settings_start_editing(setting),
+            Setting::ToolProblem(_) => return,
+            _ => {}
+        }
diff --git a/crates/winc-app/src/app/terminal/run/plugin/tests.rs b/crates/winc-app/src/app/terminal/run/plugin/tests.rs
index 975e2f1..b701f91 100644
--- a/crates/winc-app/src/app/terminal/run/plugin/tests.rs
+++ b/crates/winc-app/src/app/terminal/run/plugin/tests.rs
@@ -346 +346,4 @@ fn plugin_idea_path_macros_use_root_relative_paths_and_extension() {
-    assert_eq!(context.value(ContextVariable::FileExtension).as_deref(), Some("rs"));
+    assert_eq!(
+        context.value(ContextVariable::FileExtension).as_deref(),
+        Some("rs")
+    );
@@ -349 +352,3 @@ fn plugin_idea_path_macros_use_root_relative_paths_and_extension() {
-        root.file_name().and_then(|name| name.to_str()).map(str::to_owned)
+        root.file_name()
+            .and_then(|name| name.to_str())
+            .map(str::to_owned)
@@ -361 +366,4 @@ fn plugin_idea_path_macros_use_root_relative_paths_and_extension() {
-    assert_eq!(context.value(ContextVariable::FileExtension).as_deref(), Some("txt"));
+    assert_eq!(
+        context.value(ContextVariable::FileExtension).as_deref(),
+        Some("txt")
+    );
diff --git a/crates/winc-app/src/app/terminal/run/plugin/variables.rs b/crates/winc-app/src/app/terminal/run/plugin/variables.rs
index 87569a5..be58c07 100644
--- a/crates/winc-app/src/app/terminal/run/plugin/variables.rs
+++ b/crates/winc-app/src/app/terminal/run/plugin/variables.rs
@@ -166 +165,0 @@ fn substitute_named(
-
diff --git a/crates/winc-app/src/view/settings.rs b/crates/winc-app/src/view/settings.rs
index e782703..0679a0f 100644
--- a/crates/winc-app/src/view/settings.rs
+++ b/crates/winc-app/src/view/settings.rs
@@ -254,0 +255 @@ fn draw_nav_row(
+        SettingsPage::Tools => icons::sliders(frame, icon, p.text, layout.nav),
@@ -445,0 +447,6 @@ fn draw_row(
+        Setting::Tool(i) => app
+            .settings
+            .listed
+            .tools
+            .get(i)
+            .map_or("", |row| winc_layout::kept(&row.label())),
diff --git a/crates/winc-app/tests/external_tools.rs b/crates/winc-app/tests/external_tools.rs
index 350c30d..1a6878c 100644
--- a/crates/winc-app/tests/external_tools.rs
+++ b/crates/winc-app/tests/external_tools.rs
@@ -8 +8,6 @@ use winc_config::plugin::{ContextVariable, Reference, references, substitute};
-fn parse(source: &str) -> (Vec<winc_config::external::ExternalTool>, Vec<winc_config::ConfigProblem>) {
+fn parse(
+    source: &str,
+) -> (
+    Vec<winc_config::external::ExternalTool>,
+    Vec<winc_config::ConfigProblem>,
+) {
@@ -19,4 +24 @@ fn project_tool_overrides_disables_and_changes_approval() {
-        tools: parse(
-            r#"{"tools":[{"id":"fmt","command":"project-fmt","args":["--check"]}]}"#,
-        )
-        .0,
+        tools: parse(r#"{"tools":[{"id":"fmt","command":"project-fmt","args":["--check"]}]}"#).0,
@@ -31 +33,5 @@ fn project_tool_overrides_disables_and_changes_approval() {
-    let merged = merge_tools(global, Some(project), Some(PathBuf::from("/project/.winc/tools.json")));
+    let merged = merge_tools(
+        global,
+        Some(project),
+        Some(PathBuf::from("/project/.winc/tools.json")),
+    );
@@ -37,5 +43,3 @@ fn project_tool_overrides_disables_and_changes_approval() {
-    let changed = parse(
-        r#"{"tools":[{"id":"fmt","command":"project-fmt","args":["--write"]}]}"#,
-    )
-    .0
-    .remove(0);
+    let changed = parse(r#"{"tools":[{"id":"fmt","command":"project-fmt","args":["--write"]}]}"#)
+        .0
+        .remove(0);
diff --git a/crates/winc-config/src/external.rs b/crates/winc-config/src/external.rs
index b4e55c4..4869136 100644
--- a/crates/winc-config/src/external.rs
+++ b/crates/winc-config/src/external.rs
@@ -89 +89,5 @@ impl ExternalTool {
-        add(if self.terminal { "terminal" } else { "background" });
+        add(if self.terminal {
+            "terminal"
+        } else {
+            "background"
+        });
@@ -128,0 +133,6 @@ pub fn approval_key(root: &Path, id: &str) -> PathBuf {
+/// 读取全局外部工具配置的完整结果（含禁用项与问题）。
+pub fn load_global_tools_loaded() -> LoadedTools {
+    load_tools_file(global_tools_path().as_deref())
+}
+
+/// 读取全局外部工具配置，返回可用工具与遇到的问题。
@@ -203,0 +214,304 @@ fn load_tools_file(path: Option<&Path>) -> LoadedTools {
+/// 把工具与禁用标识写回 `path`，使用原子写入；校验失败或写入失败时不改原文件。
+///
+/// # Errors
+///
+/// 工具标识或命令为空、标识重复，或写入文件失败时返回错误说明。
+pub fn write_tools(path: &Path, tools: &[ExternalTool], disabled: &[String]) -> Result<(), String> {
+    validate_tools(tools, disabled)?;
+    let text = format!("{}\n", tools_json(tools, disabled).write(0));
+    crate::files::write_atomic(path, &text)
+        .map_err(|error| format!("无法写入外部工具配置：{error}"))
+}
+
+/// 把工具与禁用标识写回全局 `tools.json`。
+///
+/// # Errors
+///
+/// 无法确定全局配置目录，或校验/写入失败时返回错误说明。
+pub fn save_global_tools(tools: &[ExternalTool], disabled: &[String]) -> Result<(), String> {
+    let path = global_tools_path().ok_or_else(|| "无法确定全局配置目录".to_owned())?;
+    write_tools(&path, tools, disabled)
+}
+
+/// 把工具与禁用标识写回项目 `.winc/tools.json`。
+///
+/// # Errors
+///
+/// 校验或写入失败时返回错误说明。
+pub fn save_project_tools(
+    root: &Path,
+    tools: &[ExternalTool],
+    disabled: &[String],
+) -> Result<(), String> {
+    write_tools(&project_tools_path(root), tools, disabled)
+}
+
+fn validate_tools(tools: &[ExternalTool], disabled: &[String]) -> Result<(), String> {
+    let mut seen = BTreeSet::new();
+    for tool in tools {
+        if tool.id.trim().is_empty() {
+            return Err("工具标识不能为空".to_owned());
+        }
+        if tool.run.command.trim().is_empty() {
+            return Err(format!("工具 {} 的命令不能为空", tool.id));
+        }
+        if !seen.insert(tool.id.as_str()) {
+            return Err(format!("工具标识 {} 重复", tool.id));
+        }
+    }
+    for id in disabled {
+        if id.trim().is_empty() {
+            return Err("禁用的工具标识不能为空".to_owned());
+        }
+        if !seen.insert(id.as_str()) {
+            return Err(format!("工具标识 {} 重复", id));
+        }
+    }
+    Ok(())
+}
+
+fn tools_json(tools: &[ExternalTool], disabled: &[String]) -> Json {
+    let mut entries: Vec<Json> = tools.iter().map(tool_json).collect();
+    entries.extend(disabled.iter().map(|id| {
+        Json::object([
+            ("id", Json::String(id.clone())),
+            ("disabled", Json::Bool(true)),
+        ])
+    }));
+    Json::object([("tools", Json::Array(entries))])
+}
+
+fn tool_json(tool: &ExternalTool) -> Json {
+    let mut items: Vec<(String, Json)> = Vec::new();
+    let mut add = |key: &str, value: Json| items.push((key.to_owned(), value));
+    add("id", Json::String(tool.id.clone()));
+    add("name", Json::String(tool.name.clone()));
+    add("command", Json::String(tool.run.command.clone()));
+    add(
+        "args",
+        Json::Array(
+            tool.run
+                .args
+                .iter()
+                .map(|arg| Json::String(arg.clone()))
+                .collect(),
+        ),
+    );
+    if let Some(cwd) = &tool.run.cwd {
+        add("cwd", Json::String(cwd.clone()));
+    }
+    if !tool.run.env.is_empty() {
+        let env = tool
+            .run
+            .env
+            .iter()
+            .map(|(key, value)| (key.clone(), Json::String(value.clone())))
+            .collect();
+        add("env", Json::Object(env));
+    }
+    add("shell", Json::Bool(tool.shell));
+    add("terminal", Json::Bool(tool.terminal));
+    add("platforms", platforms_json(tool.platforms));
+    add(
+        "stdin",
+        Json::String(
+            match tool.stdin {
+                CommandStdin::None => "none",
+                CommandStdin::Selection => "selection",
+                CommandStdin::Document => "document",
+            }
+            .to_owned(),
+        ),
+    );
+    add("output", output_json(&tool.output));
+    add(
+        "save",
+        Json::String(
+            match tool.save {
+                CommandSave::None => "none",
+                CommandSave::File => "file",
+                CommandSave::All => "all",
+            }
+            .to_owned(),
+        ),
+    );
+    if let Some(confirm) = &tool.confirm {
+        add("confirm", Json::String(confirm.clone()));
+    }
+    if let Some(when) = when_json(&tool.when) {
+        add("when", when);
+    }
+    if !tool.menus.is_empty() {
+        add(
+            "menus",
+            Json::Array(tool.menus.iter().map(menu_json).collect()),
+        );
+    }
+    if !tool.keybindings.is_empty() {
+        add(
+            "keybindings",
+            Json::Array(tool.keybindings.iter().map(keybinding_json).collect()),
+        );
+    }
+    if !tool.buttons.is_empty() {
+        add(
+            "buttons",
+            Json::Array(tool.buttons.iter().map(button_json).collect()),
+        );
+    }
+    Json::object(items)
+}
+
+fn platforms_json(platforms: Platforms) -> Json {
+    Json::Array(
+        platforms
+            .iter()
+            .map(|platform| Json::String(platform.key().to_owned()))
+            .collect(),
+    )
+}
+
+fn output_json(output: &CommandOutput) -> Json {
+    match output {
+        CommandOutput::Notify => Json::String("notify".to_owned()),
+        CommandOutput::NotifyPlain => Json::String("notifyPlain".to_owned()),
+        CommandOutput::Popup => Json::String("popup".to_owned()),
+        CommandOutput::ReplaceSelection => Json::String("replaceSelection".to_owned()),
+        CommandOutput::ReplaceSelectionAndKeep => {
+            Json::String("replaceSelectionAndKeep".to_owned())
+        }
+        CommandOutput::Insert => Json::String("insert".to_owned()),
+        CommandOutput::ReplaceDocument => Json::String("replaceDocument".to_owned()),
+        CommandOutput::NewDocument { language: None } => Json::String("newDocument".to_owned()),
+        CommandOutput::NewDocument {
+            language: Some(language),
+        } => Json::object([(
+            "newDocument",
+            Json::object([("language", Json::String(language.clone()))]),
+        )]),
+        CommandOutput::Clipboard => Json::String("clipboard".to_owned()),
+        CommandOutput::OpenFolder => Json::String("openFolder".to_owned()),
+        CommandOutput::Open { path } => {
+            Json::object([("open", Json::object([("path", Json::String(path.clone()))]))])
+        }
+    }
+}
+
+fn when_json(when: &When) -> Option<Json> {
+    if when == &When::default() {
+        return None;
+    }
+    let mut map = std::collections::BTreeMap::new();
+    let strings = |values: &Option<Vec<String>>| {
+        values
+            .as_ref()
+            .map(|list| Json::Array(list.iter().cloned().map(Json::String).collect()))
+    };
+    if let Some(value) = strings(&when.languages) {
+        map.insert("languages".to_owned(), value);
+    }
+    if let Some(value) = strings(&when.extensions) {
+        map.insert("extensions".to_owned(), value);
+    }
+    if let Some(value) = strings(&when.file_names) {
+        map.insert("fileNames".to_owned(), value);
+    }
+    if let Some(value) = strings(&when.project_files) {
+        map.insert("projectFiles".to_owned(), value);
+    }
+    if let Some(value) = strings(&when.git_hosts) {
+        map.insert("gitHosts".to_owned(), value);
+    }
+    if let Some(remote) = when.remote {
+        map.insert("remote".to_owned(), Json::Bool(remote));
+    }
+    if let Some(platforms) = when.platforms {
+        map.insert("platforms".to_owned(), platforms_json(platforms));
+    }
+    Some(Json::Object(map))
+}
+
+fn target_json(target: &KeybindingTarget) -> Option<Json> {
+    let id = target.id();
+    (!id.is_empty()).then(|| Json::String(id.to_owned()))
+}
+
+fn menu_json(menu: &Menu) -> Json {
+    let mut items: Vec<(String, Json)> = Vec::new();
+    if let Some(command) = target_json(&menu.target) {
+        items.push(("command".to_owned(), command));
+    }
+    items.push((
+        "where".to_owned(),
+        Json::Array(
+            menu.locations
+                .iter()
+                .map(|location| Json::String(location.name().to_owned()))
+                .collect(),
+        ),
+    ));
+    if let Some(title) = &menu.title {
+        items.push(("title".to_owned(), Json::String(title.clone())));
+    }
+    items.push((
+        "position".to_owned(),
+        Json::String(
+            match menu.position {
+                MenuPosition::Start => "start",
+                MenuPosition::End => "end",
+            }
+            .to_owned(),
+        ),
+    ));
+    if let Some(when) = when_json(&menu.when) {
+        items.push(("when".to_owned(), when));
+    }
+    Json::object(items)
+}
+
+fn keybinding_json(binding: &Keybinding) -> Json {
+    let mut items: Vec<(String, Json)> = Vec::new();
+    items.push(("key".to_owned(), Json::String(binding.key.clone())));
+    if let Some(command) = target_json(&binding.target) {
+        items.push(("command".to_owned(), command));
+    }
+    items.push(("platforms".to_owned(), platforms_json(binding.platforms)));
+    if let Some(when) = when_json(&binding.when) {
+        items.push(("when".to_owned(), when));
+    }
+    Json::object(items)
+}
+
+fn button_json(button: &Button) -> Json {
+    let mut items: Vec<(String, Json)> = Vec::new();
+    if let Some(command) = target_json(&button.target) {
+        items.push(("command".to_owned(), command));
+    }
+    items.push((
+        "where".to_owned(),
+        Json::String(
+            match button.location {
+                ButtonLocation::TabBar => "tabBar",
+                ButtonLocation::StatusBar => "statusBar",
+                ButtonLocation::Sidebar => "sidebar",
+                ButtonLocation::Toolbar => "toolbar",
+            }
+            .to_owned(),
+        ),
+    ));
+    items.push(("title".to_owned(), Json::String(button.title.clone())));
+    if let Some(icon) = &button.icon {
+        items.push((
+            "icon".to_owned(),
+            Json::String(match icon {
+                ButtonIcon::Builtin(name) => format!("winc:{name}"),
+                ButtonIcon::File(path) => path.to_string_lossy().into_owned(),
+            }),
+        ));
+    }
+    if let Some(when) = when_json(&button.when) {
+        items.push(("when".to_owned(), when));
+    }
+    Json::object(items)
+}
+
@@ -215 +529,4 @@ fn parse_tools_loaded(path: &Path, source: &str) -> LoadedTools {
-            problems: vec![ConfigProblem::file(path, "外部工具配置不是有效的 JSON".to_owned())],
+            problems: vec![ConfigProblem::file(
+                path,
+                "外部工具配置不是有效的 JSON".to_owned(),
+            )],
@@ -292,6 +609 @@ fn parse_tool_entry(value: &Json) -> Result<ParsedTool, String> {
-        Some(value) => Some(
-            value
-                .as_str()
-                .ok_or("cwd 必须是字符串")?
-                .to_owned(),
-        ),
+        Some(value) => Some(value.as_str().ok_or("cwd 必须是字符串")?.to_owned()),
@@ -301,6 +613,6 @@ fn parse_tool_entry(value: &Json) -> Result<ParsedTool, String> {
-    let shell = object
-        .get("shell")
-        .map_or(Ok(false), |value| value.as_bool().ok_or("shell 必须是布尔值"))?;
-    let terminal = object
-        .get("terminal")
-        .map_or(Ok(false), |value| value.as_bool().ok_or("terminal 必须是布尔值"))?;
+    let shell = object.get("shell").map_or(Ok(false), |value| {
+        value.as_bool().ok_or("shell 必须是布尔值")
+    })?;
+    let terminal = object.get("terminal").map_or(Ok(false), |value| {
+        value.as_bool().ok_or("terminal 必须是布尔值")
+    })?;
@@ -312,6 +624 @@ fn parse_tool_entry(value: &Json) -> Result<ParsedTool, String> {
-        Some(value) => Some(
-            value
-                .as_str()
-                .ok_or("confirm 必须是字符串")?
-                .to_owned(),
-        ),
+        Some(value) => Some(value.as_str().ok_or("confirm 必须是字符串")?.to_owned()),
@@ -459,3 +766 @@ fn parse_buttons(value: Option<&Json>, command_id: &str) -> Result<Vec<Button>,
-        let icon = object
-            .get("icon")
-            .and_then(ButtonIcon::from_json);
+        let icon = object.get("icon").and_then(ButtonIcon::from_json);
@@ -521 +826,3 @@ fn string_array(value: Option<&Json>, field: &str) -> Result<Vec<String>, String
-    let items = value.as_array().ok_or(format!("{field} 必须是字符串数组"))?;
+    let items = value
+        .as_array()
+        .ok_or(format!("{field} 必须是字符串数组"))?;
@@ -662 +969 @@ fn parse_when(value: Option<&Json>) -> Result<When, String> {
-mod tests;
\ No newline at end of file
+mod tests;
diff --git a/crates/winc-config/src/external/tests.rs b/crates/winc-config/src/external/tests.rs
index 796b231..da68083 100644
--- a/crates/winc-config/src/external/tests.rs
+++ b/crates/winc-config/src/external/tests.rs
@@ -117,3 +117,6 @@ fn parses_output_object_and_when_platforms() {
-    assert_eq!(tools[0].output, CommandOutput::Open {
-        path: "${file:dir}/out.txt".to_owned(),
-    });
+    assert_eq!(
+        tools[0].output,
+        CommandOutput::Open {
+            path: "${file:dir}/out.txt".to_owned(),
+        }
+    );
@@ -174 +177,5 @@ fn project_overrides_and_disables_global_tools() {
-        merged.tools.iter().map(|tool| tool.id.as_str()).collect::<Vec<_>>(),
+        merged
+            .tools
+            .iter()
+            .map(|tool| tool.id.as_str())
+            .collect::<Vec<_>>(),
@@ -185 +192,5 @@ fn approval_changes_when_any_runtime_field_changes() {
-    let parse_one = |source: &str| parse_tools(Path::new("/tmp/tools.json"), source).0.remove(0);
+    let parse_one = |source: &str| {
+        parse_tools(Path::new("/tmp/tools.json"), source)
+            .0
+            .remove(0)
+    };
@@ -228 +239,4 @@ fn parses_menus_keybindings_and_buttons() {
-    assert_eq!(tool.menus[0].target, KeybindingTarget::Command("winc.external-tools.fmt".to_owned()));
+    assert_eq!(
+        tool.menus[0].target,
+        KeybindingTarget::Command("winc.external-tools.fmt".to_owned())
+    );
@@ -231 +245,4 @@ fn parses_menus_keybindings_and_buttons() {
-    assert_eq!(tool.keybindings[0].target, KeybindingTarget::Command("winc.external-tools.fmt".to_owned()));
+    assert_eq!(
+        tool.keybindings[0].target,
+        KeybindingTarget::Command("winc.external-tools.fmt".to_owned())
+    );
@@ -235,0 +253,88 @@ fn parses_menus_keybindings_and_buttons() {
+
+fn temp_dir(name: &str) -> PathBuf {
+    let dir = std::env::temp_dir().join(format!("winc-external-{name}-{}", std::process::id()));
+    let _ = std::fs::remove_dir_all(&dir);
+    std::fs::create_dir_all(&dir).unwrap();
+    dir
+}
+
+#[test]
+fn writes_tools_and_disabled_entries_roundtrip() {
+    let dir = temp_dir("roundtrip");
+    let path = dir.join("tools.json");
+    let (tools, problems) = parse(
+        r#"{
+          "tools": [
+            {
+              "id": "fmt",
+              "name": "Format",
+              "command": "jq",
+              "args": [".", "--indent", "2"],
+              "cwd": "${project:root}",
+              "env": {"A": "1"},
+              "shell": true,
+              "terminal": true,
+              "platforms": ["macos", "linux"],
+              "stdin": "selection",
+              "output": "replaceSelection",
+              "save": "file",
+              "confirm": "Run?",
+              "when": {"extensions": ["json"], "remote": false},
+              "menus": [{"where": ["editor"], "title": "Format"}],
+              "keybindings": [{"key": "ctrl+alt+f"}],
+              "buttons": [{"where": "toolbar", "title": "Format", "icon": "winc:play"}]
+            }
+          ]
+        }"#,
+    );
+    assert!(problems.is_empty(), "{problems:?}");
+    write_tools(&path, &tools, &["off".to_owned()]).unwrap();
+    let saved = std::fs::read_to_string(&path).unwrap();
+    let (loaded, problems) = parse_tools(&path, &saved);
+    assert!(problems.is_empty(), "{problems:?}");
+    assert_eq!(loaded.len(), 1);
+    assert_eq!(loaded[0].id, "fmt");
+    assert_eq!(loaded[0].name, "Format");
+    assert_eq!(loaded[0].run.command, "jq");
+    assert_eq!(loaded[0].run.args, [".", "--indent", "2"]);
+    assert_eq!(loaded[0].run.cwd.as_deref(), Some("${project:root}"));
+    assert_eq!(loaded[0].run.env, [("A".to_owned(), "1".to_owned())]);
+    assert!(loaded[0].shell);
+    assert!(loaded[0].terminal);
+    assert_eq!(loaded[0].output, CommandOutput::ReplaceSelection);
+    assert_eq!(loaded[0].save, CommandSave::File);
+    assert_eq!(loaded[0].confirm.as_deref(), Some("Run?"));
+    assert_eq!(loaded[0].menus.len(), 1);
+    assert_eq!(loaded[0].keybindings.len(), 1);
+    assert_eq!(loaded[0].buttons.len(), 1);
+    let loaded_file = parse_tools_loaded(&path, &saved);
+    assert_eq!(loaded_file.disabled, ["off"]);
+    let _ = std::fs::remove_dir_all(&dir);
+}
+
+#[test]
+fn rejects_invalid_tool_without_overwriting() {
+    let dir = temp_dir("invalid");
+    let path = dir.join("tools.json");
+    let (mut tools, _) = parse(r#"{"tools":[{"id":"ok","command":"true"}]}"#);
+    write_tools(&path, &tools, &[]).unwrap();
+    let original = std::fs::read_to_string(&path).unwrap();
+    tools[0].run.command.clear();
+    assert!(write_tools(&path, &tools, &[]).is_err());
+    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
+    let _ = std::fs::remove_dir_all(&dir);
+}
+
+#[test]
+fn saves_project_tools_under_winc_directory() {
+    let root = temp_dir("project");
+    let (tools, _) = parse(r#"{"tools":[{"id":"ok","command":"true"}]}"#);
+    save_project_tools(&root, &tools, &["off".to_owned()]).unwrap();
+    let path = project_tools_path(&root);
+    assert!(path.ends_with(".winc/tools.json"));
+    let (loaded, problems) = parse_tools(&path, &std::fs::read_to_string(&path).unwrap());
+    assert!(problems.is_empty(), "{problems:?}");
+    assert_eq!(loaded[0].id, "ok");
+    let _ = std::fs::remove_dir_all(&root);
+}
+
diff --git a/crates/winc-config/src/lib.rs b/crates/winc-config/src/lib.rs
index 4f5a4bd..2580c94 100644
--- a/crates/winc-config/src/lib.rs
+++ b/crates/winc-config/src/lib.rs
@@ -9,0 +10 @@ pub use lsp_command::LspCommand;
+pub mod external;
@@ -13 +13,0 @@ mod json;
-pub mod external;
diff --git a/crates/winc-config/src/plugin.rs b/crates/winc-config/src/plugin.rs
index d2561fb..af4586a 100644
--- a/crates/winc-config/src/plugin.rs
+++ b/crates/winc-config/src/plugin.rs
@@ -87,2 +87 @@ pub use variables::{
-    shell_words,
-    substitute, tool_command, whole_reference, written,
+    shell_words, substitute, tool_command, whole_reference, written,
diff --git a/crates/winc-config/src/plugin/interface.rs b/crates/winc-config/src/plugin/interface.rs
index 1bcabaa..83efb62 100644
--- a/crates/winc-config/src/plugin/interface.rs
+++ b/crates/winc-config/src/plugin/interface.rs
@@ -272 +272 @@ impl Button {
-}
\ No newline at end of file
+}
diff --git a/crates/winc-config/src/plugin/scope.rs b/crates/winc-config/src/plugin/scope.rs
index 54cd77b..5da1b33 100644
--- a/crates/winc-config/src/plugin/scope.rs
+++ b/crates/winc-config/src/plugin/scope.rs
@@ -140 +140,4 @@ impl Scope<'_> {
-                Reference::Input(_) | Reference::Context(_) | Reference::Nearest(_) | Reference::Prompt => {
+                Reference::Input(_)
+                | Reference::Context(_)
+                | Reference::Nearest(_)
+                | Reference::Prompt => {
diff --git a/crates/winc-config/src/plugin/snippets.rs b/crates/winc-config/src/plugin/snippets.rs
index ac81c9d..fd24eb8 100644
--- a/crates/winc-config/src/plugin/snippets.rs
+++ b/crates/winc-config/src/plugin/snippets.rs
@@ -392 +392 @@ pub fn add_snippet(text: &str, spec: &SnippetSpec) -> Result<SnippetEdit, usize>
-}
\ No newline at end of file
+}
diff --git a/crates/winc-config/src/plugin/tests.rs b/crates/winc-config/src/plugin/tests.rs
index 8912c2f..011fdfb 100644
--- a/crates/winc-config/src/plugin/tests.rs
+++ b/crates/winc-config/src/plugin/tests.rs
@@ -716 +716,4 @@ fn idea_macros_parse_and_unknown_macros_stay_literal() {
-    assert_eq!(found[0], ("", Some(Reference::Context(ContextVariable::FilePath))));
+    assert_eq!(
+        found[0],
+        ("", Some(Reference::Context(ContextVariable::FilePath)))
+    );
@@ -718 +721,4 @@ fn idea_macros_parse_and_unknown_macros_stay_literal() {
-    assert_eq!(found[1].1, Some(Reference::Context(ContextVariable::FileName)));
+    assert_eq!(
+        found[1].1,
+        Some(Reference::Context(ContextVariable::FileName))
+    );
@@ -720 +726,4 @@ fn idea_macros_parse_and_unknown_macros_stay_literal() {
-    assert_eq!(found[2].1, Some(Reference::Context(ContextVariable::FileExtension)));
+    assert_eq!(
+        found[2].1,
+        Some(Reference::Context(ContextVariable::FileExtension))
+    );
@@ -724,5 +733,7 @@ fn idea_macros_parse_and_unknown_macros_stay_literal() {
-
-    let output = substitute("$Unknown$ $FilePath$ $ModuleName$", |reference| match reference {
-        Reference::Context(ContextVariable::FilePath) => Some("/a".to_owned()),
-        _ => None,
-    })
+    let output = substitute(
+        "$Unknown$ $FilePath$ $ModuleName$",
+        |reference| match reference {
+            Reference::Context(ContextVariable::FilePath) => Some("/a".to_owned()),
+            _ => None,
+        },
+    )
@@ -737 +748,4 @@ fn idea_macro_table_maps_to_context_variables() {
-        ("$FilePathRelativeToProjectRoot$", ContextVariable::FilePathRelativeToProjectRoot),
+        (
+            "$FilePathRelativeToProjectRoot$",
+            ContextVariable::FilePathRelativeToProjectRoot,
+        ),
@@ -739 +753,4 @@ fn idea_macro_table_maps_to_context_variables() {
-        ("$FileDirRelativeToProjectRoot$", ContextVariable::FileDirRelativeToProjectRoot),
+        (
+            "$FileDirRelativeToProjectRoot$",
+            ContextVariable::FileDirRelativeToProjectRoot,
+        ),
@@ -745,3 +762,12 @@ fn idea_macro_table_maps_to_context_variables() {
-        ("$SelectionStartLineNumber$", ContextVariable::SelectionStartLine),
-        ("$SelectionEndLineNumber$", ContextVariable::SelectionEndLine),
-        ("$SelectionStartColumn$", ContextVariable::SelectionStartColumn),
+        (
+            "$SelectionStartLineNumber$",
+            ContextVariable::SelectionStartLine,
+        ),
+        (
+            "$SelectionEndLineNumber$",
+            ContextVariable::SelectionEndLine,
+        ),
+        (
+            "$SelectionStartColumn$",
+            ContextVariable::SelectionStartColumn,
+        ),
diff --git a/crates/winc-config/src/plugin/variables.rs b/crates/winc-config/src/plugin/variables.rs
index de6a002..052fdec 100644
--- a/crates/winc-config/src/plugin/variables.rs
+++ b/crates/winc-config/src/plugin/variables.rs
@@ -349,2 +349 @@ pub fn whole_reference(text: &str) -> Option<Reference<'_>> {
-            if text == written(reference)
-                || idea_written(reference).as_deref() == Some(text) =>
+            if text == written(reference) || idea_written(reference).as_deref() == Some(text) =>
diff --git a/crates/winc-i18n/locales/en-US/tools.ftl b/crates/winc-i18n/locales/en-US/tools.ftl
index 554e308..a09aaa3 100644
--- a/crates/winc-i18n/locales/en-US/tools.ftl
+++ b/crates/winc-i18n/locales/en-US/tools.ftl
@@ -15,0 +16,17 @@ settings-tools-prompt-title = Prompt { $index }
+settings-tools-new-global = New Global Tool
+settings-tools-new-project = New Project Tool
+settings-tools-back = Back to List
+settings-tools-save = Save
+settings-tools-cancel = Cancel
+settings-tools-field-name = Name
+settings-tools-field-command = Command
+settings-tools-field-args = Arguments
+settings-tools-field-cwd = Working Directory
+settings-tools-field-env = Environment
+settings-tools-enabled = Enabled
+settings-tools-disabled = Disabled
+settings-tools-project-required = Open a project to manage project tools
+settings-tools-save-failed = Failed to save tool configuration
+settings-tools-open-failed = Failed to open tool configuration
+settings-tools-test-failed = Tool test run failed
+settings-tools-saved = Tool saved
diff --git a/crates/winc-i18n/locales/zh-CN/tools.ftl b/crates/winc-i18n/locales/zh-CN/tools.ftl
index 4b195c9..53c4186 100644
--- a/crates/winc-i18n/locales/zh-CN/tools.ftl
+++ b/crates/winc-i18n/locales/zh-CN/tools.ftl
@@ -15,0 +16,17 @@ settings-tools-prompt-title = 输入 { $index }
+settings-tools-new-global = 新建全局工具
+settings-tools-new-project = 新建项目工具
+settings-tools-back = 返回列表
+settings-tools-save = 保存
+settings-tools-cancel = 取消
+settings-tools-field-name = 名称
+settings-tools-field-command = 命令
+settings-tools-field-args = 参数
+settings-tools-field-cwd = 工作目录
+settings-tools-field-env = 环境变量
+settings-tools-enabled = 启用
+settings-tools-disabled = 已禁用
+settings-tools-project-required = 打开项目后才能管理项目工具
+settings-tools-save-failed = 保存工具配置失败
+settings-tools-open-failed = 打开工具配置失败
+settings-tools-test-failed = 工具测试运行失败
+settings-tools-saved = 工具已保存
diff --git a/crates/winc-layout/src/settings.rs b/crates/winc-layout/src/settings.rs
index d7593a9..3b0a985 100644
--- a/crates/winc-layout/src/settings.rs
+++ b/crates/winc-layout/src/settings.rs
@@ -22,0 +23 @@ mod required;
+mod tools;
@@ -40,0 +42 @@ pub use required::*;
+pub use tools::*;
@@ -588,0 +591,8 @@ pub enum Setting {
+    /// 工具设置页中的第几项工具，参数为列表中的序号。
+    Tool(usize),
+    /// 工具编辑页中的一个文本字段。
+    ToolField(ToolField),
+    /// 工具设置页中的一个动作按钮。
+    ToolAction(ToolAction),
+    /// 工具设置页中的一条配置问题，参数为问题序号。
+    ToolProblem(usize),
diff --git a/crates/winc-layout/src/settings/controls.rs b/crates/winc-layout/src/settings/controls.rs
index 02f7801..68e32f2 100644
--- a/crates/winc-layout/src/settings/controls.rs
+++ b/crates/winc-layout/src/settings/controls.rs
@@ -24,0 +25 @@ impl Setting {
+                | Setting::ToolField(_)
@@ -271 +272,2 @@ impl Setting {
-            | Setting::HostEnv(_) => SettingControl::Command,
+            | Setting::HostEnv(_)
+            | Setting::ToolField(_) => SettingControl::Command,
@@ -322 +324,3 @@ impl Setting {
-            | Setting::PluginResetAll(_) => SettingControl::Action,
+            | Setting::PluginResetAll(_)
+            | Setting::Tool(_)
+            | Setting::ToolAction(_) => SettingControl::Action,
@@ -339 +343,2 @@ impl Setting {
-            | Setting::PluginShown(..) => SettingControl::Search,
+            | Setting::PluginShown(..)
+            | Setting::ToolProblem(_) => SettingControl::Search,
@@ -429 +434,3 @@ impl ActionButton {
-        let label = if setting == Setting::SaveTheme && listed.theme_import == Some(true) {
+        let label = if let Setting::Tool(index) = setting {
+            listed.tools.get(index).map_or("", |row| kept(&row.label()))
+        } else if setting == Setting::SaveTheme && listed.theme_import == Some(true) {
@@ -441,0 +449,2 @@ impl ActionButton {
+                | Setting::ToolAction(_)
+                | Setting::Tool(_)
diff --git a/crates/winc-layout/src/settings/listed.rs b/crates/winc-layout/src/settings/listed.rs
index bc432ce..e76c198 100644
--- a/crates/winc-layout/src/settings/listed.rs
+++ b/crates/winc-layout/src/settings/listed.rs
@@ -86,0 +87,6 @@ pub struct Listed {
+    /// 工具设置页中的工具行。
+    pub tools: Vec<ToolRowListed>,
+    /// 工具编辑页当前的工具序号，列表页为 `None`。
+    pub tool_page: Option<usize>,
+    /// 工具配置问题说明。
+    pub tool_problems: Vec<String>,
diff --git a/crates/winc-layout/src/settings/names.rs b/crates/winc-layout/src/settings/names.rs
index 369511c..0991a4e 100644
--- a/crates/winc-layout/src/settings/names.rs
+++ b/crates/winc-layout/src/settings/names.rs
@@ -259,0 +260 @@ impl Setting {
+            S::Tool(_) | S::ToolField(_) | S::ToolAction(_) | S::ToolProblem(_) => return None,
@@ -530,0 +532,3 @@ impl Setting {
+            Setting::Tool(_) | Setting::ToolProblem(_) => t!("settings-tools-title"),
+            Setting::ToolField(field) => field.label(),
+            Setting::ToolAction(action) => action.label(),
diff --git a/crates/winc-layout/src/settings/pages.rs b/crates/winc-layout/src/settings/pages.rs
index cc23be4..14f7e5d 100644
--- a/crates/winc-layout/src/settings/pages.rs
+++ b/crates/winc-layout/src/settings/pages.rs
@@ -37,0 +38,2 @@ pub enum SettingsPage {
+    /// 工具：全局与项目外部工具。
+    Tools,
@@ -73 +75 @@ impl SettingsPage {
-    pub const ALL: [SettingsPage; 15] = [
+    pub const ALL: [SettingsPage; 16] = [
@@ -85,0 +88 @@ impl SettingsPage {
+        SettingsPage::Tools,
@@ -114,0 +118 @@ impl SettingsPage {
+            SettingsPage::Tools => t!("settings-page-tools"),
@@ -136,0 +141 @@ impl SettingsPage {
+            SettingsPage::Tools => listed.tool_sections(),
@@ -647,0 +653 @@ impl SettingsPage {
+            SettingsPage::Tools => Setting::ToolAction(ToolAction::NewGlobal),
@@ -862,0 +869,3 @@ impl Setting {
+            S::Tool(_) | S::ToolField(_) | S::ToolAction(_) | S::ToolProblem(_) => {
+                SettingsPage::Tools
+            }
diff --git a/crates/winc-app/src/app/settings/tools.rs b/crates/winc-app/src/app/settings/tools.rs
new file mode 100644
index 0000000..5ff5da8
--- /dev/null
+++ b/crates/winc-app/src/app/settings/tools.rs
@@ -0,0 +1,604 @@
+//! 外部工具设置页的状态与操作。
+
+use super::*;
+use winc_config::external::{self, ExternalTool};
+use winc_layout::{ToolAction, ToolField, ToolRowListed, ToolScope};
+
+/// 工具列表中的一条记录，与 `Listed.tools` 的下标一一对应。
+#[derive(Debug, Clone)]
+pub struct ToolEntry {
+    /// 所属范围。
+    pub scope: ToolScope,
+    /// 工具标识。
+    pub id: String,
+}
+
+/// 正在编辑的工具草稿。
+#[derive(Debug, Clone)]
+pub struct ToolDraft {
+    /// 编辑前的工具标识；新建时为 `None`。
+    pub original_id: Option<String>,
+    /// 所属范围。
+    pub scope: ToolScope,
+    /// 草稿内容。
+    pub tool: ExternalTool,
+}
+
+impl ToolDraft {
+    /// 返回字段当前文字。
+    pub fn field_text(&self, field: ToolField) -> String {
+        match field {
+            ToolField::Name => self.tool.name.clone(),
+            ToolField::Command => self.tool.run.command.clone(),
+            ToolField::Args => self.tool.run.args.join("\n"),
+            ToolField::Cwd => self.tool.run.cwd.clone().unwrap_or_default(),
+            ToolField::Env => self
+                .tool
+                .run
+                .env
+                .iter()
+                .map(|(key, value)| format!("{key}={value}"))
+                .collect::<Vec<_>>()
+                .join("\n"),
+        }
+    }
+
+    /// 写入字段文字。
+    pub fn set_field(&mut self, field: ToolField, text: &str) {
+        match field {
+            ToolField::Name => self.tool.name = text.to_owned(),
+            ToolField::Command => self.tool.run.command = text.to_owned(),
+            ToolField::Args => {
+                self.tool.run.args = text
+                    .lines()
+                    .filter(|line| !line.is_empty())
+                    .map(str::to_owned)
+                    .collect();
+            }
+            ToolField::Cwd => {
+                self.tool.run.cwd = (!text.is_empty()).then(|| text.to_owned());
+            }
+            ToolField::Env => {
+                self.tool.run.env = text
+                    .lines()
+                    .filter_map(|line| line.split_once('='))
+                    .map(|(key, value)| (key.trim().to_owned(), value.to_owned()))
+                    .filter(|(key, _)| !key.is_empty())
+                    .collect();
+            }
+        }
+        self.tool.run.name = self.tool.name.clone();
+    }
+}
+
+/// 工具设置页的应用状态。
+#[derive(Debug, Default)]
+pub struct ToolsState {
+    /// 全局启用的工具。
+    pub global: Vec<ExternalTool>,
+    /// 全局禁用的标识。
+    pub global_disabled: Vec<String>,
+    /// 项目启用的工具与禁用标识。
+    pub project: Option<(Vec<ExternalTool>, Vec<String>)>,
+    /// 当前项目根目录。
+    pub root: Option<PathBuf>,
+    /// 列表行与存储的对应关系。
+    pub entries: Vec<ToolEntry>,
+    /// 正在编辑的草稿。
+    pub draft: Option<ToolDraft>,
+    /// 最近聚焦的编辑字段。
+    pub active_field: ToolField,
+    /// 配置问题文字。
+    pub problems: Vec<String>,
+}
+
+fn blank_tool(id: String) -> ExternalTool {
+    ExternalTool {
+        id: id.clone(),
+        name: id,
+        run: winc_config::RunConfig::default(),
+        shell: false,
+        terminal: false,
+        platforms: winc_config::plugin::Platforms::ALL,
+        stdin: Default::default(),
+        output: Default::default(),
+        save: Default::default(),
+        confirm: None,
+        when: Default::default(),
+        menus: Vec::new(),
+        keybindings: Vec::new(),
+        buttons: Vec::new(),
+    }
+}
+
+fn unique_id(existing: Vec<String>, base: &str) -> String {
+    if !existing.iter().any(|id| id == base) {
+        return base.to_owned();
+    }
+    for n in 2..1000 {
+        let candidate = format!("{base}-{n}");
+        if !existing.iter().any(|id| id == &candidate) {
+            return candidate;
+        }
+    }
+    format!("{base}-copy")
+}
+
+fn command_detail(tool: &ExternalTool) -> String {
+    let mut parts = vec![tool.run.command.clone()];
+    parts.extend(tool.run.args.iter().cloned());
+    parts.join(" ")
+}
+
+impl App {
+    /// 重新读取全局与项目工具配置并刷新工具设置页的行。
+    pub(in crate::app) fn refresh_tools(&mut self) {
+        let root = self.editor.root().map(Path::to_path_buf);
+        let merged = external::load_merged_tools(root.as_deref());
+        let loaded_global = external::load_global_tools_loaded();
+        let global = loaded_global.tools.clone();
+        let project = root.as_deref().map(|root| {
+            let loaded = external::load_project_tools(root);
+            (loaded.tools, loaded.disabled)
+        });
+        self.settings.tools.global = global;
+        self.settings.tools.global_disabled = loaded_global.disabled.clone();
+        self.settings.tools.project = project;
+        self.settings.tools.root = root;
+        self.settings.tools.problems = merged
+            .problems
+            .iter()
+            .map(|problem| problem.message.clone())
+            .collect();
+
+        let mut entries = Vec::new();
+        let mut rows = Vec::new();
+        for tool in &self.settings.tools.global {
+            entries.push(ToolEntry {
+                scope: ToolScope::Global,
+                id: tool.id.clone(),
+            });
+            rows.push(ToolRowListed {
+                id: tool.id.clone(),
+                name: tool.name.clone(),
+                scope: ToolScope::Global,
+                detail: command_detail(tool),
+                enabled: true,
+                draft: false,
+            });
+        }
+        for id in &self.settings.tools.global_disabled {
+            entries.push(ToolEntry {
+                scope: ToolScope::Global,
+                id: id.clone(),
+            });
+            rows.push(ToolRowListed {
+                id: id.clone(),
+                name: id.clone(),
+                scope: ToolScope::Global,
+                detail: String::new(),
+                enabled: false,
+                draft: false,
+            });
+        }
+        if let Some((tools, disabled)) = &self.settings.tools.project {
+            for tool in tools {
+                entries.push(ToolEntry {
+                    scope: ToolScope::Project,
+                    id: tool.id.clone(),
+                });
+                rows.push(ToolRowListed {
+                    id: tool.id.clone(),
+                    name: tool.name.clone(),
+                    scope: ToolScope::Project,
+                    detail: command_detail(tool),
+                    enabled: true,
+                    draft: false,
+                });
+            }
+            for id in disabled {
+                entries.push(ToolEntry {
+                    scope: ToolScope::Project,
+                    id: id.clone(),
+                });
+                rows.push(ToolRowListed {
+                    id: id.clone(),
+                    name: id.clone(),
+                    scope: ToolScope::Project,
+                    detail: String::new(),
+                    enabled: false,
+                    draft: false,
+                });
+            }
+        }
+        self.settings.tools.entries = entries;
+        self.settings.listed.tools = rows;
+        self.settings.listed.tool_problems = self.settings.tools.problems.clone();
+        self.settings.cache = None;
+    }
+
+    /// 打开工具设置页时刷新数据。
+    pub(in crate::app) fn tools_page_opened(&mut self) {
+        self.settings.tools.draft = None;
+        self.settings.listed.tool_page = None;
+        self.refresh_tools();
+    }
+
+    fn tool_entries_for(&self, scope: ToolScope) -> Vec<String> {
+        self.settings
+            .tools
+            .entries
+            .iter()
+            .filter(|entry| entry.scope == scope)
+            .map(|entry| entry.id.clone())
+            .collect()
+    }
+
+    fn open_tool_draft(&mut self, draft: ToolDraft) {
+        self.settings.tools.active_field = ToolField::Command;
+        self.settings.tools.draft = Some(draft);
+        self.settings.listed.tool_page = Some(0);
+        self.settings.selected = Setting::ToolField(ToolField::Command);
+        self.settings.scroll = 0.0;
+        self.settings.cache = None;
+        self.request_redraw();
+    }
+
+    fn close_tool_editor(&mut self) {
+        self.settings.tools.draft = None;
+        self.settings.listed.tool_page = None;
+        self.settings.selected = Setting::ToolAction(ToolAction::NewGlobal);
+        self.settings.scroll = 0.0;
+        self.refresh_tools();
+        self.request_redraw();
+    }
+
+    /// 处理工具设置页动作。
+    pub(in crate::app) fn tool_action(&mut self, action: ToolAction) {
+        match action {
+            ToolAction::NewGlobal => {
+                let ids = self.tool_entries_for(ToolScope::Global);
+                let id = unique_id(ids, "tool");
+                let draft = ToolDraft {
+                    original_id: None,
+                    scope: ToolScope::Global,
+                    tool: blank_tool(id),
+                };
+                self.open_tool_draft(draft);
+            }
+            ToolAction::NewProject => {
+                if self.settings.tools.root.is_none() {
+                    self.show_settings_error(t!("settings-tools-project-required"));
+                    return;
+                }
+                let ids = self.tool_entries_for(ToolScope::Project);
+                let id = unique_id(ids, "tool");
+                let draft = ToolDraft {
+                    original_id: None,
+                    scope: ToolScope::Project,
+                    tool: blank_tool(id),
+                };
+                self.open_tool_draft(draft);
+            }
+            ToolAction::Back | ToolAction::Cancel => self.close_tool_editor(),
+            ToolAction::Save => self.save_tool_draft(),
+            ToolAction::Copy => self.copy_tool_draft(),
+            ToolAction::Delete => self.delete_tool_draft(),
+            ToolAction::ToggleEnabled => self.toggle_tool_draft(),
+            ToolAction::Test => self.test_tool_draft(),
+            ToolAction::OpenConfig => self.open_tool_config(),
+            ToolAction::InsertVariable(index) => {
+                if let Some(variable) = winc_layout::variables::get(index) {
+                    self.insert_tool_variable(variable);
+                }
+            }
+        }
+    }
+
+    fn insert_tool_variable(&mut self, variable: &str) {
+        let field = self.settings.tools.active_field;
+        if let Some(draft) = &mut self.settings.tools.draft {
+            let text = format!("{}{variable}", draft.field_text(field));
+            draft.set_field(field, &text);
+        }
+        if let Some((setting, text_field)) = &mut self.settings.editing
+            && let Setting::ToolField(tool_field) = setting
+        {
+            let text = format!("{}{variable}", text_field.text());
+            text_field.set_text(&text);
+            text_field.set_caret(text.len(), false);
+            self.settings.tools.active_field = *tool_field;
+        }
+        self.request_redraw();
+    }
+
+    /// 打开工具编辑页。
+    pub(in crate::app) fn open_tool_editor(&mut self, index: usize) {
+        let Some(entry) = self.settings.tools.entries.get(index).cloned() else {
+            return;
+        };
+        let tools = match entry.scope {
+            ToolScope::Global => &self.settings.tools.global,
+            ToolScope::Project => match &self.settings.tools.project {
+                Some((tools, _)) => tools,
+                None => return,
+            },
+        };
+        let tool = tools
+            .iter()
+            .find(|tool| tool.id == entry.id)
+            .cloned()
+            .unwrap_or_else(|| blank_tool(entry.id.clone()));
+        let draft = ToolDraft {
+            original_id: Some(entry.id),
+            scope: entry.scope,
+            tool,
+        };
+        self.open_tool_draft(draft);
+    }
+
+    fn save_scope(&mut self, scope: ToolScope) -> bool {
+        let (tools, disabled, path) = match scope {
+            ToolScope::Global => (
+                self.settings.tools.global.clone(),
+                self.settings.tools.global_disabled.clone(),
+                external::global_tools_path(),
+            ),
+            ToolScope::Project => match &self.settings.tools.project {
+                Some((tools, disabled)) => (
+                    tools.clone(),
+                    disabled.clone(),
+                    self.settings
+                        .tools
+                        .root
+                        .as_deref()
+                        .map(external::project_tools_path),
+                ),
+                None => (Vec::new(), Vec::new(), None),
+            },
+        };
+        let Some(path) = path else {
+            self.show_settings_error(t!("settings-tools-save-failed"));
+            return false;
+        };
+        match external::write_tools(&path, &tools, &disabled) {
+            Ok(()) => true,
+            Err(error) => {
+                self.show_settings_error(&error);
+                false
+            }
+        }
+    }
+
+    fn apply_draft(&mut self, draft: &ToolDraft) -> bool {
+        let tool = draft.tool.clone();
+        let original = draft.original_id.clone();
+        let update = |tools: &mut Vec<ExternalTool>, disabled: &mut Vec<String>| -> bool {
+            if let Some(original) = &original {
+                if let Some(slot) = tools.iter_mut().find(|tool| &tool.id == original) {
+                    *slot = tool.clone();
+                } else if !tools.iter().any(|item| item.id == tool.id) {
+                    tools.push(tool.clone());
+                } else {
+                    return false;
+                }
+            } else if tools.iter().any(|item| item.id == tool.id) {
+                return false;
+            } else {
+                tools.push(tool.clone());
+            }
+            disabled.retain(|id| id != &tool.id);
+            true
+        };
+        match draft.scope {
+            ToolScope::Global => update(
+                &mut self.settings.tools.global,
+                &mut self.settings.tools.global_disabled,
+            ),
+            ToolScope::Project => {
+                let Some((tools, disabled)) = &mut self.settings.tools.project else {
+                    return false;
+                };
+                update(tools, disabled)
+            }
+        }
+    }
+
+    fn save_tool_draft(&mut self) {
+        let Some(draft) = self.settings.tools.draft.clone() else {
+            return;
+        };
+        if draft.tool.id.trim().is_empty() || draft.tool.run.command.trim().is_empty() {
+            self.show_settings_error(t!("settings-tools-save-failed"));
+            return;
+        }
+        if !self.apply_draft(&draft) {
+            self.show_settings_error(t!("settings-tools-save-failed"));
+            return;
+        }
+        if !self.save_scope(draft.scope) {
+            self.refresh_tools();
+            return;
+        }
+        self.settings.tools.draft = None;
+        self.settings.listed.tool_page = None;
+        self.refresh_tools();
+        self.refresh_plugins();
+        if let Some(index) = self
+            .settings
+            .tools
+            .entries
+            .iter()
+            .position(|entry| entry.id == draft.tool.id && entry.scope == draft.scope)
+        {
+            self.settings.selected = Setting::Tool(index);
+        }
+        self.request_redraw();
+    }
+
+    fn copy_tool_draft(&mut self) {
+        let Some(draft) = self.settings.tools.draft.clone() else {
+            return;
+        };
+        let ids = self.tool_entries_for(draft.scope);
+        let id = unique_id(ids, &format!("{}-copy", draft.tool.id));
+        let mut tool = draft.tool.clone();
+        tool.id = id.clone();
+        tool.name = format!("{} copy", tool.name);
+        let copy = ToolDraft {
+            original_id: None,
+            scope: draft.scope,
+            tool,
+        };
+        if self.apply_draft(&copy) && self.save_scope(copy.scope) {
+            self.refresh_tools();
+            self.refresh_plugins();
+        }
+        self.request_redraw();
+    }
+
+    fn delete_tool_draft(&mut self) {
+        let Some(draft) = self.settings.tools.draft.clone() else {
+            return;
+        };
+        let id = draft.original_id.unwrap_or_else(|| draft.tool.id.clone());
+        match draft.scope {
+            ToolScope::Global => {
+                self.settings.tools.global.retain(|tool| tool.id != id);
+                self.settings
+                    .tools
+                    .global_disabled
+                    .retain(|item| item != &id);
+            }
+            ToolScope::Project => {
+                if let Some((tools, disabled)) = &mut self.settings.tools.project {
+                    tools.retain(|tool| tool.id != id);
+                    disabled.retain(|item| item != &id);
+                }
+            }
+        }
+        if self.save_scope(draft.scope) {
+            self.settings.tools.draft = None;
+            self.settings.listed.tool_page = None;
+            self.refresh_tools();
+            self.refresh_plugins();
+        }
+        self.request_redraw();
+    }
+
+    fn toggle_tool_draft(&mut self) {
+        let Some(draft) = self.settings.tools.draft.clone() else {
+            return;
+        };
+        let id = draft.original_id.unwrap_or_else(|| draft.tool.id.clone());
+        let disabling = match draft.scope {
+            ToolScope::Global => self.settings.tools.global.iter().any(|tool| tool.id == id),
+            ToolScope::Project => self
+                .settings
+                .tools
+                .project
+                .as_ref()
+                .is_some_and(|(tools, _)| tools.iter().any(|tool| tool.id == id)),
+        };
+        match draft.scope {
+            ToolScope::Global => {
+                if disabling {
+                    self.settings.tools.global.retain(|tool| tool.id != id);
+                    if !self.settings.tools.global_disabled.contains(&id) {
+                        self.settings.tools.global_disabled.push(id);
+                    }
+                } else {
+                    self.settings
+                        .tools
+                        .global_disabled
+                        .retain(|item| item != &id);
+                    let mut tool = draft.tool.clone();
+                    tool.id = id.clone();
+                    self.settings.tools.global.push(tool);
+                }
+            }
+            ToolScope::Project => {
+                if let Some((tools, disabled)) = &mut self.settings.tools.project {
+                    if disabling {
+                        tools.retain(|tool| tool.id != id);
+                        if !disabled.contains(&id) {
+                            disabled.push(id);
+                        }
+                    } else {
+                        disabled.retain(|item| item != &id);
+                        let mut tool = draft.tool.clone();
+                        tool.id = id.clone();
+                        tools.push(tool);
+                    }
+                }
+            }
+        }
+        if self.save_scope(draft.scope) {
+            self.settings.tools.draft = None;
+            self.settings.listed.tool_page = None;
+            self.refresh_tools();
+            self.refresh_plugins();
+        }
+        self.request_redraw();
+    }
+
+    fn test_tool_draft(&mut self) {
+        let Some(draft) = self.settings.tools.draft.clone() else {
+            return;
+        };
+        if draft.tool.id.trim().is_empty() || draft.tool.run.command.trim().is_empty() {
+            self.show_settings_error(t!("settings-tools-test-failed"));
+            return;
+        }
+        if !self.apply_draft(&draft) || !self.save_scope(draft.scope) {
+            return;
+        }
+        self.refresh_tools();
+        self.refresh_plugins();
+        let command_id = format!("winc.external-tools.{}", draft.tool.id);
+        self.run_plugin_command_by_id(&command_id);
+        self.request_redraw();
+    }
+
+    fn open_tool_config(&mut self) {
+        let scope = self
+            .settings
+            .tools
+            .draft
+            .as_ref()
+            .map(|draft| draft.scope)
+            .unwrap_or(ToolScope::Global);
+        let path = match scope {
+            ToolScope::Global => external::global_tools_path(),
+            ToolScope::Project => self
+                .settings
+                .tools
+                .root
+                .as_deref()
+                .map(external::project_tools_path),
+        };
+        let Some(path) = path else {
+            self.show_settings_error(t!("settings-tools-project-required"));
+            return;
+        };
+        if !path.exists() {
+            let (tools, disabled) = match scope {
+                ToolScope::Global => (
+                    self.settings.tools.global.clone(),
+                    self.settings.tools.global_disabled.clone(),
+                ),
+                ToolScope::Project => self
+                    .settings
+                    .tools
+                    .project
+                    .clone()
+                    .unwrap_or_else(|| (Vec::new(), Vec::new())),
+            };
+            if let Err(error) = external::write_tools(&path, &tools, &disabled) {
+                self.show_settings_error(&error);
+                return;
+            }
+        }
+        self.open_path(&path);
+    }
+}
diff --git a/crates/winc-layout/src/settings/tools.rs b/crates/winc-layout/src/settings/tools.rs
new file mode 100644
index 0000000..6008e9a
--- /dev/null
+++ b/crates/winc-layout/src/settings/tools.rs
@@ -0,0 +1,330 @@
+//! 外部工具设置页的行模型、动作与变量列表。
+
+use super::*;
+
+/// 工具配置所属范围。
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum ToolScope {
+    /// 全局配置。
+    Global,
+    /// 项目配置。
+    Project,
+}
+
+impl ToolScope {
+    /// 返回范围的界面文字。
+    pub fn label(self) -> &'static str {
+        match self {
+            ToolScope::Global => t!("settings-tools-global"),
+            ToolScope::Project => t!("settings-tools-project"),
+        }
+    }
+}
+
+/// 工具列表中的一行。
+#[derive(Debug, Clone, PartialEq)]
+pub struct ToolRowListed {
+    /// 工具标识。
+    pub id: String,
+    /// 显示名称。
+    pub name: String,
+    /// 所属范围。
+    pub scope: ToolScope,
+    /// 命令摘要。
+    pub detail: String,
+    /// 是否启用。
+    pub enabled: bool,
+    /// 是否是尚未保存的草稿。
+    pub draft: bool,
+}
+
+impl ToolRowListed {
+    /// 返回列表行显示的文字：名称、范围、命令摘要与启用状态。
+    pub fn label(&self) -> String {
+        let status = if self.enabled {
+            t!("settings-tools-enabled")
+        } else {
+            t!("settings-tools-disabled")
+        };
+        if self.detail.is_empty() {
+            format!("{} · {} · {status}", self.name, self.scope.label())
+        } else {
+            format!(
+                "{} · {} · {} · {status}",
+                self.name,
+                self.scope.label(),
+                self.detail
+            )
+        }
+    }
+}
+
+/// 工具编辑页中的文本字段。
+#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
+pub enum ToolField {
+    /// 工具名称。
+    Name,
+    /// 可执行命令。
+    #[default]
+    Command,
+    /// 命令参数。
+    Args,
+    /// 工作目录。
+    Cwd,
+    /// 环境变量。
+    Env,
+}
+
+impl ToolField {
+    /// 返回字段名称。
+    pub fn label(self) -> &'static str {
+        match self {
+            ToolField::Name => t!("settings-tools-field-name"),
+            ToolField::Command => t!("settings-tools-field-command"),
+            ToolField::Args => t!("settings-tools-field-args"),
+            ToolField::Cwd => t!("settings-tools-field-cwd"),
+            ToolField::Env => t!("settings-tools-field-env"),
+        }
+    }
+}
+
+/// 工具设置页的动作。
+#[derive(Debug, Clone, Copy, PartialEq, Eq)]
+pub enum ToolAction {
+    /// 新建全局工具。
+    NewGlobal,
+    /// 新建项目工具。
+    NewProject,
+    /// 返回工具列表。
+    Back,
+    /// 保存当前工具。
+    Save,
+    /// 取消编辑。
+    Cancel,
+    /// 复制当前工具。
+    Copy,
+    /// 删除当前工具。
+    Delete,
+    /// 切换禁用/启用。
+    ToggleEnabled,
+    /// 测试运行当前工具。
+    Test,
+    /// 打开当前范围的配置文件。
+    OpenConfig,
+    /// 把第几个变量插入当前字段。
+    InsertVariable(usize),
+}
+
+impl ToolAction {
+    /// 返回动作的界面文字。
+    pub fn label(self) -> &'static str {
+        match self {
+            ToolAction::NewGlobal => t!("settings-tools-new-global"),
+            ToolAction::NewProject => t!("settings-tools-new-project"),
+            ToolAction::Back => t!("settings-tools-back"),
+            ToolAction::Save => t!("settings-tools-save"),
+            ToolAction::Cancel => t!("settings-tools-cancel"),
+            ToolAction::Copy => t!("settings-tools-copy"),
+            ToolAction::Delete => t!("settings-tools-delete"),
+            ToolAction::ToggleEnabled => t!("settings-tools-disable"),
+            ToolAction::Test => t!("settings-tools-test"),
+            ToolAction::OpenConfig => t!("settings-tools-open-config"),
+            ToolAction::InsertVariable(index) => variables::get(index).unwrap_or(""),
+        }
+    }
+}
+
+/// 可插入工具字段的 IDEA 宏与内部变量。
+pub mod variables {
+    /// 变量列表，顺序与界面显示一致。
+    pub const ALL: [&str; 17] = [
+        "$FilePath$",
+        "$FilePathRelativeToProjectRoot$",
+        "$FileDir$",
+        "$FileDirRelativeToProjectRoot$",
+        "$FileName$",
+        "$FileNameWithoutExtension$",
+        "$FileExtension$",
+        "$LineNumber$",
+        "$ColumnNumber$",
+        "$SelectionStartLineNumber$",
+        "$SelectionEndLineNumber$",
+        "$SelectionStartColumn$",
+        "$SelectionEndColumn$",
+        "$SelectedText$",
+        "$ProjectFileDir$",
+        "$ProjectName$",
+        "$Prompt$",
+    ];
+
+    /// 返回第 `index` 个变量。
+    pub fn get(index: usize) -> Option<&'static str> {
+        ALL.get(index).copied()
+    }
+}
+
+impl Listed {
+    /// 返回工具设置页的分组。
+    pub(super) fn tool_sections(&self) -> Vec<Section> {
+        if let Some(index) = self.tool_page
+            && self.tools.get(index).is_some()
+        {
+            return self.tool_editor_sections();
+        }
+        let mut sections = Vec::new();
+        let global: Vec<Setting> = std::iter::once(Setting::ToolAction(ToolAction::NewGlobal))
+            .chain(
+                self.tools
+                    .iter()
+                    .enumerate()
+                    .filter(|(_, row)| row.scope == ToolScope::Global)
+                    .map(|(index, _)| Setting::Tool(index)),
+            )
+            .collect();
+        sections.push(Section {
+            title: Some(t!("settings-tools-global")),
+            items: global,
+        });
+        let project: Vec<Setting> = std::iter::once(Setting::ToolAction(ToolAction::NewProject))
+            .chain(
+                self.tools
+                    .iter()
+                    .enumerate()
+                    .filter(|(_, row)| row.scope == ToolScope::Project)
+                    .map(|(index, _)| Setting::Tool(index)),
+            )
+            .collect();
+        sections.push(Section {
+            title: Some(t!("settings-tools-project")),
+            items: project,
+        });
+        if !self.tool_problems.is_empty() {
+            sections.push(Section {
+                title: Some(t!("settings-tools-title")),
+                items: (0..self.tool_problems.len())
+                    .map(Setting::ToolProblem)
+                    .collect(),
+            });
+        }
+        sections
+    }
+
+    fn tool_editor_sections(&self) -> Vec<Section> {
+        let fields = vec![
+            Setting::ToolField(ToolField::Name),
+            Setting::ToolField(ToolField::Command),
+            Setting::ToolField(ToolField::Args),
+            Setting::ToolField(ToolField::Cwd),
+            Setting::ToolField(ToolField::Env),
+        ];
+        let actions = vec![
+            Setting::ToolAction(ToolAction::Save),
+            Setting::ToolAction(ToolAction::Cancel),
+            Setting::ToolAction(ToolAction::Copy),
+            Setting::ToolAction(ToolAction::Delete),
+            Setting::ToolAction(ToolAction::ToggleEnabled),
+            Setting::ToolAction(ToolAction::Test),
+            Setting::ToolAction(ToolAction::OpenConfig),
+            Setting::ToolAction(ToolAction::Back),
+        ];
+        let variables = (0..variables::ALL.len())
+            .map(|index| Setting::ToolAction(ToolAction::InsertVariable(index)))
+            .collect();
+        vec![
+            Section {
+                title: None,
+                items: fields,
+            },
+            Section {
+                title: Some(t!("settings-tools-title")),
+                items: actions,
+            },
+            Section {
+                title: Some(t!("settings-tools-variables")),
+                items: variables,
+            },
+        ]
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    #[test]
+    fn tools_page_is_listed_and_maps_settings() {
+        let modules = Modules {
+            git: false,
+            terminal: false,
+            remote: false,
+            lsp: false,
+            plugins: false,
+            debug: false,
+        };
+        assert!(SettingsPage::ALL.contains(&SettingsPage::Tools));
+        assert!(SettingsPage::listed(modules).any(|page| page == SettingsPage::Tools));
+        assert_eq!(SettingsPage::Tools.title(), t!("settings-page-tools"));
+        assert_eq!(
+            SettingsPage::Tools.first(),
+            Setting::ToolAction(ToolAction::NewGlobal)
+        );
+        assert_eq!(Setting::ToolAction(ToolAction::Save).page(), SettingsPage::Tools);
+        assert_eq!(Setting::ToolField(ToolField::Command).page(), SettingsPage::Tools);
+        assert_eq!(Setting::ToolProblem(0).page(), SettingsPage::Tools);
+        assert_eq!(Setting::Tool(0).page(), SettingsPage::Tools);
+    }
+
+    #[test]
+    fn tool_sections_list_rows_problems_and_variables() {
+        let listed = Listed {
+            tools: vec![ToolRowListed {
+                id: "fmt".into(),
+                name: "Format".into(),
+                scope: ToolScope::Global,
+                detail: "jq .".into(),
+                enabled: true,
+                draft: false,
+            }],
+            tool_problems: vec!["bad".into()],
+            ..Listed::default()
+        };
+        let sections = listed.tool_sections();
+        assert!(sections.iter().any(|section| section
+            .items
+            .contains(&Setting::Tool(0))));
+        assert!(sections.iter().any(|section| section
+            .items
+            .contains(&Setting::ToolProblem(0))));
+        let row = &listed.tools[0];
+        assert!(row.label().contains("Format"));
+        assert!(row.label().contains("jq ."));
+    }
+
+    #[test]
+    fn tool_editor_sections_expose_fields_actions_and_variables() {
+        let listed = Listed {
+            tools: vec![ToolRowListed {
+                id: "fmt".into(),
+                name: "Format".into(),
+                scope: ToolScope::Global,
+                detail: String::new(),
+                enabled: true,
+                draft: false,
+            }],
+            tool_page: Some(0),
+            ..Listed::default()
+        };
+        let items: Vec<Setting> = listed
+            .tool_sections()
+            .into_iter()
+            .flat_map(|section| section.items)
+            .collect();
+        assert!(items.contains(&Setting::ToolField(ToolField::Command)));
+        assert!(items.contains(&Setting::ToolAction(ToolAction::Save)));
+        assert!(items.contains(&Setting::ToolAction(ToolAction::OpenConfig)));
+        assert_eq!(variables::ALL.len(), 17);
+        assert!(items.contains(&Setting::ToolAction(ToolAction::InsertVariable(
+            variables::ALL.len() - 1
+        ))));
+    }
+}
```

### Changed documents (17; names only, one row each)

- features/v0.1.0/002-external-tools-settings/code-review.md
- features/v0.1.0/002-external-tools-settings/design.md
- features/v0.1.0/002-external-tools-settings/discovery.md
- features/v0.1.0/002-external-tools-settings/e2e-checklist.md
- features/v0.1.0/002-external-tools-settings/gate-config.json
- features/v0.1.0/002-external-tools-settings/implementation-notes.md
- features/v0.1.0/002-external-tools-settings/review-fast.json
- features/v0.1.0/002-external-tools-settings/review-packet.md
- features/v0.1.0/002-external-tools-settings/review.md
- features/v0.1.0/002-external-tools-settings/rules-policy.json
- features/v0.1.0/002-external-tools-settings/spec.md
- features/v0.1.0/002-external-tools-settings/tasks.json
- features/v0.1.0/002-external-tools-settings/tasks.md
- features/v0.1.0/002-external-tools-settings/test-cases.md
- features/v0.1.0/002-external-tools-settings/verification.json
- features/v0.1.0/002-external-tools-settings/verification.md
- features/v0.1.0/release-contract.md

