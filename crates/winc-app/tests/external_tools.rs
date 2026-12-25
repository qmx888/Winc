//! 外部工具的端到端配置、审批哈希与 IDEA 宏回归。

use std::path::{Path, PathBuf};

use winc_config::external::{LoadedTools, merge_tools, parse_tools};
use winc_config::plugin::{ContextVariable, Reference, references, substitute};

fn parse(
    source: &str,
) -> (
    Vec<winc_config::external::ExternalTool>,
    Vec<winc_config::ConfigProblem>,
) {
    parse_tools(Path::new("/tmp/tools.json"), source)
}

#[test]
fn project_tool_overrides_disables_and_changes_approval() {
    let (global_tools, global_problems) = parse(
        r#"{"tools":[{"id":"fmt","command":"global-fmt"},{"id":"lint","command":"global-lint"}]}"#,
    );
    assert!(global_problems.is_empty());
    let project = LoadedTools {
        tools: parse(r#"{"tools":[{"id":"fmt","command":"project-fmt","args":["--check"]}]}"#).0,
        disabled: vec!["lint".to_owned()],
        problems: Vec::new(),
    };
    let global = LoadedTools {
        tools: global_tools,
        disabled: Vec::new(),
        problems: global_problems,
    };
    let merged = merge_tools(
        global,
        Some(project),
        Some(PathBuf::from("/project/.winc/tools.json")),
    );
    assert_eq!(merged.tools.len(), 1);
    assert_eq!(merged.tools[0].id, "fmt");
    assert_eq!(merged.tools[0].run.command, "project-fmt");
    assert!(merged.project_ids.contains("fmt"));

    let changed = parse(r#"{"tools":[{"id":"fmt","command":"project-fmt","args":["--write"]}]}"#)
        .0
        .remove(0);
    assert_ne!(merged.tools[0].approval(), changed.approval());
}

#[test]
fn idea_macros_substitute_and_unknown_macros_stay_literal() {
    let text = "$FilePath$|$LineNumber$|$Unknown$|$ProjectName$";
    let output = substitute(text, |reference| match reference {
        Reference::Context(ContextVariable::FilePath) => Some("/project/src/main.rs".to_owned()),
        Reference::Context(ContextVariable::FileLine) => Some("12".to_owned()),
        Reference::Context(ContextVariable::ProjectName) => Some("project".to_owned()),
        _ => None,
    })
    .unwrap();
    assert_eq!(output, "/project/src/main.rs|12|$Unknown$|project");
    assert!(references("$Prompt$").any(|(_, reference)| reference == Some(Reference::Prompt)));
}

#[test]
fn tools_locale_has_confirmation_and_page_keys() {
    assert!(winc_i18n::t!("external-tool-confirm", name = "fmt").contains("fmt"));
    assert!(!winc_i18n::t!("settings-page-tools").is_empty());
}
