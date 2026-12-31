use super::*;

fn parse(source: &str) -> (Vec<ExternalTool>, Vec<ConfigProblem>) {
    parse_tools(Path::new("/tmp/tools.json"), source)
}

#[test]
fn parses_tool_fields_and_defaults() {
    let source = r#"{
      "tools": [
        {
          "id": "fmt",
          "name": "Format",
          "command": "jq",
          "args": [".", "--indent", "2"],
          "cwd": "${project:root}",
          "env": {"A": "1"},
          "stdin": "selection",
          "output": "replaceSelection",
          "save": "file",
          "platforms": ["macos", "linux"],
          "confirm": "Run?",
          "when": {"extensions": ["json"], "remote": false}
        },
        {
          "id": "plain",
          "command": "echo",
          "shell": true,
          "terminal": true
        }
      ]
    }"#;
    let (tools, problems) = parse(source);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(tools.len(), 2);

    let tool = &tools[0];
    assert_eq!(tool.id, "fmt");
    assert_eq!(tool.name, "Format");
    assert_eq!(tool.run.command, "jq");
    assert_eq!(tool.run.args, [".", "--indent", "2"]);
    assert_eq!(tool.run.cwd.as_deref(), Some("${project:root}"));
    assert_eq!(tool.run.env, [("A".to_owned(), "1".to_owned())]);
    assert!(!tool.shell);
    assert!(!tool.terminal);
    assert_eq!(tool.stdin, CommandStdin::Selection);
    assert_eq!(tool.output, CommandOutput::ReplaceSelection);
    assert_eq!(tool.save, CommandSave::File);
    assert!(tool.platforms.contains(Platform::Macos));
    assert!(tool.platforms.contains(Platform::Linux));
    assert!(!tool.platforms.contains(Platform::Windows));
    assert_eq!(tool.confirm.as_deref(), Some("Run?"));
    assert_eq!(tool.when.extensions, Some(vec!["json".to_owned()]));
    assert_eq!(tool.when.remote, Some(false));

    let plain = &tools[1];
    assert_eq!(plain.name, "plain");
    assert!(plain.shell);
    assert!(plain.terminal);
    assert_eq!(plain.platforms, Platforms::ALL);
    assert_eq!(plain.stdin, CommandStdin::None);
    assert_eq!(plain.output, CommandOutput::Notify);
    assert_eq!(plain.save, CommandSave::None);
    assert_eq!(plain.when, When::default());
}

#[test]
fn skips_invalid_item_and_reports_problem() {
    let source = r#"{
      "tools": [
        {"id": "ok", "command": "true"},
        {"id": "bad", "command": ""},
        {"id": "also-ok", "command": "false"}
      ]
    }"#;
    let (tools, problems) = parse(source);
    assert_eq!(tools.len(), 2);
    assert_eq!(tools[0].id, "ok");
    assert_eq!(tools[1].id, "also-ok");
    assert_eq!(problems.len(), 1);
    assert!(problems[0].message.contains("bad") || problems[0].message.contains("command"));
}

#[test]
fn rejects_duplicate_ids() {
    let source = r#"{
      "tools": [
        {"id": "dup", "command": "true"},
        {"id": "dup", "command": "false"}
      ]
    }"#;
    let (tools, problems) = parse(source);
    assert_eq!(tools.len(), 1);
    assert_eq!(problems.len(), 1);
    assert!(problems[0].message.contains("重复"));
}

#[test]
fn parses_output_object_and_when_platforms() {
    let source = r#"{
      "tools": [
        {
          "id": "open",
          "command": "tool",
          "output": {"open": {"path": "${file:dir}/out.txt"}},
          "when": {"platforms": ["windows"], "fileNames": ["*.txt"]}
        },
        {
          "id": "new",
          "command": "tool",
          "output": {"newDocument": {"language": "markdown"}}
        }
      ]
    }"#;
    let (tools, problems) = parse(source);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        tools[0].output,
        CommandOutput::Open {
            path: "${file:dir}/out.txt".to_owned(),
        }
    );
    assert_eq!(
        tools[0].when.platforms,
        Some(Platforms::default().with(Platform::Windows))
    );
    assert_eq!(tools[0].when.file_names, Some(vec!["*.txt".to_owned()]));
    assert_eq!(
        tools[1].output,
        CommandOutput::NewDocument {
            language: Some("markdown".to_owned()),
            split: None,
        }
    );
}

