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
    assert_eq!(tools[0].output, CommandOutput::Open {
        path: "${file:dir}/out.txt".to_owned(),
    });
    assert_eq!(
        tools[0].when.platforms,
        Some(Platforms::default().with(Platform::Windows))
    );
    assert_eq!(tools[0].when.file_names, Some(vec!["*.txt".to_owned()]));
    assert_eq!(
        tools[1].output,
        CommandOutput::NewDocument {
            language: Some("markdown".to_owned())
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
        merged.tools.iter().map(|tool| tool.id.as_str()).collect::<Vec<_>>(),
        ["a", "c"]
    );
    assert_eq!(merged.tools[0].run.command, "project-a");
    assert!(merged.project_ids.contains("a"));
    assert!(merged.project_ids.contains("c"));
    assert!(!merged.project_ids.contains("b"));
}

#[test]
fn approval_changes_when_any_runtime_field_changes() {
    let parse_one = |source: &str| parse_tools(Path::new("/tmp/tools.json"), source).0.remove(0);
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
    assert_eq!(tool.menus[0].target, KeybindingTarget::Command("winc.external-tools.fmt".to_owned()));
    assert_eq!(tool.keybindings.len(), 1);
    assert_eq!(tool.keybindings[0].key, "ctrl+alt+f");
    assert_eq!(tool.keybindings[0].target, KeybindingTarget::Command("winc.external-tools.fmt".to_owned()));
    assert_eq!(tool.buttons.len(), 1);
    assert_eq!(tool.buttons[0].location, ButtonLocation::Toolbar);
    assert_eq!(tool.buttons[0].title, "Format");
}
