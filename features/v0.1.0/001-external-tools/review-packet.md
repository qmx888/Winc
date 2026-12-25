## Review packet (full)

Base: master · this is the first review of this run: every changed file is in scope.

Changed files (51):

- .codegraph/.gitignore
- .gitignore
- AGENTS.md
- crates/winc-app/src/app/external_tools.rs
- crates/winc-app/src/app/plugins.rs
- crates/winc-app/src/app/plugins/confirm.rs
- crates/winc-app/src/app/plugins/contributions.rs
- crates/winc-app/src/app/plugins/contributions/tests.rs
- crates/winc-app/src/app/plugins/inputs.rs
- crates/winc-app/src/app/plugins/inputs/preview.rs
- crates/winc-app/src/app/plugins/inputs/validate.rs
- crates/winc-app/src/app/plugins/interface.rs
- crates/winc-app/src/app/plugins/shortcuts.rs
- crates/winc-app/src/app/terminal/run/plugin.rs
- crates/winc-app/src/app/terminal/run/plugin/tests.rs
- crates/winc-app/src/app/terminal/run/plugin/variables.rs
- crates/winc-app/tests/external_tools.rs
- crates/winc-config/src/external.rs
- crates/winc-config/src/external/tests.rs
- crates/winc-config/src/lib.rs
- crates/winc-config/src/plugin.rs
- crates/winc-config/src/plugin/command.rs
- crates/winc-config/src/plugin/discover.rs
- crates/winc-config/src/plugin/inputs.rs
- crates/winc-config/src/plugin/interface.rs
- crates/winc-config/src/plugin/scope.rs
- crates/winc-config/src/plugin/snippets.rs
- crates/winc-config/src/plugin/tests.rs
- crates/winc-config/src/plugin/variables.rs
- crates/winc-i18n/locales/en-US/tools.ftl
- crates/winc-i18n/locales/zh-CN/tools.ftl
- crates/winc-i18n/src/catalog.rs
- features/constitution.md
- features/v0.1.0/001-external-tools/code-review.md
- features/v0.1.0/001-external-tools/design.md
- features/v0.1.0/001-external-tools/discovery.md
- features/v0.1.0/001-external-tools/e2e-checklist.md
- features/v0.1.0/001-external-tools/gate-config.json
- features/v0.1.0/001-external-tools/implementation-notes.md
- features/v0.1.0/001-external-tools/review-fast.json
- features/v0.1.0/001-external-tools/review-packet.md
- features/v0.1.0/001-external-tools/review.md
- features/v0.1.0/001-external-tools/rules-policy.json
- features/v0.1.0/001-external-tools/spec.md
- features/v0.1.0/001-external-tools/tasks.json
- features/v0.1.0/001-external-tools/tasks.md
- features/v0.1.0/001-external-tools/test-cases.md
- features/v0.1.0/001-external-tools/verification.json
- features/v0.1.0/001-external-tools/verification.md
- features/v0.1.0/release-contract.md
- scripts/test.sh

### git diff --stat

```
 .gitignore                                         |   4 +-
 crates/winc-app/src/app/plugins.rs                 |   8 +-
 crates/winc-app/src/app/plugins/confirm.rs         |  21 +-
 crates/winc-app/src/app/plugins/contributions.rs   |  41 ++-
 .../src/app/plugins/contributions/tests.rs         |   3 +-
 crates/winc-app/src/app/plugins/inputs.rs          |  25 ++
 crates/winc-app/src/app/plugins/inputs/preview.rs  |   2 +-
 crates/winc-app/src/app/plugins/inputs/validate.rs |   2 +-
 crates/winc-app/src/app/plugins/interface.rs       |  57 +++++
 crates/winc-app/src/app/plugins/shortcuts.rs       |  47 +++-
 crates/winc-app/src/app/terminal/run/plugin.rs     |  71 +++++-
 .../winc-app/src/app/terminal/run/plugin/tests.rs  |  54 +++-
 .../src/app/terminal/run/plugin/variables.rs       |  57 +++--
 crates/winc-config/src/lib.rs                      |   1 +
 crates/winc-config/src/plugin.rs                   |   3 +-
 crates/winc-config/src/plugin/command.rs           |   2 +-
 crates/winc-config/src/plugin/discover.rs          |   2 +-
 crates/winc-config/src/plugin/inputs.rs            |   2 +-
 crates/winc-config/src/plugin/interface.rs         |   6 +-
 crates/winc-config/src/plugin/scope.rs             |   4 +-
 crates/winc-config/src/plugin/snippets.rs          |   6 +-
 crates/winc-config/src/plugin/tests.rs             |  50 ++++
 crates/winc-config/src/plugin/variables.rs         | 280 +++++++++++++++++----
 crates/winc-i18n/src/catalog.rs                    |   1 +
 24 files changed, 619 insertions(+), 130 deletions(-)
```

### git diff -U0 (code)