#[test]
fn reports_invalid_top_level() {
    let (tools, problems) = parse("{");
    assert!(tools.is_empty());
    assert_eq!(problems.len(), 1);
    assert!(problems[0].message.contains("JSON"));

    let (tools, problems) = parse("{}");
    assert!(tools.is_empty());
    assert_eq!(problems.len(), 1);
    assert!(problems[0].message.contains("tools"));
}

#[test]
fn disables_tool_without_requiring_command() {
    let loaded = parse_tools_loaded(
        Path::new("/tmp/tools.json"),
        r#"{"tools":[{"id":"off","disabled":true}]}"#,
    );
    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
    assert!(loaded.tools.is_empty());
    assert_eq!(loaded.disabled, ["off"]);
}

#[test]
fn project_overrides_and_disables_global_tools() {
    let global = parse_tools_loaded(
        Path::new("/global/tools.json"),
        r#"{"tools":[{"id":"a","command":"global-a"},{"id":"b","command":"global-b"}]}"#,
    );
    let project = parse_tools_loaded(
        Path::new("/project/.winc/tools.json"),
        r#"{"tools":[{"id":"a","command":"project-a"},{"id":"c","command":"project-c"},{"id":"b","disabled":true}]}"#,
    );
    let merged = merge_tools(
        global,
        Some(project),
        Some(PathBuf::from("/project/.winc/tools.json")),
    );
    assert!(merged.problems.is_empty(), "{:?}", merged.problems);
    assert_eq!(
        merged
            .tools
            .iter()
            .map(|tool| tool.id.as_str())
            .collect::<Vec<_>>(),
        ["a", "c"]
    );
    assert_eq!(merged.tools[0].run.command, "project-a");
    assert!(merged.project_ids.contains("a"));
    assert!(merged.project_ids.contains("c"));
    assert!(!merged.project_ids.contains("b"));
}

#[test]
fn approval_changes_when_any_runtime_field_changes() {
    let parse_one = |source: &str| {
        parse_tools(Path::new("/tmp/tools.json"), source)
            .0
            .remove(0)
    };
    let base = parse_one(
        r#"{"tools":[{"id":"x","command":"cmd","args":["a"],"output":"notify","when":{"extensions":["rs"]}}]}"#,
    );
    let same = parse_one(
        r#"{"tools":[{"id":"x","name":"Renamed","command":"cmd","args":["a"],"output":"notify","when":{"extensions":["rs"]}}]}"#,
    );
    let changed = parse_one(
        r#"{"tools":[{"id":"x","command":"cmd","args":["a"],"output":"clipboard","when":{"extensions":["rs"]}}]}"#,
    );
    let changed_when = parse_one(
        r#"{"tools":[{"id":"x","command":"cmd","args":["a"],"output":"notify","when":{"extensions":["toml"]}}]}"#,
    );
    assert_eq!(base.approval(), same.approval());
    assert_ne!(base.approval(), changed.approval());
    assert_ne!(base.approval(), changed_when.approval());
}

#[test]
fn approval_key_keeps_absolute_tool_id_as_part_of_path() {
    let key = approval_key(Path::new("/project"), "/absolute/tool");
    assert!(key.starts_with("/project/.winc/tools.json/"));
    assert!(key.to_string_lossy().contains("/absolute/tool"));
}

#[test]
fn parses_menus_keybindings_and_buttons() {
    let source = r#"{
      "tools": [
        {
          "id": "fmt",
          "command": "jq",
          "menus": [{"where": ["editor", "selection"], "title": "Format"}],
          "keybindings": [{"key": "ctrl+alt+f"}],
          "buttons": [{"where": "toolbar", "title": "Format", "icon": "winc:play"}]
        }
      ]
    }"#;
    let (tools, problems) = parse(source);
    assert!(problems.is_empty(), "{problems:?}");
    let tool = &tools[0];
    assert_eq!(tool.menus.len(), 1);
    assert_eq!(tool.menus[0].locations.len(), 2);
    assert_eq!(
        tool.menus[0].target,
        KeybindingTarget::Command("winc.external-tools.fmt".to_owned())
    );
    assert_eq!(tool.keybindings.len(), 1);
    assert_eq!(tool.keybindings[0].key, "ctrl+alt+f");
    assert_eq!(
        tool.keybindings[0].target,
        KeybindingTarget::Command("winc.external-tools.fmt".to_owned())
    );
    assert_eq!(tool.buttons.len(), 1);
    assert_eq!(tool.buttons[0].location, ButtonLocation::Toolbar);
    assert_eq!(tool.buttons[0].title, "Format");
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("winc-external-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn writes_tools_and_disabled_entries_roundtrip() {
    let dir = temp_dir("roundtrip");
    let path = dir.join("tools.json");
    let (tools, problems) = parse(
        r#"{
          "tools": [
            {
              "id": "fmt",
              "name": "Format",
              "command": "jq",
              "args": [".", "--indent", "2"],
              "cwd": "${project:root}",
              "env": {"A": "1"},
              "shell": true,
              "terminal": true,
              "platforms": ["macos", "linux"],
              "stdin": "selection",
              "output": "replaceSelection",
              "save": "file",
              "confirm": "Run?",
              "when": {"extensions": ["json"], "remote": false},
              "menus": [{"where": ["editor"], "title": "Format"}],
              "keybindings": [{"key": "ctrl+alt+f"}],
              "buttons": [{"where": "toolbar", "title": "Format", "icon": "winc:play"}]
            }
          ]
        }"#,
    );
    assert!(problems.is_empty(), "{problems:?}");
    write_tools(&path, &tools, &["off".to_owned()]).unwrap();
    let saved = std::fs::read_to_string(&path).unwrap();
    let (loaded, problems) = parse_tools(&path, &saved);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].id, "fmt");
    assert_eq!(loaded[0].name, "Format");
    assert_eq!(loaded[0].run.command, "jq");
    assert_eq!(loaded[0].run.args, [".", "--indent", "2"]);
    assert_eq!(loaded[0].run.cwd.as_deref(), Some("${project:root}"));
    assert_eq!(loaded[0].run.env, [("A".to_owned(), "1".to_owned())]);
    assert!(loaded[0].shell);
    assert!(loaded[0].terminal);
    assert_eq!(loaded[0].output, CommandOutput::ReplaceSelection);
    assert_eq!(loaded[0].save, CommandSave::File);
    assert_eq!(loaded[0].confirm.as_deref(), Some("Run?"));
    assert_eq!(loaded[0].menus.len(), 1);
    assert_eq!(loaded[0].keybindings.len(), 1);
    assert_eq!(loaded[0].buttons.len(), 1);
    let loaded_file = parse_tools_loaded(&path, &saved);
    assert_eq!(loaded_file.disabled, ["off"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rejects_invalid_tool_without_overwriting() {
    let dir = temp_dir("invalid");
    let path = dir.join("tools.json");
    let (mut tools, _) = parse(r#"{"tools":[{"id":"ok","command":"true"}]}"#);
    write_tools(&path, &tools, &[]).unwrap();
    let original = std::fs::read_to_string(&path).unwrap();
    tools[0].run.command.clear();
    assert!(write_tools(&path, &tools, &[]).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn saves_project_tools_under_winc_directory() {
    let root = temp_dir("project");
    let (tools, _) = parse(r#"{"tools":[{"id":"ok","command":"true"}]}"#);
    save_project_tools(&root, &tools, &["off".to_owned()]).unwrap();
    let path = project_tools_path(&root);
    assert!(path.ends_with(".winc/tools.json"));
    let (loaded, problems) = parse_tools(&path, &std::fs::read_to_string(&path).unwrap());
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(loaded[0].id, "ok");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn args_are_split_on_spaces_with_quotes_like_idea() {
    assert_eq!(
        shell_split("-c \"ls -al\""),
        vec!["-c".to_owned(), "ls -al".to_owned()]
    );
    assert_eq!(
        shell_split("run --flag 'a b' plain"),
        vec![
            "run".to_owned(),
            "--flag".to_owned(),
            "a b".to_owned(),
            "plain".to_owned()
        ]
    );
    assert_eq!(shell_join("ls -al"), "'ls -al'");
    assert_eq!(shell_join("plain"), "plain");
    // 配置里写成单个带引号的参数，加载后自动拆开（对齐 IDEA 的 Arguments 语义）。
    let (tools, problems) = parse_tools(
        Path::new("/tmp/tools.json"),
        r#"{"tools":[{"id":"t","command":"bash","args":["-c \"ls -al\""]}]}"#,
    );
    assert!(problems.is_empty());
    assert_eq!(tools[0].run.args, ["-c".to_owned(), "ls -al".to_owned()]);
}