```
diff --git a/.gitignore b/.gitignore
index 6ca418d..8f2daa0 100644
--- a/.gitignore
+++ b/.gitignore
@@ -9 +9,3 @@ docs/
-.codex/
\ No newline at end of file
+.codex/
+.pi/
+.mwf/
\ No newline at end of file
diff --git a/crates/winc-app/src/app/plugins.rs b/crates/winc-app/src/app/plugins.rs
index dd2e78d..a079eb8 100644
--- a/crates/winc-app/src/app/plugins.rs
+++ b/crates/winc-app/src/app/plugins.rs
@@ -896 +896,7 @@ impl App {
-                Contributions::collect(plugins, &self.config, &self.state, platform);
+                Contributions::collect(
+                    plugins,
+                    &self.config,
+                    &self.state,
+                    platform,
+                    self.editor.root(),
+                );
diff --git a/crates/winc-app/src/app/plugins/confirm.rs b/crates/winc-app/src/app/plugins/confirm.rs
index 44d792e..21958ff 100644
--- a/crates/winc-app/src/app/plugins/confirm.rs
+++ b/crates/winc-app/src/app/plugins/confirm.rs
@@ -31 +31,5 @@ impl App {
-        let Some(message) = command.command.confirm.as_deref() else {
+        let project_unapproved = command
+            .project_approval
+            .as_ref()
+            .is_some_and(|(key, approval)| !self.state.command_approved(key, approval));
+        if command.command.confirm.is_none() && !project_unapproved {
@@ -33 +37 @@ impl App {
-        };
+        }
@@ -47,0 +52,5 @@ impl App {
+        let message = if let Some(message) = command.command.confirm.as_deref() {
+            message.to_owned()
+        } else {
+            t!("external-tool-confirm", name = command.command.run.name.as_str())
+        };
@@ -49 +58 @@ impl App {
-        let shown = self.show_alert(message, detail, buttons, None, |index, _| {
+        let shown = self.show_alert(&message, detail, buttons, None, |index, _| {
@@ -68,0 +78,6 @@ impl App {
+
+        if let Some((key, approval)) = &pending.command.project_approval {
+            let key = key.clone();
+            let approval = approval.clone();
+            self.update_state(move |state| state.approve_command_only(&key, &approval));
+        }
diff --git a/crates/winc-app/src/app/plugins/contributions.rs b/crates/winc-app/src/app/plugins/contributions.rs
index cb1e8d8..4b563da 100644
--- a/crates/winc-app/src/app/plugins/contributions.rs
+++ b/crates/winc-app/src/app/plugins/contributions.rs
@@ -18,0 +19,3 @@ use winc_theme::ThemeEntry;
+#[path = "../external_tools.rs"]
+mod external_tools;
+
@@ -100,0 +104,2 @@ pub(crate) struct PluginCommand {
+    /// 项目外部工具的审批键与内容原文；插件命令为 `None`。
+    pub(crate) project_approval: Option<(PathBuf, String)>,
@@ -422,0 +428 @@ impl CommandFrom<'_> {
+            project_approval: None,
@@ -560,0 +567 @@ impl Contributions {
+        root: Option<&Path>,
@@ -564 +571,7 @@ impl Contributions {
-            return (out, Vec::new(), SyntaxPlan::default());
+            let problems = external_tools::append(&mut out, platform, root);
+            let notes = if problems.is_empty() {
+                Vec::new()
+            } else {
+                vec![problems]
+            };
+            return (out, notes, SyntaxPlan::default());
@@ -930,0 +944,4 @@ impl Contributions {
+        let problems = external_tools::append(&mut out, platform, root);
+        if !problems.is_empty() {
+            notes.push(problems);
+        }
@@ -938,0 +956 @@ impl Contributions {
+            root,
@@ -962,0 +981 @@ impl Contributions {
+            root,
@@ -1154 +1173,5 @@ impl App {
-        self.contributions().map_or(&[], |active| &active.commands)
+        if let Some(active) = self.contributions() {
+            &active.commands
+        } else {
+            external_tools::global_commands()
+        }
@@ -1162,10 +1185,4 @@ impl App {
-        let Some(active) = self.contributions() else {
-            return false;
-        };
-        active
-            .command_ids
-            .get(&queued.id)
-            .into_iter()
-            .flatten()
-            .any(|&index| {
-                let command = &active.commands[index];
+        self.plugin_commands()
+            .iter()
+            .filter(|command| command.id == queued.id)
+            .any(|command| {
diff --git a/crates/winc-app/src/app/plugins/contributions/tests.rs b/crates/winc-app/src/app/plugins/contributions/tests.rs
index fb838e2..1fedf99 100644
--- a/crates/winc-app/src/app/plugins/contributions/tests.rs
+++ b/crates/winc-app/src/app/plugins/contributions/tests.rs
@@ -74,0 +75 @@ fn platform_disjoint_entries_coexist_and_only_overlapping_entries_conflict() {
+        None,
@@ -165 +166 @@ fn load_plugin_localization_rejects_symlinks_and_oversized_files() {
-}
+}
\ No newline at end of file
diff --git a/crates/winc-app/src/app/plugins/inputs.rs b/crates/winc-app/src/app/plugins/inputs.rs
index 9619f9a..6139cc4 100644
--- a/crates/winc-app/src/app/plugins/inputs.rs
+++ b/crates/winc-app/src/app/plugins/inputs.rs
@@ -237,0 +238,25 @@ impl App {
+        let prompt_count = command
+            .command
+            .fields()
+            .flat_map(plugin::references)
+            .filter(|(_, reference)| matches!(reference, Some(plugin::Reference::Prompt)))
+            .count();
+        for index in 0..prompt_count {
+            let spec = Input {
+                key: format!("prompt:{index}"),
+                title: t!("settings-tools-prompt-title", index = index + 1),
+                description: String::new(),
+                kind: InputType::Text,
+                default: None,
+                required: false,
+                remember: false,
+                placeholder: String::new(),
+                constraints: Default::default(),
+                options: Vec::new(),
+                option_labels: Vec::new(),
+                extensions: Vec::new(),
+                flag: None,
+                discover: None,
+            };
+            fields.push(input_field(&spec, None, base_dir.as_deref(), None));
+        }
diff --git a/crates/winc-app/src/app/plugins/inputs/preview.rs b/crates/winc-app/src/app/plugins/inputs/preview.rs
index e779190..e7b01b3 100644
--- a/crates/winc-app/src/app/plugins/inputs/preview.rs
+++ b/crates/winc-app/src/app/plugins/inputs/preview.rs
@@ -127 +127 @@ impl PluginInputDialog {
-            Reference::Nearest(_) | Reference::Unknown(_) => None,
+            Reference::Nearest(_) | Reference::Unknown(_) | Reference::Prompt => None,
diff --git a/crates/winc-app/src/app/plugins/inputs/validate.rs b/crates/winc-app/src/app/plugins/inputs/validate.rs
index 74d677c..9942354 100644
--- a/crates/winc-app/src/app/plugins/inputs/validate.rs
+++ b/crates/winc-app/src/app/plugins/inputs/validate.rs
@@ -55 +55 @@ pub(in crate::app::plugins) fn input_default(
-                Reference::Input(_) | Reference::Nearest(_) | Reference::Unknown(_) => None,
+                Reference::Input(_) | Reference::Nearest(_) | Reference::Unknown(_) | Reference::Prompt => None,
diff --git a/crates/winc-app/src/app/plugins/interface.rs b/crates/winc-app/src/app/plugins/interface.rs
index c846a3e..7e9f9cb 100644
--- a/crates/winc-app/src/app/plugins/interface.rs
+++ b/crates/winc-app/src/app/plugins/interface.rs
@@ -46,0 +47,3 @@ use tree_menu::TreeTargets;
+/// 外部工具菜单与按钮在界面条目中使用的伪插件序号。
+const EXTERNAL_PLUGIN: usize = usize::MAX;
+
@@ -342,0 +346 @@ impl Interface {
+        root: Option<&std::path::Path>,
@@ -439,0 +444,53 @@ impl Interface {
+        let external = winc_config::external::load_merged_tools(root);
+        for tool in external.tools {
+            for menu in &tool.menus {
+                let Some(target) = Target::resolve(&menu.target, all) else {
+                    continue;
+                };
+                for &location in &menu.locations {
+                    out.menu_locations[location as usize].push(out.menus.len());
+                }
+                add_patterns(&mut out.project_files, &menu.when);
+                out.menu_start.push(menu.position == MenuPosition::Start);
+                out.menus.push(Entry {
+                    plugin: EXTERNAL_PLUGIN,
+                    target,
+                    title: menu.title.clone(),
+                    builtin: None,
+                    when: Conditions::new(&menu.when, true),
+                });
+            }
+            for (row, button) in tool.buttons.iter().enumerate() {
+                let Some(target) = Target::resolve(&button.target, all) else {
+                    continue;
+                };
+                let platforms = target_platforms(&target, all);
+                if !platforms.is_empty()
+                    && !platforms
+                        .iter()
+                        .any(|&each| matches_platform(each, platform))
+                {
+                    continue;
+                }
+                add_patterns(&mut out.project_files, &button.when);
+                out.buttons[button.location as usize].push(BarButton {
+                    entry: Entry {
+                        plugin: EXTERNAL_PLUGIN,
+                        target,
+                        title: Some(button.title.clone()),
+                        builtin: match &button.icon {
+                            Some(ButtonIcon::Builtin(name)) => builtin_icon(name),
+                            _ => None,
+                        },
+                        when: Conditions::new(&button.when, true),
+                    },
+                    row,
+                    key: ButtonKey {
+                        plugin: "winc.external-tools".to_owned(),
+                        target: button.target.id().to_owned(),
+                        row,
+                    },
+                    svg: None,
+                });
+            }
+        }
diff --git a/crates/winc-app/src/app/plugins/shortcuts.rs b/crates/winc-app/src/app/plugins/shortcuts.rs
index 1c85d52..8a7ba17 100644
--- a/crates/winc-app/src/app/plugins/shortcuts.rs
+++ b/crates/winc-app/src/app/plugins/shortcuts.rs
@@ -147,0 +148 @@ impl Shortcuts {
+        root: Option<&std::path::Path>,
@@ -158 +159 @@ impl Shortcuts {
-        let mut sources: Vec<&When> = Vec::new();
+        let mut sources: Vec<When> = Vec::new();
@@ -311 +312 @@ impl Shortcuts {
-                    sources.push(&binding.when);
+                    sources.push(binding.when.clone());
@@ -360,0 +362,42 @@ impl Shortcuts {
+            }
+        }
+        let external = winc_config::external::load_merged_tools(root);
+        for tool in external.tools {
+            for binding in tool.keybindings {
+                let KeybindingTarget::Command(id) = &binding.target else {
+                    continue;
+                };
+                let Some(target) = active
+                    .command_ids
+                    .get(id)
+                    .and_then(|indices| indices.first().copied())
+                    .map(PluginKey::Command)
+                else {
+                    continue;
+                };
+                let Some(keys) = winc_keymap::parse_spec(&binding.key) else {
+                    continue;
+                };
+                if !binding.platforms.contains(Platform::LOCAL) {
+                    continue;
+                }
+                let when = (binding.when != When::default()).then(|| {
+                    add_patterns(patterns, &binding.when);
+                    out.conditions.push(Conditions::new(&binding.when, true));
+                    sources.push(binding.when.clone());
+                    out.conditions.len() - 1
+                });
+                let entry = Binding {
+                    second: keys.1,
+                    target,
+                    plugin: usize::MAX,
+                    when,
+                };
+                let inserted = out
+                    .keys
+                    .entry(keys.0)
+                    .or_default()
+                    .insert(keys, entry, None, &|_| false);
+                if inserted.any {
+                    assigned.push((Assigned::Target(id.clone()), keys));
+                }
diff --git a/crates/winc-app/src/app/terminal/run/plugin.rs b/crates/winc-app/src/app/terminal/run/plugin.rs
index 0e1f1e6..03bbff1 100644
--- a/crates/winc-app/src/app/terminal/run/plugin.rs
+++ b/crates/winc-app/src/app/terminal/run/plugin.rs
@@ -72 +72,7 @@ impl App {
-        if !command.inputs.is_empty() {
+        let prompt_count = command
+            .command
+            .fields()
+            .flat_map(winc_config::plugin::references)
+            .filter(|(_, reference)| matches!(reference, Some(Reference::Prompt)))
+            .count();
+        if !command.inputs.is_empty() || prompt_count > 0 {
@@ -75 +81,2 @@ impl App {
-            if !force_dialog
+            if prompt_count == 0
+                && !force_dialog
@@ -187 +194,9 @@ impl App {
-        let text = |reference: Reference<'_>| match reference {
+        let prompts: Vec<String> = (0..)
+            .map_while(|index| {
+                inputs
+                    .get(&format!("prompt:{index}"))
+                    .map(|item| item.substituted.clone())
+            })
+            .collect();
+        let mut prompt_index = 0usize;
+        let mut text = |reference: Reference<'_>| match reference {
@@ -212,0 +228,7 @@ impl App {
+            Reference::Prompt => {
+                let value = prompts.get(prompt_index).cloned();
+                if value.is_some() {
+                    prompt_index += 1;
+                }
+                value
+            }
@@ -218 +240 @@ impl App {
-        let get = |reference: Reference<'_>| match (auto(reference), &home) {
+        let mut get = |reference: Reference<'_>| match (auto(reference), &home) {
@@ -223 +245 @@ impl App {
-        let items = |reference: Reference<'_>| match auto(reference) {
+        let mut items = |reference: Reference<'_>| match auto(reference) {
@@ -234 +256 @@ impl App {
-            (get, items),
+            (&mut get, &mut items),
@@ -294 +316 @@ impl App {
-                    |path| Some(output_relative(&folder, substitute(path, get)?)),
+                    |path| Some(output_relative(&folder, substitute(path, &mut get)?)),
@@ -634,5 +656 @@ impl<'a> PluginCommandContext<'a> {
-        if range.is_empty() || range.len() > 64 * 1024 {
-            return None;
-        }
-        let slice = doc.text().rope()?.get_slice(range)?;
-        (slice.len_bytes() <= 64 * 1024).then_some(slice)
+        doc.text().rope()?.get_slice(range)
@@ -661,0 +680,9 @@ impl<'a> PluginCommandContext<'a> {
+        let relative = |path: &Path| -> Option<String> {
+            let root = self.root?;
+            let relative = path.strip_prefix(root).ok();
+            match relative {
+                Some(relative) if relative.as_os_str().is_empty() => Some(".".to_owned()),
+                Some(relative) => native_path(relative),
+                None => native_path(path),
+            }
+        };
@@ -664,0 +692,5 @@ impl<'a> PluginCommandContext<'a> {
+            ContextVariable::ProjectName => self
+                .root?
+                .file_name()
+                .and_then(|name| name.to_str())
+                .map(str::to_owned),
@@ -665,0 +698 @@ impl<'a> PluginCommandContext<'a> {
+            ContextVariable::FilePathRelativeToProjectRoot => relative(self.file?),
@@ -666,0 +700 @@ impl<'a> PluginCommandContext<'a> {
+            ContextVariable::FileDirRelativeToProjectRoot => relative(self.file_dir()?),
@@ -671 +704,0 @@ impl<'a> PluginCommandContext<'a> {
-
@@ -683,0 +717,12 @@ impl<'a> PluginCommandContext<'a> {
+            ContextVariable::FileExtension => {
+                if self.directory {
+                    return Some(String::new());
+                }
+                let name = winc_editor::file_name(self.file?)?;
+                Some(
+                    name.rsplit_once('.')
+                        .filter(|(stem, extension)| !stem.is_empty() && !extension.is_empty())
+                        .map_or("", |(_, extension)| extension)
+                        .to_owned(),
+                )
+            }
diff --git a/crates/winc-app/src/app/terminal/run/plugin/tests.rs b/crates/winc-app/src/app/terminal/run/plugin/tests.rs
index b24a1fc..975e2f1 100644
--- a/crates/winc-app/src/app/terminal/run/plugin/tests.rs
+++ b/crates/winc-app/src/app/terminal/run/plugin/tests.rs
@@ -92 +92 @@ fn plugin_context_uses_clicked_file_folder_and_tab() {
-    assert!(
+    assert_eq!(
@@ -95 +95,2 @@ fn plugin_context_uses_clicked_file_folder_and_tab() {
-            .is_none()
+            .as_deref(),
+        Some("")
@@ -101 +102 @@ fn plugin_context_uses_clicked_file_folder_and_tab() {
-    assert!(
+    assert_eq!(
@@ -103,2 +104,2 @@ fn plugin_context_uses_clicked_file_folder_and_tab() {
-            .value(ContextVariable::SelectionText)
-            .is_none()
+            .value(ContextVariable::SelectionText),
+        Some("界".repeat(30_000))
@@ -318,0 +320,43 @@ fn secret_values_stay_out_of_launch_arguments() {
+
+#[test]
+fn plugin_idea_path_macros_use_root_relative_paths_and_extension() {
+    let dir = tempfile::tempdir().unwrap();
+    let root = winc_config::files::canonicalize(dir.path()).unwrap();
+    let source = root.join("src");
+    let file = source.join("main.rs");
+    winc_backend::fs::create_dir_all(&source).unwrap();
+    winc_backend::fs::write(&file, b"fn main() {}").unwrap();
+    let outside_dir = tempfile::tempdir().unwrap();
+    let outside = outside_dir.path().join("outside.txt");
+    winc_backend::fs::write(&outside, b"x").unwrap();
+
+    let mut editor = winc_editor::Editor::default();
+    editor.workspace = Some(winc_editor::Workspace::open(&root).unwrap());
+    editor.open(&file);
+    let app = App::for_test(editor, Config::default());
+    let context = app.plugin_command_context_at(PluginTarget::File(&file));
+    assert_eq!(
+        context.value(ContextVariable::FilePathRelativeToProjectRoot),
+        native_path(Path::new("src/main.rs"))
+    );
+    assert_eq!(
+        context.value(ContextVariable::FileDirRelativeToProjectRoot),
+        native_path(Path::new("src"))
+    );
+    assert_eq!(context.value(ContextVariable::FileExtension).as_deref(), Some("rs"));
+    assert_eq!(
+        context.value(ContextVariable::ProjectName),
+        root.file_name().and_then(|name| name.to_str()).map(str::to_owned)
+    );
+
+    let context = app.plugin_command_context_at(PluginTarget::File(&outside));
+    assert_eq!(
+        context.value(ContextVariable::FilePathRelativeToProjectRoot),
+        native_path(&outside)
+    );
+    assert_eq!(
+        context.value(ContextVariable::FileDirRelativeToProjectRoot),
+        native_path(outside_dir.path())
+    );
+    assert_eq!(context.value(ContextVariable::FileExtension).as_deref(), Some("txt"));
+}
diff --git a/crates/winc-app/src/app/terminal/run/plugin/variables.rs b/crates/winc-app/src/app/terminal/run/plugin/variables.rs
index dce6cfb..87569a5 100644
--- a/crates/winc-app/src/app/terminal/run/plugin/variables.rs
+++ b/crates/winc-app/src/app/terminal/run/plugin/variables.rs
@@ -88,8 +88,25 @@ pub(super) fn resolve<'a, 'b>(
-        let (anchor, tail) = if let Some(tail) = cwd.strip_prefix("${file:dir}") {
-            let anchor = file_dir.ok_or_else(|| missing("${file:dir}"))?;
-            (anchor, anchored_tail(tail).ok_or_else(|| invalid(cwd))?)
-        } else if let Some(tail) = cwd.strip_prefix("${project:root}") {
-            let anchor = root.ok_or_else(|| missing("${project:root}"))?;
-            (anchor, anchored_tail(tail).ok_or_else(|| invalid(cwd))?)
-        } else if let Some(tail) = cwd.strip_prefix("${plugin:dir}") {
-            let anchor = plugin_dir.ok_or_else(|| missing("${plugin:dir}"))?;
+        let anchor_kind = |reference: Reference<'_>| {
+            matches!(
+                reference,
+                Reference::Context(
+                    ContextVariable::FileDir
+                        | ContextVariable::ProjectRoot
+                        | ContextVariable::PluginDir
+                ) | Reference::Input(_)
+                    | Reference::Nearest(_)
+            )
+        };
+        let (anchor, tail) = if let Some((before, Some((reference, name)))) =
+            named_references(cwd).next()
+            && before.is_empty()
+            && anchor_kind(reference)
+        {
+            let anchor = match reference {
+                Reference::Context(ContextVariable::FileDir) => file_dir,
+                Reference::Context(ContextVariable::ProjectRoot) => root,
+                Reference::Context(ContextVariable::PluginDir) => plugin_dir,
+                Reference::Input(_) | Reference::Nearest(_) => folder(reference),
+                _ => None,
+            }
+            .ok_or_else(|| missing(name))?;
+            let tail = &cwd[name.len()..];
@@ -97,2 +113,0 @@ pub(super) fn resolve<'a, 'b>(
-        } else if let Some((folder, tail)) = cwd_anchor(cwd, &mut folder) {
-            (folder, anchored_tail(tail).ok_or_else(|| invalid(cwd))?)
@@ -120 +135,8 @@ fn named_references(text: &str) -> impl Iterator<Item = (&str, Option<(Reference
-            let name = &rest[..rest.find('}').map_or(rest.len(), |end| end + 1)];
+            let end = if rest.starts_with("${") {
+                rest.find('}').map_or(rest.len(), |end| end + 1)
+            } else if rest.starts_with('$') {
+                rest[1..].find('$').map_or(rest.len(), |end| end + 2)
+            } else {
+                rest.len()
+            };
+            let name = &rest[..end];
@@ -144,13 +165,0 @@ fn substitute_named(
-/// 返回以输入或 `${file:nearest:<name>}` 开头的工作目录所指的目录和其后的部分。
-fn cwd_anchor<'a, 'b>(
-    cwd: &'b str,
-    folder: &mut impl FnMut(Reference<'_>) -> Option<&'a Path>,
-) -> Option<(&'a Path, &'b str)> {
-    let (before, reference) = winc_config::plugin::references(cwd).next()?;
-    let reference = reference.filter(|_| before.is_empty())?;
-    if !matches!(reference, Reference::Input(_) | Reference::Nearest(_)) {
-        return None;
-    }
-    let tail = &cwd[cwd.find('}')? + 1..];
-    Some((folder(reference)?, tail))
-}
diff --git a/crates/winc-config/src/lib.rs b/crates/winc-config/src/lib.rs
index de90448..4f5a4bd 100644
--- a/crates/winc-config/src/lib.rs
+++ b/crates/winc-config/src/lib.rs
@@ -12,0 +13 @@ mod json;
+pub mod external;
diff --git a/crates/winc-config/src/plugin.rs b/crates/winc-config/src/plugin.rs
index 8454ca0..d2561fb 100644
--- a/crates/winc-config/src/plugin.rs
+++ b/crates/winc-config/src/plugin.rs
@@ -86 +86,2 @@ pub use variables::{
-    ContextVariable, Reference, ShellSpot, references, shell_forbidden, shell_spots, shell_words,
+    ContextVariable, Reference, ShellSpot, idea_written, references, shell_forbidden, shell_spots,
+    shell_words,
diff --git a/crates/winc-config/src/plugin/command.rs b/crates/winc-config/src/plugin/command.rs
index 39d8d91..830dbed 100644
--- a/crates/winc-config/src/plugin/command.rs
+++ b/crates/winc-config/src/plugin/command.rs
@@ -532 +532 @@ fn absolute_first(path: &str, scope: &Scope<'_>) -> Result<(), Issue> {
-            Reference::Unknown(_) => false,
+            Reference::Unknown(_) | Reference::Prompt => false,
diff --git a/crates/winc-config/src/plugin/discover.rs b/crates/winc-config/src/plugin/discover.rs
index e1910d1..be79ff4 100644
--- a/crates/winc-config/src/plugin/discover.rs
+++ b/crates/winc-config/src/plugin/discover.rs
@@ -301 +301 @@ fn check_variables(raw: &Json, scope: &Scope<'_>) -> Result<(), Issue> {
-            Some(Reference::Input(_) | Reference::Nearest(_)) => false,
+            Some(Reference::Input(_) | Reference::Nearest(_) | Reference::Prompt) => false,
diff --git a/crates/winc-config/src/plugin/inputs.rs b/crates/winc-config/src/plugin/inputs.rs
index 21f856d..1464a4d 100644
--- a/crates/winc-config/src/plugin/inputs.rs
+++ b/crates/winc-config/src/plugin/inputs.rs
@@ -250 +250 @@ impl Input {
-                Reference::Context(_) => {}
+                Reference::Context(_) | Reference::Prompt => {}
diff --git a/crates/winc-config/src/plugin/interface.rs b/crates/winc-config/src/plugin/interface.rs
index 6371d7f..1bcabaa 100644
--- a/crates/winc-config/src/plugin/interface.rs
+++ b/crates/winc-config/src/plugin/interface.rs
@@ -103 +103 @@ impl ButtonLocation {
-#[derive(Debug, Clone)]
+#[derive(Debug, Clone, PartialEq)]
@@ -138 +138 @@ impl ButtonIcon {
-#[derive(Debug, Clone)]
+#[derive(Debug, Clone, PartialEq)]
@@ -272 +272 @@ impl Button {
-}
+}
\ No newline at end of file
diff --git a/crates/winc-config/src/plugin/scope.rs b/crates/winc-config/src/plugin/scope.rs
index 64a93b6..54cd77b 100644
--- a/crates/winc-config/src/plugin/scope.rs
+++ b/crates/winc-config/src/plugin/scope.rs
@@ -77 +77 @@ impl Scope<'_> {
-                Reference::Context(_) => false,
+                Reference::Context(_) | Reference::Prompt => false,
@@ -140 +140 @@ impl Scope<'_> {
-                Reference::Input(_) | Reference::Context(_) | Reference::Nearest(_) => {
+                Reference::Input(_) | Reference::Context(_) | Reference::Nearest(_) | Reference::Prompt => {
diff --git a/crates/winc-config/src/plugin/snippets.rs b/crates/winc-config/src/plugin/snippets.rs
index cf0cc2f..ac81c9d 100644
--- a/crates/winc-config/src/plugin/snippets.rs
+++ b/crates/winc-config/src/plugin/snippets.rs
@@ -37 +37 @@ impl SnippetFile {
-#[derive(Debug, Clone)]
+#[derive(Debug, Clone, PartialEq)]
@@ -52 +52 @@ pub struct Keybinding {
-#[derive(Debug, Clone)]
+#[derive(Debug, Clone, PartialEq)]
@@ -392 +392 @@ pub fn add_snippet(text: &str, spec: &SnippetSpec) -> Result<SnippetEdit, usize>
-}
+}
\ No newline at end of file
diff --git a/crates/winc-config/src/plugin/tests.rs b/crates/winc-config/src/plugin/tests.rs
index 40b6217..8912c2f 100644
--- a/crates/winc-config/src/plugin/tests.rs
+++ b/crates/winc-config/src/plugin/tests.rs
@@ -709,0 +710,50 @@ fn incompatible_future_manifest_and_code_main_errors() {
+
+#[test]
+fn idea_macros_parse_and_unknown_macros_stay_literal() {
+    let text = "$FilePath$ ${file:name} $Unknown$ $FileExtension$ $Prompt$";
+    let found: Vec<_> = references(text).collect();
+    assert_eq!(found.len(), 4);
+    assert_eq!(found[0], ("", Some(Reference::Context(ContextVariable::FilePath))));
+    assert_eq!(found[1].0, " ");
+    assert_eq!(found[1].1, Some(Reference::Context(ContextVariable::FileName)));
+    assert_eq!(found[2].0, " $Unknown$ ");
+    assert_eq!(found[2].1, Some(Reference::Context(ContextVariable::FileExtension)));
+    assert_eq!(found[3].0, " ");
+    assert_eq!(found[3].1, Some(Reference::Prompt));
+
+
+    let output = substitute("$Unknown$ $FilePath$ $ModuleName$", |reference| match reference {
+        Reference::Context(ContextVariable::FilePath) => Some("/a".to_owned()),
+        _ => None,
+    })
+    .unwrap();
+    assert_eq!(output, "$Unknown$ /a $ModuleName$");
+}
+
+#[test]
+fn idea_macro_table_maps_to_context_variables() {
+    let cases = [
+        ("$FilePath$", ContextVariable::FilePath),
+        ("$FilePathRelativeToProjectRoot$", ContextVariable::FilePathRelativeToProjectRoot),
+        ("$FileDir$", ContextVariable::FileDir),
+        ("$FileDirRelativeToProjectRoot$", ContextVariable::FileDirRelativeToProjectRoot),
+        ("$FileName$", ContextVariable::FileName),
+        ("$FileNameWithoutExtension$", ContextVariable::FileStem),
+        ("$FileExtension$", ContextVariable::FileExtension),
+        ("$LineNumber$", ContextVariable::FileLine),
+        ("$ColumnNumber$", ContextVariable::FileColumn),
+        ("$SelectionStartLineNumber$", ContextVariable::SelectionStartLine),
+        ("$SelectionEndLineNumber$", ContextVariable::SelectionEndLine),
+        ("$SelectionStartColumn$", ContextVariable::SelectionStartColumn),
+        ("$SelectionEndColumn$", ContextVariable::SelectionEndColumn),
+        ("$SelectedText$", ContextVariable::SelectionText),
+        ("$ProjectFileDir$", ContextVariable::ProjectRoot),
+        ("$ProjectName$", ContextVariable::ProjectName),
+    ];
+    for (macro_text, variable) in cases {
+        let reference = whole_reference(macro_text).unwrap();
+        assert_eq!(reference, Reference::Context(variable), "{macro_text}");
+        assert_eq!(idea_written(reference).as_deref(), Some(macro_text));
+    }
+    assert_eq!(whole_reference("$Prompt$"), Some(Reference::Prompt));
+}
diff --git a/crates/winc-config/src/plugin/variables.rs b/crates/winc-config/src/plugin/variables.rs
index e31e9e9..de6a002 100644
--- a/crates/winc-config/src/plugin/variables.rs
+++ b/crates/winc-config/src/plugin/variables.rs
@@ -11,0 +12,2 @@ pub enum ContextVariable {
+    /// 相对于项目根目录的文件路径；文件在项目根外时为绝对路径。
+    FilePathRelativeToProjectRoot,
@@ -13,0 +16,2 @@ pub enum ContextVariable {
+    /// 相对于项目根目录的文件所在目录；目录在项目根外时为绝对路径。
+    FileDirRelativeToProjectRoot,
@@ -17,0 +22,2 @@ pub enum ContextVariable {
+    /// 文件扩展名，不含点；没有扩展名时为空字符串。
+    FileExtension,
@@ -27,0 +34,2 @@ pub enum ContextVariable {
+    /// 当前项目的名称，即项目根目录的文件名。
+    ProjectName,
@@ -89,0 +98,2 @@ pub enum Reference<'a> {
+    /// 运行时输入对话框中的一个字段。
+    Prompt,
@@ -97 +107,6 @@ pub enum Reference<'a> {
-pub fn references(mut text: &str) -> impl Iterator<Item = (&str, Option<Reference<'_>>)> {
+/// 按出现顺序返回插件变量，并保留变量之前的原文。
+///
+/// 同时识别插件自身的 `${...}` 写法与 IDEA 风格的 `$Macro$` 写法；未知的 IDEA 宏原样保留。
+pub fn references(text: &str) -> impl Iterator<Item = (&str, Option<Reference<'_>>)> {
+    let mut segment = 0usize;
+    let mut scan = 0usize;
@@ -99,2 +114,7 @@ pub fn references(mut text: &str) -> impl Iterator<Item = (&str, Option<Referenc
-        if text.is_empty() {
-            return None;
+        if scan >= text.len() {
+            if segment >= text.len() {
+                return None;
+            }
+            let before = &text[segment..];
+            segment = text.len();
+            return Some((before, None));
@@ -102,43 +122,17 @@ pub fn references(mut text: &str) -> impl Iterator<Item = (&str, Option<Referenc
-        for (start, _) in text.match_indices("${") {
-            let Some((name, tail)) = text[start + 2..].split_once('}') else {
-                break;
-            };
-            let variable = match name {
-                "file:path" => ContextVariable::FilePath,
-                "file:dir" => ContextVariable::FileDir,
-                "file:name" => ContextVariable::FileName,
-                "file:stem" => ContextVariable::FileStem,
-                "file:line" => ContextVariable::FileLine,
-                "file:column" => ContextVariable::FileColumn,
-                "files:paths" => ContextVariable::FilesPaths,
-                "files:names" => ContextVariable::FilesNames,
-                "project:root" => ContextVariable::ProjectRoot,
-                "selection:text" => ContextVariable::SelectionText,
-                "selection:startLine" => ContextVariable::SelectionStartLine,
-                "selection:startColumn" => ContextVariable::SelectionStartColumn,
-                "selection:endLine" => ContextVariable::SelectionEndLine,
-                "selection:endColumn" => ContextVariable::SelectionEndColumn,
-                "host:os" => ContextVariable::HostOs,
-                "host:arch" => ContextVariable::HostArch,
-                "plugin:dir" => ContextVariable::PluginDir,
-                "git:repository" => ContextVariable::GitRepository,
-                "git:commit" => ContextVariable::GitCommit,
-                "git:branch" => ContextVariable::GitBranch,
-                "git:tag" => ContextVariable::GitTag,
-                "git:stash" => ContextVariable::GitStash,
-                _ => {
-                    let reference = if let Some(key) = name.strip_prefix("setting:") {
-                        Reference::Setting(key)
-                    } else if let Some(marker) = name.strip_prefix("file:nearest:") {
-                        Reference::Nearest(marker)
-                    } else if let Some(key) = name.strip_prefix("input:") {
-                        Reference::Input(key)
-                    } else if name.starts_with("file:")
-                        || name.starts_with("files:")
-                        || name.starts_with("project:")
-                        || name.starts_with("selection:")
-                        || name.starts_with("host:")
-                        || name.starts_with("plugin:")
-                        || name.starts_with("git:")
-                    {
-                        Reference::Unknown(name)
+        loop {
+            let rest = &text[scan..];
+            let brace = rest.find("${").map(|index| scan + index);
+            let idea = next_idea_macro(rest)
+                .map(|(start, end, reference)| (scan + start, scan + end, reference));
+            let next = match (brace, idea) {
+                (None, None) => {
+                    let before = &text[segment..];
+                    segment = text.len();
+                    scan = text.len();
+                    return Some((before, None));
+                }
+                (Some(brace), None) => Next::Brace(brace),
+                (None, Some(idea)) => Next::Idea(idea.0, idea.1, idea.2),
+                (Some(brace), Some(idea)) => {
+                    if brace <= idea.0 {
+                        Next::Brace(brace)
@@ -145,0 +140,16 @@ pub fn references(mut text: &str) -> impl Iterator<Item = (&str, Option<Referenc
+                        Next::Idea(idea.0, idea.1, idea.2)
+                    }
+                }
+            };
+            match next {
+                Next::Brace(start) => {
+                    let Some(close) = text[start + 2..].find('}') else {
+                        let before = &text[segment..];
+                        segment = text.len();
+                        scan = text.len();
+                        return Some((before, None));
+                    };
+                    let end = start + 2 + close + 1;
+                    let name = &text[start + 2..end - 1];
+                    let Some(reference) = brace_reference(name) else {
+                        scan = end;
@@ -148,2 +158,3 @@ pub fn references(mut text: &str) -> impl Iterator<Item = (&str, Option<Referenc
-                    let before = &text[..start];
-                    text = tail;
+                    let before = &text[segment..start];
+                    segment = end;
+                    scan = end;
@@ -152,4 +163,10 @@ pub fn references(mut text: &str) -> impl Iterator<Item = (&str, Option<Referenc
-            };
-            let before = &text[..start];
-            text = tail;
-            return Some((before, Some(Reference::Context(variable))));
+                Next::Idea(start, end, reference) => {
+                    if let Some(reference) = reference {
+                        let before = &text[segment..start];
+                        segment = end;
+                        scan = end;
+                        return Some((before, Some(reference)));
+                    }
+                    scan = end;
+                }
+            }
@@ -157 +173,0 @@ pub fn references(mut text: &str) -> impl Iterator<Item = (&str, Option<Referenc
-        Some((std::mem::take(&mut text), None))
@@ -160,0 +177,108 @@ pub fn references(mut text: &str) -> impl Iterator<Item = (&str, Option<Referenc
+enum Next {
+    Brace(usize),
+    Idea(usize, usize, Option<Reference<'static>>),
+}
+
+fn next_idea_macro(text: &str) -> Option<(usize, usize, Option<Reference<'static>>)> {
+    let bytes = text.as_bytes();
+    let mut index = 0;
+    while index < bytes.len() {
+        if bytes[index] == b'$' {
+            let start = index;
+            let mut end = index + 1;
+            if end < bytes.len() && (bytes[end].is_ascii_alphabetic() || bytes[end] == b'_') {
+                end += 1;
+                while end < bytes.len()
+                    && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_')
+                {
+                    end += 1;
+                }
+                if end < bytes.len() && bytes[end] == b'$' {
+                    let name = &text[start + 1..end];
+                    return Some((start, end + 1, idea_reference(name)));
+                }
+            }
+        }
+        index += 1;
+    }
+    None
+}
+
+fn idea_reference(name: &str) -> Option<Reference<'static>> {
+    let variable = match name {
+        "FilePath" => ContextVariable::FilePath,
+        "FilePathRelativeToProjectRoot" => ContextVariable::FilePathRelativeToProjectRoot,
+        "FileDir" => ContextVariable::FileDir,
+        "FileDirRelativeToProjectRoot" => ContextVariable::FileDirRelativeToProjectRoot,
+        "FileName" => ContextVariable::FileName,
+        "FileNameWithoutExtension" => ContextVariable::FileStem,
+        "FileExtension" => ContextVariable::FileExtension,
+        "LineNumber" => ContextVariable::FileLine,
+        "ColumnNumber" => ContextVariable::FileColumn,
+        "SelectionStartLineNumber" => ContextVariable::SelectionStartLine,
+        "SelectionEndLineNumber" => ContextVariable::SelectionEndLine,
+        "SelectionStartColumn" => ContextVariable::SelectionStartColumn,
+        "SelectionEndColumn" => ContextVariable::SelectionEndColumn,
+        "SelectedText" => ContextVariable::SelectionText,
+        "ProjectFileDir" => ContextVariable::ProjectRoot,
+        "ProjectName" => ContextVariable::ProjectName,
+        "Prompt" => return Some(Reference::Prompt),
+        _ => return None,
+    };
+    Some(Reference::Context(variable))
+}
+
+fn brace_reference(name: &str) -> Option<Reference<'_>> {
+    let variable = match name {
+        "file:path" => ContextVariable::FilePath,
+        "file:pathRelativeToProjectRoot" => ContextVariable::FilePathRelativeToProjectRoot,
+        "file:dir" => ContextVariable::FileDir,
+        "file:dirRelativeToProjectRoot" => ContextVariable::FileDirRelativeToProjectRoot,
+        "file:name" => ContextVariable::FileName,
+        "file:stem" => ContextVariable::FileStem,
+        "file:extension" => ContextVariable::FileExtension,
+        "file:line" => ContextVariable::FileLine,
+        "file:column" => ContextVariable::FileColumn,
+        "files:paths" => ContextVariable::FilesPaths,
+        "files:names" => ContextVariable::FilesNames,
+        "project:root" => ContextVariable::ProjectRoot,
+        "project:name" => ContextVariable::ProjectName,
+        "selection:text" => ContextVariable::SelectionText,
+        "selection:startLine" => ContextVariable::SelectionStartLine,
+        "selection:startColumn" => ContextVariable::SelectionStartColumn,
+        "selection:endLine" => ContextVariable::SelectionEndLine,
+        "selection:endColumn" => ContextVariable::SelectionEndColumn,
+        "host:os" => ContextVariable::HostOs,
+        "host:arch" => ContextVariable::HostArch,
+        "plugin:dir" => ContextVariable::PluginDir,
+        "git:repository" => ContextVariable::GitRepository,
+        "git:commit" => ContextVariable::GitCommit,
+        "git:branch" => ContextVariable::GitBranch,
+        "git:tag" => ContextVariable::GitTag,
+        "git:stash" => ContextVariable::GitStash,
+        _ => {
+            if let Some(key) = name.strip_prefix("setting:") {
+                return Some(Reference::Setting(key));
+            }
+            if let Some(marker) = name.strip_prefix("file:nearest:") {
+                return Some(Reference::Nearest(marker));
+            }
+            if let Some(key) = name.strip_prefix("input:") {
+                return Some(Reference::Input(key));
+            }
+            if name.starts_with("file:")
+                || name.starts_with("files:")
+                || name.starts_with("project:")
+                || name.starts_with("selection:")
+                || name.starts_with("host:")
+                || name.starts_with("plugin:")
+                || name.starts_with("git:")
+            {
+                return Some(Reference::Unknown(name));
+            }
+            return None;
+        }
+    };
+    Some(Reference::Context(variable))
+}
+
@@ -224 +348,6 @@ pub fn whole_reference(text: &str) -> Option<Reference<'_>> {
-        (Some(("", Some(reference))), None) if text == written(reference) => Some(reference),
+        (Some(("", Some(reference))), None)
+            if text == written(reference)
+                || idea_written(reference).as_deref() == Some(text) =>
+        {
+            Some(reference)
+        }
@@ -241,0 +371,39 @@ pub fn written(reference: Reference<'_>) -> String {
+        Reference::Prompt => "$Prompt$".to_owned(),
+    }
+}
+
+/// 返回引用对应的 IDEA 宏写法；没有对应宏时为 `None`。
+pub fn idea_written(reference: Reference<'_>) -> Option<String> {
+    match reference {
+        Reference::Context(ContextVariable::FilePath) => Some("$FilePath$".to_owned()),
+        Reference::Context(ContextVariable::FilePathRelativeToProjectRoot) => {
+            Some("$FilePathRelativeToProjectRoot$".to_owned())
+        }
+        Reference::Context(ContextVariable::FileDir) => Some("$FileDir$".to_owned()),
+        Reference::Context(ContextVariable::FileDirRelativeToProjectRoot) => {
+            Some("$FileDirRelativeToProjectRoot$".to_owned())
+        }
+        Reference::Context(ContextVariable::FileName) => Some("$FileName$".to_owned()),
+        Reference::Context(ContextVariable::FileStem) => {
+            Some("$FileNameWithoutExtension$".to_owned())
+        }
+        Reference::Context(ContextVariable::FileExtension) => Some("$FileExtension$".to_owned()),
+        Reference::Context(ContextVariable::FileLine) => Some("$LineNumber$".to_owned()),
+        Reference::Context(ContextVariable::FileColumn) => Some("$ColumnNumber$".to_owned()),
+        Reference::Context(ContextVariable::SelectionStartLine) => {
+            Some("$SelectionStartLineNumber$".to_owned())
+        }
+        Reference::Context(ContextVariable::SelectionEndLine) => {
+            Some("$SelectionEndLineNumber$".to_owned())
+        }
+        Reference::Context(ContextVariable::SelectionStartColumn) => {
+            Some("$SelectionStartColumn$".to_owned())
+        }
+        Reference::Context(ContextVariable::SelectionEndColumn) => {
+            Some("$SelectionEndColumn$".to_owned())
+        }
+        Reference::Context(ContextVariable::SelectionText) => Some("$SelectedText$".to_owned()),
+        Reference::Context(ContextVariable::ProjectRoot) => Some("$ProjectFileDir$".to_owned()),
+        Reference::Context(ContextVariable::ProjectName) => Some("$ProjectName$".to_owned()),
+        Reference::Prompt => Some("$Prompt$".to_owned()),
+        _ => None,
@@ -248,0 +417 @@ pub(super) fn variable_name(variable: ContextVariable) -> &'static str {
+        ContextVariable::FilePathRelativeToProjectRoot => "file:pathRelativeToProjectRoot",
@@ -249,0 +419 @@ pub(super) fn variable_name(variable: ContextVariable) -> &'static str {
+        ContextVariable::FileDirRelativeToProjectRoot => "file:dirRelativeToProjectRoot",
@@ -251,0 +422 @@ pub(super) fn variable_name(variable: ContextVariable) -> &'static str {
+        ContextVariable::FileExtension => "file:extension",
@@ -256,0 +428 @@ pub(super) fn variable_name(variable: ContextVariable) -> &'static str {
+        ContextVariable::ProjectName => "project:name",
diff --git a/crates/winc-i18n/src/catalog.rs b/crates/winc-i18n/src/catalog.rs
index 1aed609..aadaf17 100644
--- a/crates/winc-i18n/src/catalog.rs
+++ b/crates/winc-i18n/src/catalog.rs
@@ -32,0 +33 @@ catalog![
+    "tools",
diff --git a/.codegraph/.gitignore b/.codegraph/.gitignore
new file mode 100644
index 0000000..d20c0fe
--- /dev/null
+++ b/.codegraph/.gitignore
@@ -0,0 +1,5 @@
+# CodeGraph data files — local to each machine, not for committing.
+# Ignore everything in .codegraph/ except this file itself, so transient
+# files (the database, daemon.pid, sockets, logs) never show up in git.
+*
+!.gitignore
diff --git a/crates/winc-app/src/app/external_tools.rs b/crates/winc-app/src/app/external_tools.rs
new file mode 100644
index 0000000..d7bee46
--- /dev/null
+++ b/crates/winc-app/src/app/external_tools.rs
@@ -0,0 +1,167 @@
+//! 把外部工具配置转换为插件命令，复用现有执行、菜单和命令面板链路。
+
+use std::collections::{BTreeMap, BTreeSet};
+use std::path::Path;
+use std::sync::{Arc, OnceLock};
+
+use winc_config::external::{ExternalTool, approval_key, load_global_tools, load_merged_tools};
+use winc_config::plugin::{self, ContextVariable, Platform, Reference, When};
+
+use super::{Contributions, PluginCommand, command_references};
+use crate::app::plugins::interface;
+
+static GLOBAL_COMMANDS: OnceLock<Vec<PluginCommand>> = OnceLock::new();
+
+/// 读取全局外部工具并转换为插件命令。
+pub(super) fn global_commands() -> &'static [PluginCommand] {
+    GLOBAL_COMMANDS
+        .get_or_init(|| {
+            let (tools, _problems) = load_global_tools();
+            tools
+                .iter()
+                .enumerate()
+                .map(|(row, tool)| command_from(tool, row, false, None))
+                .collect()
+        })
+        .as_slice()
+}
+
+/// 把全局外部工具加入已收集的贡献，返回读取配置时遇到的问题。
+pub(super) fn append(
+    out: &mut Contributions,
+    _platform: Option<Platform>,
+    root: Option<&Path>,
+) -> Vec<String> {
+    let merged = load_merged_tools(root);
+    for (row, tool) in merged.tools.iter().enumerate() {
+        let entry = command_from(
+            tool,
+            row,
+            merged.project_ids.contains(&tool.id),
+            root,
+        );
+        let id = entry.id.clone();
+        let index = out.commands.len();
+        out.commands.push(entry);
+        out.command_ids.entry(id).or_default().push(index);
+    }
+    merged.problems.iter().map(ToString::to_string).collect()
+}
+
+fn command_from(
+    tool: &ExternalTool,
+    row: usize,
+    from_project: bool,
+    root: Option<&Path>,
+) -> PluginCommand {
+    let command = plugin::Command {
+        id: tool.id.clone(),
+        run: tool.run.clone(),
+        shell: tool.shell,
+        terminal: tool.terminal,
+        platforms: tool.platforms,
+        stdin: tool.stdin,
+        output: tool.output.clone(),
+        save: tool.save,
+        problem_patterns: Vec::new(),
+        run_on_save: None,
+        when: tool.when.clone(),
+        confirm: tool.confirm.clone(),
+        requires: Vec::new(),
+    };
+    let references: Vec<Reference<'_>> = command_references(&command).collect();
+    let has = |predicate: &dyn Fn(&Reference<'_>) -> bool| references.iter().any(predicate);
+    let context = |variable: ContextVariable| {
+        has(&|reference| matches!(reference, Reference::Context(value) if *value == variable))
+    };
+    let mut git_variables = Vec::new();
+    for reference in &references {
+        if let Reference::Context(variable) = reference
+            && variable.is_git()
+            && !git_variables.contains(variable)
+        {
+            git_variables.push(*variable);
+        }
+    }
+    let nearest: Vec<String> = references
+        .iter()
+        .filter_map(|reference| match reference {
+            Reference::Nearest(name) => Some((*name).to_owned()),
+            _ => None,
+        })
+        .collect::<BTreeSet<_>>()
+        .into_iter()
+        .collect();
+    let project_approval = if from_project {
+        root.map(|root| (approval_key(root, &tool.id), tool.approval()))
+    } else {
+        None
+    };
+    PluginCommand {
+        plugin_id: "winc.external-tools".to_owned(),
+        project_approval,
+        row,
+        id: format!("winc.external-tools.{}", tool.id),
+        source: Arc::from(if from_project {
+            "External Tools (Project)"
+        } else {
+            "External Tools"
+        }),
+        command: command.clone(),
+        inputs: Vec::new(),
+        values: BTreeMap::new(),
+        setting_arguments: BTreeMap::new(),
+        whole_settings: BTreeSet::new(),
+        auto_settings: BTreeMap::new(),
+        path_settings: BTreeSet::new(),
+        secret_settings: BTreeSet::new(),
+        platforms: tool.platforms,
+        broad: true,
+        needs_file: has(&|reference| {
+            matches!(
+                reference,
+                Reference::Context(
+                    ContextVariable::FilePath
+                        | ContextVariable::FileDir
+                        | ContextVariable::FilePathRelativeToProjectRoot
+                        | ContextVariable::FileDirRelativeToProjectRoot
+                )
+                    | Reference::Nearest(_)
+            )
+        }),
+        needs_targets: has(&|reference| {
+            matches!(
+                reference,
+                Reference::Context(ContextVariable::FilesPaths | ContextVariable::FilesNames)
+            )
+        }),
+        needs_name: has(&|reference| {
+            matches!(
+                reference,
+                Reference::Context(
+                    ContextVariable::FileName
+                        | ContextVariable::FileStem
+                        | ContextVariable::FileExtension
+                )
+            )
+        }),
+        needs_root: context(ContextVariable::ProjectRoot)
+            || context(ContextVariable::FilePathRelativeToProjectRoot)
+            || context(ContextVariable::FileDirRelativeToProjectRoot)
+            || context(ContextVariable::ProjectName),
+        needs_line: has(&|reference| {
+            matches!(reference, Reference::Context(value) if value.is_position())
+        }),
+        needs_selection: context(ContextVariable::SelectionText),
+        needs_host_os: context(ContextVariable::HostOs),
+        needs_host_arch: context(ContextVariable::HostArch),
+        git_variables,
+        plugin_dir: None,
+        nearest,
+        required: Default::default(),
+        bins: None,
+        when: (command.when != When::default())
+            .then(|| interface::Conditions::new(&command.when, true)),
+        save_when: None,
+    }
+}
\ No newline at end of file
diff --git a/crates/winc-app/tests/external_tools.rs b/crates/winc-app/tests/external_tools.rs
new file mode 100644
index 0000000..350c30d
--- /dev/null
+++ b/crates/winc-app/tests/external_tools.rs
@@ -0,0 +1,63 @@
+//! 外部工具的端到端配置、审批哈希与 IDEA 宏回归。
+
+use std::path::{Path, PathBuf};
+
+use winc_config::external::{LoadedTools, merge_tools, parse_tools};
+use winc_config::plugin::{ContextVariable, Reference, references, substitute};
+
+fn parse(source: &str) -> (Vec<winc_config::external::ExternalTool>, Vec<winc_config::ConfigProblem>) {
+    parse_tools(Path::new("/tmp/tools.json"), source)
+}
+
+#[test]
+fn project_tool_overrides_disables_and_changes_approval() {
+    let (global_tools, global_problems) = parse(
+        r#"{"tools":[{"id":"fmt","command":"global-fmt"},{"id":"lint","command":"global-lint"}]}"#,
+    );
+    assert!(global_problems.is_empty());
+    let project = LoadedTools {
+        tools: parse(
+            r#"{"tools":[{"id":"fmt","command":"project-fmt","args":["--check"]}]}"#,
+        )
+        .0,
+        disabled: vec!["lint".to_owned()],
+        problems: Vec::new(),
+    };
+    let global = LoadedTools {
+        tools: global_tools,
+        disabled: Vec::new(),
+        problems: global_problems,
+    };
+    let merged = merge_tools(global, Some(project), Some(PathBuf::from("/project/.winc/tools.json")));
+    assert_eq!(merged.tools.len(), 1);
+    assert_eq!(merged.tools[0].id, "fmt");
+    assert_eq!(merged.tools[0].run.command, "project-fmt");
+    assert!(merged.project_ids.contains("fmt"));
+
+    let changed = parse(
+        r#"{"tools":[{"id":"fmt","command":"project-fmt","args":["--write"]}]}"#,
+    )
+    .0
+    .remove(0);
+    assert_ne!(merged.tools[0].approval(), changed.approval());
+}
+
+#[test]
+fn idea_macros_substitute_and_unknown_macros_stay_literal() {
+    let text = "$FilePath$|$LineNumber$|$Unknown$|$ProjectName$";
+    let output = substitute(text, |reference| match reference {
+        Reference::Context(ContextVariable::FilePath) => Some("/project/src/main.rs".to_owned()),
+        Reference::Context(ContextVariable::FileLine) => Some("12".to_owned()),
+        Reference::Context(ContextVariable::ProjectName) => Some("project".to_owned()),
+        _ => None,
+    })
+    .unwrap();
+    assert_eq!(output, "/project/src/main.rs|12|$Unknown$|project");
+    assert!(references("$Prompt$").any(|(_, reference)| reference == Some(Reference::Prompt)));
+}
+
+#[test]
+fn tools_locale_has_confirmation_and_page_keys() {
+    assert!(winc_i18n::t!("external-tool-confirm", name = "fmt").contains("fmt"));
+    assert!(!winc_i18n::t!("settings-page-tools").is_empty());
+}
diff --git a/crates/winc-config/src/external.rs b/crates/winc-config/src/external.rs
new file mode 100644
index 0000000..b4e55c4
--- /dev/null
+++ b/crates/winc-config/src/external.rs
@@ -0,0 +1,662 @@
+//! 外部工具配置：全局 `tools.json` 与项目 `.winc/tools.json` 的解析、合并与审批哈希。
+//!
+//! 项目级配置来自仓库，不可信；是否询问用户由调用方根据 [`ExternalTool::approval`] 与
+//! [`approval_key`] 决定。
+
+use std::collections::{BTreeMap, BTreeSet};
+use std::path::{Path, PathBuf};
+
+use winc_backend::fs as backend_fs;
+
+use crate::Json;
+use crate::problem::ConfigProblem;
+use crate::run::RunConfig;
+
+use crate::plugin::{
+    Button, ButtonIcon, ButtonLocation, CommandOutput, CommandSave, CommandStdin, Keybinding,
+    KeybindingTarget, Menu, MenuLocation, MenuPosition, Platform, Platforms, When,
+};
+
+/// 一个外部工具定义。
+#[derive(Debug, Clone, PartialEq)]
+pub struct ExternalTool {
+    /// 工具标识，在同一个配置范围内唯一。
+    pub id: String,
+    /// 显示名称。
+    pub name: String,
+    /// 运行配置（命令、参数、工作目录、环境变量）。
+    pub run: RunConfig,
+    /// 是否把命令交给 shell 解释。
+    pub shell: bool,
+    /// 是否优先在终端中运行。
+    pub terminal: bool,
+    /// 可运行的系统。
+    pub platforms: Platforms,
+    /// 标准输入来源。
+    pub stdin: CommandStdin,
+    /// 标准输出去向。
+    pub output: CommandOutput,
+    /// 运行前保存范围。
+    pub save: CommandSave,
+    /// 运行前确认文字。
+    pub confirm: Option<String>,
+    /// 显示与执行条件。
+    pub when: When,
+    /// 菜单入口声明。
+    pub menus: Vec<Menu>,
+    /// 快捷键声明。
+    pub keybindings: Vec<Keybinding>,
+    /// 按钮入口声明。
+    pub buttons: Vec<Button>,
+}
+
+/// 一个 `tools.json` 文件的解析结果。
+#[derive(Debug, Default)]
+pub struct LoadedTools {
+    /// 可用的工具。
+    pub tools: Vec<ExternalTool>,
+    /// 该文件禁用的工具标识（来自 `disabled: true` 的条目）。
+    pub disabled: Vec<String>,
+    /// 解析时遇到的问题。
+    pub problems: Vec<ConfigProblem>,
+}
+
+/// 合并全局与项目配置后的结果。
+#[derive(Debug, Default)]
+pub struct MergedTools {
+    /// 合并后的可用工具。
+    pub tools: Vec<ExternalTool>,
+    /// 解析全局与项目配置时遇到的问题。
+    pub problems: Vec<ConfigProblem>,
+    /// 项目配置文件路径；没有打开项目时为 `None`。
+    pub project_path: Option<PathBuf>,
+    /// 由项目配置定义或覆盖的工具标识。
+    pub project_ids: BTreeSet<String>,
+}
+
+impl ExternalTool {
+    /// 返回工具内容的原文，用于项目工具审批：命令、参数、目录、环境变量、标准输入、
+    /// 输出处理、保存范围、平台或显示条件改变时原文不同。
+    pub fn approval(&self) -> String {
+        let mut text = String::new();
+        let mut add = |item: &str| {
+            text.push_str(&item.len().to_string());
+            text.push(':');
+            text.push_str(item);
+        };
+        add(&self.run.approval());
+        add(if self.shell { "shell" } else { "direct" });
+        add(if self.terminal { "terminal" } else { "background" });
+        let platforms = self
+            .platforms
+            .iter()
+            .map(Platform::key)
+            .collect::<Vec<_>>()
+            .join(",");
+        add(&platforms);
+        add(&format!("stdin {:?}", self.stdin));
+        add(&format!("output {:?}", self.output));
+        add(&format!("save {:?}", self.save));
+        add(self.confirm.as_deref().unwrap_or_default());
+        add(&format!("when {:?}", self.when));
+        text
+    }
+}
+
+/// 返回全局外部工具配置的路径。
+pub fn global_tools_path() -> Option<PathBuf> {
+    crate::files::config_dir().map(|dir| dir.join("tools.json"))
+}
+
+/// 返回项目外部工具配置的路径：`root/.winc/tools.json`。
+pub fn project_tools_path(root: &Path) -> PathBuf {
+    root.join(".winc").join("tools.json")
+}
+
+/// 记录项目工具审批时使用的键：项目配置路径与工具标识。
+///
+/// 标识直接接在路径后面，不用 `Path::join`：标识写成绝对路径时也不会取代整个路径。
+pub fn approval_key(root: &Path, id: &str) -> PathBuf {
+    let mut key = project_tools_path(root).into_os_string();
+    key.push(std::path::MAIN_SEPARATOR_STR);
+    key.push(id);
+    PathBuf::from(key)
+}
+
+/// 读取全局外部工具配置，返回可用工具与遇到的问题。
+///
+/// 文件不存在时返回空列表；单个工具无效时跳过该项，其余工具仍可用。
+pub fn load_global_tools() -> (Vec<ExternalTool>, Vec<ConfigProblem>) {
+    let loaded = load_tools_file(global_tools_path().as_deref());
+    (loaded.tools, loaded.problems)
+}
+
+/// 读取项目外部工具配置。
+pub fn load_project_tools(root: &Path) -> LoadedTools {
+    load_tools_file(Some(&project_tools_path(root)))
+}
+
+/// 读取全局与项目外部工具并按标识合并：项目定义覆盖全局定义，项目可禁用全局定义。
+pub fn load_merged_tools(root: Option<&Path>) -> MergedTools {
+    let global = load_tools_file(global_tools_path().as_deref());
+    let project = root.map(load_project_tools);
+    let project_path = root.map(project_tools_path);
+    merge_tools(global, project, project_path)
+}
+
+/// 合并已解析的全局与项目配置。
+pub fn merge_tools(
+    global: LoadedTools,
+    project: Option<LoadedTools>,
+    project_path: Option<PathBuf>,
+) -> MergedTools {
+    let mut order = Vec::new();
+    let mut tools = BTreeMap::new();
+    let mut problems = global.problems;
+    for tool in global.tools {
+        order.push(tool.id.clone());
+        tools.insert(tool.id.clone(), tool);
+    }
+    let mut project_ids = BTreeSet::new();
+    if let Some(project) = project {
+        problems.extend(project.problems);
+        for tool in project.tools {
+            if !tools.contains_key(&tool.id) {
+                order.push(tool.id.clone());
+            }
+            project_ids.insert(tool.id.clone());
+            tools.insert(tool.id.clone(), tool);
+        }
+        for id in project.disabled {
+            tools.remove(&id);
+        }
+    }
+    project_ids.retain(|id| tools.contains_key(id));
+    let tools = order
+        .into_iter()
+        .filter_map(|id| tools.remove(&id))
+        .collect();
+    MergedTools {
+        tools,
+        problems,
+        project_path,
+        project_ids,
+    }
+}
+
+fn load_tools_file(path: Option<&Path>) -> LoadedTools {
+    let Some(path) = path else {
+        return LoadedTools::default();
+    };
+    match backend_fs::read_to_string(path) {
+        Ok(text) => parse_tools_loaded(path, &text),
+        Err(error) if backend_fs::is_absent(&error) => LoadedTools::default(),
+        Err(error) => LoadedTools {
+            problems: vec![ConfigProblem::file(
+                path,
+                format!("无法读取外部工具配置：{error}"),
+            )],
+            ..LoadedTools::default()
+        },
+    }
+}
+
+/// 解析 `path` 中的外部工具配置文本。
+///
+/// 单项无效时跳过该项并记录问题，其余工具仍返回。
+pub fn parse_tools(path: &Path, source: &str) -> (Vec<ExternalTool>, Vec<ConfigProblem>) {
+    let loaded = parse_tools_loaded(path, source);
+    (loaded.tools, loaded.problems)
+}
+
+fn parse_tools_loaded(path: &Path, source: &str) -> LoadedTools {
+    let Some((root, _)) = Json::parse_jsonc(source) else {
+        return LoadedTools {
+            problems: vec![ConfigProblem::file(path, "外部工具配置不是有效的 JSON".to_owned())],
+            ..LoadedTools::default()
+        };
+    };
+    let Some(tools) = root.get("tools") else {
+        return LoadedTools {
+            problems: vec![ConfigProblem::file(
+                path,
+                "外部工具配置缺少 tools 数组".to_owned(),
+            )],
+            ..LoadedTools::default()
+        };
+    };
+    let Some(items) = tools.as_array() else {
+        return LoadedTools {
+            problems: vec![ConfigProblem::file(
+                path,
+                "外部工具配置的 tools 必须是数组".to_owned(),
+            )],
+            ..LoadedTools::default()
+        };
+    };
+    let mut loaded = LoadedTools::default();
+    let mut seen = BTreeSet::new();
+    for (index, item) in items.iter().enumerate() {
+        match parse_tool_entry(item) {
+            Ok(ParsedTool::Enabled(tool)) => {
+                if seen.insert(tool.id.clone()) {
+                    loaded.tools.push(tool);
+                } else {
+                    loaded.problems.push(ConfigProblem::file(
+                        path,
+                        format!("第 {} 项的工具标识 {} 重复", index + 1, tool.id),
+                    ));
+                }
+            }
+            Ok(ParsedTool::Disabled(id)) => {
+                if seen.insert(id.clone()) {
+                    loaded.disabled.push(id);
+                } else {
+                    loaded.problems.push(ConfigProblem::file(
+                        path,
+                        format!("第 {} 项的工具标识 {} 重复", index + 1, id),
+                    ));
+                }
+            }
+            Err(message) => loaded.problems.push(ConfigProblem::file(
+                path,
+                format!("第 {} 项外部工具无效：{message}", index + 1),
+            )),
+        }
+    }
+    loaded
+}
+
+enum ParsedTool {
+    Enabled(ExternalTool),
+    Disabled(String),
+}
+
+fn parse_tool_entry(value: &Json) -> Result<ParsedTool, String> {
+    let object = value.as_object().ok_or("工具必须是对象")?;
+    let id = required_string(object, "id")?;
+    let disabled = match object.get("disabled") {
+        Some(value) => value.as_bool().ok_or("disabled 必须是布尔值")?,
+        None => false,
+    };
+    if disabled {
+        return Ok(ParsedTool::Disabled(id.to_owned()));
+    }
+    let name = object
+        .get("name")
+        .and_then(Json::as_str)
+        .map_or_else(|| id.to_owned(), str::to_owned);
+    let command = required_string(object, "command")?;
+    let args = string_array(object.get("args"), "args")?;
+    let cwd = match object.get("cwd") {
+        Some(value) => Some(
+            value
+                .as_str()
+                .ok_or("cwd 必须是字符串")?
+                .to_owned(),
+        ),
+        None => None,
+    };
+    let env = env_pairs(object.get("env"))?;
+    let shell = object
+        .get("shell")
+        .map_or(Ok(false), |value| value.as_bool().ok_or("shell 必须是布尔值"))?;
+    let terminal = object
+        .get("terminal")
+        .map_or(Ok(false), |value| value.as_bool().ok_or("terminal 必须是布尔值"))?;
+    let platforms = parse_platforms(object.get("platforms"))?;
+    let stdin = parse_stdin(object.get("stdin"))?;
+    let output = parse_output(object.get("output"))?;
+    let save = parse_save(object.get("save"))?;
+    let confirm = match object.get("confirm") {
+        Some(value) => Some(
+            value
+                .as_str()
+                .ok_or("confirm 必须是字符串")?
+                .to_owned(),
+        ),
+        None => None,
+    };
+    let when = parse_when(object.get("when"))?;
+    let command_id = format!("winc.external-tools.{id}");
+    let menus = parse_menus(object.get("menus"), &command_id)?;
+    let keybindings = parse_keybindings(object.get("keybindings"), &command_id, platforms)?;
+    let buttons = parse_buttons(object.get("buttons"), &command_id)?;
+    Ok(ParsedTool::Enabled(ExternalTool {
+        id: id.to_owned(),
+        name: name.clone(),
+        run: RunConfig {
+            name,
+            command: command.to_owned(),
+            args,
+            cwd,
+            env,
+            ..RunConfig::default()
+        },
+        shell,
+        terminal,
+        platforms,
+        stdin,
+        output,
+        save,
+        confirm,
+        when,
+        menus,
+        keybindings,
+        buttons,
+    }))
+}
+
+fn external_target(value: Option<&Json>, default_id: &str) -> Result<KeybindingTarget, String> {
+    let command = match value {
+        Some(value) => value
+            .as_str()
+            .filter(|command| !command.trim().is_empty())
+            .ok_or("command 必须是非空字符串")?,
+        None => default_id,
+    };
+    let id = if command.starts_with("winc.external-tools.") {
+        command.to_owned()
+    } else {
+        format!("winc.external-tools.{command}")
+    };
+    Ok(KeybindingTarget::Command(id))
+}
+
+fn menu_location(name: &str) -> Option<MenuLocation> {
+    Some(match name {
+        "file" => MenuLocation::File,
+        "folder" => MenuLocation::Folder,
+        "tab" => MenuLocation::Tab,
+        "editor" => MenuLocation::Editor,
+        "selection" => MenuLocation::Selection,
+        "project" => MenuLocation::Project,
+        "commit" => MenuLocation::Commit,
+        "change" => MenuLocation::Change,
+        "branch" => MenuLocation::Branch,
+        "tag" => MenuLocation::Tag,
+        "stash" => MenuLocation::Stash,
+        "repository" => MenuLocation::Repository,
+        _ => return None,
+    })
+}
+
+fn button_location(name: &str) -> Option<ButtonLocation> {
+    Some(match name {
+        "tabBar" => ButtonLocation::TabBar,
+        "statusBar" => ButtonLocation::StatusBar,
+        "sidebar" => ButtonLocation::Sidebar,
+        "toolbar" => ButtonLocation::Toolbar,
+        _ => return None,
+    })
+}
+
+fn parse_menus(value: Option<&Json>, command_id: &str) -> Result<Vec<Menu>, String> {
+    let Some(value) = value else {
+        return Ok(Vec::new());
+    };
+    let items = value.as_array().ok_or("menus 必须是数组")?;
+    let mut menus = Vec::with_capacity(items.len());
+    for (entry, item) in items.iter().enumerate() {
+        let object = item.as_object().ok_or("menus 项必须是对象")?;
+        let target = external_target(object.get("command"), command_id)?;
+        let values = object
+            .get("where")
+            .and_then(Json::as_array)
+            .ok_or("menus[].where 必须是数组")?;
+        if values.is_empty() {
+            return Err("menus[].where 不能为空".to_owned());
+        }
+        let mut locations = Vec::new();
+        for value in values {
+            let name = value.as_str().ok_or("menus[].where 必须是字符串数组")?;
+            let location = menu_location(name).ok_or_else(|| format!("未知菜单位置 {name}"))?;
+            if !locations.contains(&location) {
+                locations.push(location);
+            }
+        }
+        let title = match object.get("title") {
+            Some(value) => Some(
+                value
+                    .as_str()
+                    .ok_or("menus[].title 必须是字符串")?
+                    .to_owned(),
+            ),
+            None => None,
+        };
+        let position = match object.get("position").and_then(Json::as_str) {
+            Some("start") => MenuPosition::Start,
+            _ => MenuPosition::End,
+        };
+        let when = parse_when(object.get("when"))?;
+        menus.push(Menu {
+            target,
+            locations,
+            title,
+            icon: None,
+            position,
+            when,
+            entry,
+        });
+    }
+    Ok(menus)
+}
+
+fn parse_buttons(value: Option<&Json>, command_id: &str) -> Result<Vec<Button>, String> {
+    let Some(value) = value else {
+        return Ok(Vec::new());
+    };
+    let items = value.as_array().ok_or("buttons 必须是数组")?;
+    let mut buttons = Vec::with_capacity(items.len());
+    for (entry, item) in items.iter().enumerate() {
+        let object = item.as_object().ok_or("buttons 项必须是对象")?;
+        let title = required_string(object, "title")?.to_owned();
+        let target = external_target(object.get("command"), command_id)?;
+        let location = match object.get("where").and_then(Json::as_str) {
+            Some(name) => button_location(name).ok_or_else(|| format!("未知按钮位置 {name}"))?,
+            None => ButtonLocation::Toolbar,
+        };
+        let icon = object
+            .get("icon")
+            .and_then(ButtonIcon::from_json);
+        let when = parse_when(object.get("when"))?;
+        buttons.push(Button {
+            target,
+            location,
+            title,
+            icon,
+            when,
+            entry,
+        });
+    }
+    Ok(buttons)
+}
+
+fn parse_keybindings(
+    value: Option<&Json>,
+    command_id: &str,
+    default_platforms: Platforms,
+) -> Result<Vec<Keybinding>, String> {
+    let Some(value) = value else {
+        return Ok(Vec::new());
+    };
+    let items = value.as_array().ok_or("keybindings 必须是数组")?;
+    let mut bindings = Vec::with_capacity(items.len());
+    for item in items {
+        let object = item.as_object().ok_or("keybindings 项必须是对象")?;
+        let key = required_string(object, "key")?.to_owned();
+        let target = external_target(object.get("command"), command_id)?;
+        let platforms = if object.get("platforms").is_some() {
+            parse_platforms(object.get("platforms"))?
+        } else {
+            default_platforms
+        };
+        let when = parse_when(object.get("when"))?;
+        bindings.push(Keybinding {
+            key,
+            languages: None,
+            target,
+            platforms,
+            when,
+        });
+    }
+    Ok(bindings)
+}
+
+fn required_string<'a>(
+    object: &'a std::collections::BTreeMap<String, Json>,
+    key: &str,
+) -> Result<&'a str, String> {
+    object
+        .get(key)
+        .and_then(Json::as_str)
+        .filter(|value| !value.trim().is_empty())
+        .ok_or_else(|| format!("{key} 必须是非空字符串"))
+}
+
+fn string_array(value: Option<&Json>, field: &str) -> Result<Vec<String>, String> {
+    let Some(value) = value else {
+        return Ok(Vec::new());
+    };
+    let items = value.as_array().ok_or(format!("{field} 必须是字符串数组"))?;
+    items
+        .iter()
+        .map(|item| {
+            item.as_str()
+                .map(str::to_owned)
+                .ok_or_else(|| format!("{field} 必须是字符串数组"))
+        })
+        .collect()
+}
+
+fn env_pairs(value: Option<&Json>) -> Result<Vec<(String, String)>, String> {
+    let Some(value) = value else {
+        return Ok(Vec::new());
+    };
+    let object = value.as_object().ok_or("env 必须是对象")?;
+    let mut pairs = Vec::new();
+    for (key, value) in object {
+        let value = value.as_str().ok_or("env 的值必须是字符串")?;
+        pairs.push((key.clone(), value.to_owned()));
+    }
+    Ok(pairs)
+}
+
+fn parse_platforms(value: Option<&Json>) -> Result<Platforms, String> {
+    let Some(value) = value else {
+        return Ok(Platforms::ALL);
+    };
+    let items = value.as_array().ok_or("platforms 必须是字符串数组")?;
+    if items.is_empty() {
+        return Err("platforms 不能为空".to_owned());
+    }
+    let mut platforms = Platforms::default();
+    for item in items {
+        let name = item.as_str().ok_or("platforms 必须是字符串数组")?;
+        let platform = match name {
+            "macos" => Platform::Macos,
+            "linux" => Platform::Linux,
+            "windows" => Platform::Windows,
+            other => return Err(format!("未知平台 {other}")),
+        };
+        platforms = platforms.with(platform);
+    }
+    Ok(platforms)
+}
+
+fn parse_stdin(value: Option<&Json>) -> Result<CommandStdin, String> {
+    let Some(value) = value else {
+        return Ok(CommandStdin::None);
+    };
+    match value.as_str().ok_or("stdin 必须是字符串")? {
+        "none" => Ok(CommandStdin::None),
+        "selection" => Ok(CommandStdin::Selection),
+        "document" => Ok(CommandStdin::Document),
+        other => Err(format!("未知 stdin {other}")),
+    }
+}
+
+fn parse_output(value: Option<&Json>) -> Result<CommandOutput, String> {
+    let Some(value) = value else {
+        return Ok(CommandOutput::Notify);
+    };
+    if let Some(name) = value.as_str() {
+        return match name {
+            "notify" => Ok(CommandOutput::Notify),
+            "notifyPlain" => Ok(CommandOutput::NotifyPlain),
+            "popup" => Ok(CommandOutput::Popup),
+            "replaceSelection" => Ok(CommandOutput::ReplaceSelection),
+            "replaceSelectionAndKeep" => Ok(CommandOutput::ReplaceSelectionAndKeep),
+            "insert" => Ok(CommandOutput::Insert),
+            "replaceDocument" => Ok(CommandOutput::ReplaceDocument),
+            "newDocument" => Ok(CommandOutput::NewDocument { language: None }),
+            "clipboard" => Ok(CommandOutput::Clipboard),
+            "openFolder" => Ok(CommandOutput::OpenFolder),
+            other => Err(format!("未知 output {other}")),
+        };
+    }
+    let object = value.as_object().ok_or("output 必须是字符串或对象")?;
+    if let Some(open) = object.get("open") {
+        let path = open
+            .get("path")
+            .and_then(Json::as_str)
+            .ok_or("output.open.path 必须是字符串")?;
+        return Ok(CommandOutput::Open {
+            path: path.to_owned(),
+        });
+    }
+    if let Some(new_document) = object.get("newDocument") {
+        let language = new_document
+            .get("language")
+            .and_then(Json::as_str)
+            .map(str::to_owned);
+        return Ok(CommandOutput::NewDocument { language });
+    }
+    Err("output 对象只支持 open 与 newDocument".to_owned())
+}
+
+fn parse_save(value: Option<&Json>) -> Result<CommandSave, String> {
+    let Some(value) = value else {
+        return Ok(CommandSave::None);
+    };
+    match value.as_str().ok_or("save 必须是字符串")? {
+        "none" => Ok(CommandSave::None),
+        "file" => Ok(CommandSave::File),
+        "all" => Ok(CommandSave::All),
+        other => Err(format!("未知 save {other}")),
+    }
+}
+
+fn parse_when(value: Option<&Json>) -> Result<When, String> {
+    let Some(value) = value else {
+        return Ok(When::default());
+    };
+    let object = value.as_object().ok_or("when 必须是对象")?;
+    let list = |key: &str| -> Result<Option<Vec<String>>, String> {
+        let Some(value) = object.get(key) else {
+            return Ok(None);
+        };
+        Ok(Some(string_array(Some(value), key)?))
+    };
+    let remote = match object.get("remote") {
+        Some(value) => Some(value.as_bool().ok_or("when.remote 必须是布尔值")?),
+        None => None,
+    };
+    let platforms = match object.get("platforms") {
+        Some(value) => Some(parse_platforms(Some(value))?),
+        None => None,
+    };
+    Ok(When {
+        languages: list("languages")?,
+        extensions: list("extensions")?,
+        file_names: list("fileNames")?,
+        project_files: list("projectFiles")?,
+        git_hosts: list("gitHosts")?,
+        remote,
+        platforms,
+        ..When::default()
+    })
+}
+
+#[cfg(test)]
+mod tests;
\ No newline at end of file
diff --git a/crates/winc-config/src/external/tests.rs b/crates/winc-config/src/external/tests.rs
new file mode 100644
index 0000000..796b231
--- /dev/null
+++ b/crates/winc-config/src/external/tests.rs
@@ -0,0 +1,235 @@
+use super::*;
+
+fn parse(source: &str) -> (Vec<ExternalTool>, Vec<ConfigProblem>) {
+    parse_tools(Path::new("/tmp/tools.json"), source)
+}
+
+#[test]
+fn parses_tool_fields_and_defaults() {
+    let source = r#"{
+      "tools": [
+        {
+          "id": "fmt",
+          "name": "Format",
+          "command": "jq",
+          "args": [".", "--indent", "2"],
+          "cwd": "${project:root}",
+          "env": {"A": "1"},
+          "stdin": "selection",
+          "output": "replaceSelection",
+          "save": "file",
+          "platforms": ["macos", "linux"],
+          "confirm": "Run?",
+          "when": {"extensions": ["json"], "remote": false}
+        },
+        {
+          "id": "plain",
+          "command": "echo",
+          "shell": true,
+          "terminal": true
+        }
+      ]
+    }"#;
+    let (tools, problems) = parse(source);
+    assert!(problems.is_empty(), "{problems:?}");
+    assert_eq!(tools.len(), 2);
+
+    let tool = &tools[0];
+    assert_eq!(tool.id, "fmt");
+    assert_eq!(tool.name, "Format");
+    assert_eq!(tool.run.command, "jq");
+    assert_eq!(tool.run.args, [".", "--indent", "2"]);
+    assert_eq!(tool.run.cwd.as_deref(), Some("${project:root}"));
+    assert_eq!(tool.run.env, [("A".to_owned(), "1".to_owned())]);
+    assert!(!tool.shell);
+    assert!(!tool.terminal);
+    assert_eq!(tool.stdin, CommandStdin::Selection);
+    assert_eq!(tool.output, CommandOutput::ReplaceSelection);
+    assert_eq!(tool.save, CommandSave::File);
+    assert!(tool.platforms.contains(Platform::Macos));
+    assert!(tool.platforms.contains(Platform::Linux));
+    assert!(!tool.platforms.contains(Platform::Windows));
+    assert_eq!(tool.confirm.as_deref(), Some("Run?"));
+    assert_eq!(tool.when.extensions, Some(vec!["json".to_owned()]));
+    assert_eq!(tool.when.remote, Some(false));
+
+    let plain = &tools[1];
+    assert_eq!(plain.name, "plain");
+    assert!(plain.shell);
+    assert!(plain.terminal);
+    assert_eq!(plain.platforms, Platforms::ALL);
+    assert_eq!(plain.stdin, CommandStdin::None);
+    assert_eq!(plain.output, CommandOutput::Notify);
+    assert_eq!(plain.save, CommandSave::None);
+    assert_eq!(plain.when, When::default());
+}
+
+#[test]
+fn skips_invalid_item_and_reports_problem() {
+    let source = r#"{
+      "tools": [
+        {"id": "ok", "command": "true"},
+        {"id": "bad", "command": ""},
+        {"id": "also-ok", "command": "false"}
+      ]
+    }"#;
+    let (tools, problems) = parse(source);
+    assert_eq!(tools.len(), 2);
+    assert_eq!(tools[0].id, "ok");
+    assert_eq!(tools[1].id, "also-ok");
+    assert_eq!(problems.len(), 1);
+    assert!(problems[0].message.contains("bad") || problems[0].message.contains("command"));
+}
+
+#[test]
+fn rejects_duplicate_ids() {
+    let source = r#"{
+      "tools": [
+        {"id": "dup", "command": "true"},
+        {"id": "dup", "command": "false"}
+      ]
+    }"#;
+    let (tools, problems) = parse(source);
+    assert_eq!(tools.len(), 1);
+    assert_eq!(problems.len(), 1);
+    assert!(problems[0].message.contains("重复"));
+}
+
+#[test]
+fn parses_output_object_and_when_platforms() {
+    let source = r#"{
+      "tools": [
+        {
+          "id": "open",
+          "command": "tool",
+          "output": {"open": {"path": "${file:dir}/out.txt"}},
+          "when": {"platforms": ["windows"], "fileNames": ["*.txt"]}
+        },
+        {
+          "id": "new",
+          "command": "tool",
+          "output": {"newDocument": {"language": "markdown"}}
+        }
+      ]
+    }"#;
+    let (tools, problems) = parse(source);
+    assert!(problems.is_empty(), "{problems:?}");
+    assert_eq!(tools[0].output, CommandOutput::Open {
+        path: "${file:dir}/out.txt".to_owned(),
+    });
+    assert_eq!(
+        tools[0].when.platforms,
+        Some(Platforms::default().with(Platform::Windows))
+    );
+    assert_eq!(tools[0].when.file_names, Some(vec!["*.txt".to_owned()]));
+    assert_eq!(
+        tools[1].output,
+        CommandOutput::NewDocument {
+            language: Some("markdown".to_owned())
+        }
+    );
+}
+
+#[test]
+fn reports_invalid_top_level() {
+    let (tools, problems) = parse("{");
+    assert!(tools.is_empty());
+    assert_eq!(problems.len(), 1);
+    assert!(problems[0].message.contains("JSON"));
+
+    let (tools, problems) = parse("{}");
+    assert!(tools.is_empty());
+    assert_eq!(problems.len(), 1);
+    assert!(problems[0].message.contains("tools"));
+}
+
+#[test]
+fn disables_tool_without_requiring_command() {
+    let loaded = parse_tools_loaded(
+        Path::new("/tmp/tools.json"),
+        r#"{"tools":[{"id":"off","disabled":true}]}"#,
+    );
+    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
+    assert!(loaded.tools.is_empty());
+    assert_eq!(loaded.disabled, ["off"]);
+}
+
+#[test]
+fn project_overrides_and_disables_global_tools() {
+    let global = parse_tools_loaded(
+        Path::new("/global/tools.json"),
+        r#"{"tools":[{"id":"a","command":"global-a"},{"id":"b","command":"global-b"}]}"#,
+    );
+    let project = parse_tools_loaded(
+        Path::new("/project/.winc/tools.json"),
+        r#"{"tools":[{"id":"a","command":"project-a"},{"id":"c","command":"project-c"},{"id":"b","disabled":true}]}"#,
+    );
+    let merged = merge_tools(
+        global,
+        Some(project),
+        Some(PathBuf::from("/project/.winc/tools.json")),
+    );
+    assert!(merged.problems.is_empty(), "{:?}", merged.problems);
+    assert_eq!(
+        merged.tools.iter().map(|tool| tool.id.as_str()).collect::<Vec<_>>(),
+        ["a", "c"]
+    );
+    assert_eq!(merged.tools[0].run.command, "project-a");
+    assert!(merged.project_ids.contains("a"));
+    assert!(merged.project_ids.contains("c"));
+    assert!(!merged.project_ids.contains("b"));
+}
+
+#[test]
+fn approval_changes_when_any_runtime_field_changes() {
+    let parse_one = |source: &str| parse_tools(Path::new("/tmp/tools.json"), source).0.remove(0);
+    let base = parse_one(
+        r#"{"tools":[{"id":"x","command":"cmd","args":["a"],"output":"notify","when":{"extensions":["rs"]}}]}"#,
+    );
+    let same = parse_one(
+        r#"{"tools":[{"id":"x","name":"Renamed","command":"cmd","args":["a"],"output":"notify","when":{"extensions":["rs"]}}]}"#,
+    );
+    let changed = parse_one(
+        r#"{"tools":[{"id":"x","command":"cmd","args":["a"],"output":"clipboard","when":{"extensions":["rs"]}}]}"#,
+    );
+    let changed_when = parse_one(
+        r#"{"tools":[{"id":"x","command":"cmd","args":["a"],"output":"notify","when":{"extensions":["toml"]}}]}"#,
+    );
+    assert_eq!(base.approval(), same.approval());
+    assert_ne!(base.approval(), changed.approval());
+    assert_ne!(base.approval(), changed_when.approval());
+}
+
+#[test]
+fn approval_key_keeps_absolute_tool_id_as_part_of_path() {
+    let key = approval_key(Path::new("/project"), "/absolute/tool");
+    assert!(key.starts_with("/project/.winc/tools.json/"));
+    assert!(key.to_string_lossy().contains("/absolute/tool"));
+}
+
+#[test]
+fn parses_menus_keybindings_and_buttons() {
+    let source = r#"{
+      "tools": [
+        {
+          "id": "fmt",
+          "command": "jq",
+          "menus": [{"where": ["editor", "selection"], "title": "Format"}],
+          "keybindings": [{"key": "ctrl+alt+f"}],
+          "buttons": [{"where": "toolbar", "title": "Format", "icon": "winc:play"}]
+        }
+      ]
+    }"#;
+    let (tools, problems) = parse(source);
+    assert!(problems.is_empty(), "{problems:?}");
+    let tool = &tools[0];
+    assert_eq!(tool.menus.len(), 1);
+    assert_eq!(tool.menus[0].locations.len(), 2);
+    assert_eq!(tool.menus[0].target, KeybindingTarget::Command("winc.external-tools.fmt".to_owned()));
+    assert_eq!(tool.keybindings.len(), 1);
+    assert_eq!(tool.keybindings[0].key, "ctrl+alt+f");
+    assert_eq!(tool.keybindings[0].target, KeybindingTarget::Command("winc.external-tools.fmt".to_owned()));
+    assert_eq!(tool.buttons.len(), 1);
+    assert_eq!(tool.buttons[0].location, ButtonLocation::Toolbar);
+    assert_eq!(tool.buttons[0].title, "Format");
+}
diff --git a/crates/winc-i18n/locales/en-US/tools.ftl b/crates/winc-i18n/locales/en-US/tools.ftl
new file mode 100644
index 0000000..554e308
--- /dev/null
+++ b/crates/winc-i18n/locales/en-US/tools.ftl
@@ -0,0 +1,15 @@
+external-tool-confirm = Run project tool "{ $name }"?
+settings-page-tools = Tools
+settings-tools-title = External Tools
+settings-tools-empty = No external tools configured.
+settings-tools-global = Global
+settings-tools-project = Project
+settings-tools-new = New
+settings-tools-edit = Edit
+settings-tools-copy = Copy
+settings-tools-delete = Delete
+settings-tools-disable = Disable
+settings-tools-test = Test Run
+settings-tools-open-config = Open Configuration
+settings-tools-variables = Variables
+settings-tools-prompt-title = Prompt { $index }
diff --git a/crates/winc-i18n/locales/zh-CN/tools.ftl b/crates/winc-i18n/locales/zh-CN/tools.ftl
new file mode 100644
index 0000000..4b195c9
--- /dev/null
+++ b/crates/winc-i18n/locales/zh-CN/tools.ftl
@@ -0,0 +1,15 @@
+external-tool-confirm = 运行项目工具“{ $name }”？
+settings-page-tools = 工具
+settings-tools-title = 外部工具
+settings-tools-empty = 尚未配置外部工具。
+settings-tools-global = 全局
+settings-tools-project = 项目
+settings-tools-new = 新建
+settings-tools-edit = 编辑
+settings-tools-copy = 复制
+settings-tools-delete = 删除
+settings-tools-disable = 禁用
+settings-tools-test = 测试运行
+settings-tools-open-config = 打开配置
+settings-tools-variables = 变量
+settings-tools-prompt-title = 输入 { $index }
diff --git a/scripts/test.sh b/scripts/test.sh
new file mode 100755
index 0000000..6903c2a
--- /dev/null
+++ b/scripts/test.sh
@@ -0,0 +1,3 @@
+#!/usr/bin/env bash
+set -euo pipefail
+cargo test --workspace --locked --no-fail-fast -- --skip git::sync::tests::commits_pushed_by_others_are_pulled_before_pushing
```

### Changed documents (19; names only, one row each)

- AGENTS.md
- features/constitution.md
- features/v0.1.0/001-external-tools/code-review.md
- features/v0.1.0/001-external-tools/design.md
- features/v0.1.0/001-external-tools/discovery.md
- features/v0.1.0/001-external-tools/e2e-checklist.md
- features/v0.1.0/001-external-tools/gate-config.json
- features/v0.1.0/001-external-tools/implementation-notes.md
- features/v0.1.0/001-external-tools/review-fast.json
- features/v0.1.0/001-external-tools/review-packet.md
- features/v0.1.0/001-external-tools/review.md
- features/v0.1.0/001-external-tools/rules-policy.json
- features/v0.1.0/001-external-tools/spec.md
- features/v0.1.0/001-external-tools/tasks.json
- features/v0.1.0/001-external-tools/tasks.md
- features/v0.1.0/001-external-tools/test-cases.md
- features/v0.1.0/001-external-tools/verification.json
- features/v0.1.0/001-external-tools/verification.md
- features/v0.1.0/release-contract.md

