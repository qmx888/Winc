//! 把外部工具配置转换为插件命令，复用现有执行、菜单和命令面板链路。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use winc_config::external::{ExternalTool, approval_key, load_global_tools, load_merged_tools};
use winc_config::plugin::{self, ContextVariable, Platform, Reference, When};

use super::{Contributions, PluginCommand, command_references};
use crate::app::plugins::interface;

static GLOBAL_COMMANDS: OnceLock<Vec<PluginCommand>> = OnceLock::new();

/// 读取全局外部工具并转换为插件命令。
pub(super) fn global_commands() -> &'static [PluginCommand] {
    GLOBAL_COMMANDS
        .get_or_init(|| {
            let (tools, _problems) = load_global_tools();
            tools
                .iter()
                .enumerate()
                .map(|(row, tool)| command_from(tool, row, false, None))
                .collect()
        })
        .as_slice()
}

/// 把全局外部工具加入已收集的贡献，返回读取配置时遇到的问题。
pub(super) fn append(
    out: &mut Contributions,
    _platform: Option<Platform>,
    root: Option<&Path>,
) -> Vec<String> {
    let merged = load_merged_tools(root);
    for (row, tool) in merged.tools.iter().enumerate() {
        let entry = command_from(
            tool,
            row,
            merged.project_ids.contains(&tool.id),
            root,
        );
        let id = entry.id.clone();
        let index = out.commands.len();
        out.commands.push(entry);
        out.command_ids.entry(id).or_default().push(index);
    }
    merged.problems.iter().map(ToString::to_string).collect()
}

fn command_from(
    tool: &ExternalTool,
    row: usize,
    from_project: bool,
    root: Option<&Path>,
) -> PluginCommand {
    let command = plugin::Command {
        id: tool.id.clone(),
        run: tool.run.clone(),
        shell: tool.shell,
        terminal: tool.terminal,
        platforms: tool.platforms,
        stdin: tool.stdin,
        output: tool.output.clone(),
        save: tool.save,
        problem_patterns: Vec::new(),
        run_on_save: None,
        when: tool.when.clone(),
        confirm: tool.confirm.clone(),
        requires: Vec::new(),
    };
    let references: Vec<Reference<'_>> = command_references(&command).collect();
    let has = |predicate: &dyn Fn(&Reference<'_>) -> bool| references.iter().any(predicate);
    let context = |variable: ContextVariable| {
        has(&|reference| matches!(reference, Reference::Context(value) if *value == variable))
    };
    let mut git_variables = Vec::new();
    for reference in &references {
        if let Reference::Context(variable) = reference
            && variable.is_git()
            && !git_variables.contains(variable)
        {
            git_variables.push(*variable);
        }
    }
    let nearest: Vec<String> = references
        .iter()
        .filter_map(|reference| match reference {
            Reference::Nearest(name) => Some((*name).to_owned()),
            _ => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let project_approval = if from_project {
        root.map(|root| (approval_key(root, &tool.id), tool.approval()))
    } else {
        None
    };
    PluginCommand {
        plugin_id: "winc.external-tools".to_owned(),
        project_approval,
        row,
        id: format!("winc.external-tools.{}", tool.id),
        source: Arc::from(if from_project {
            "External Tools (Project)"
        } else {
            "External Tools"
        }),
        command: command.clone(),
        inputs: Vec::new(),
        values: BTreeMap::new(),
        setting_arguments: BTreeMap::new(),
        whole_settings: BTreeSet::new(),
        auto_settings: BTreeMap::new(),
        path_settings: BTreeSet::new(),
        secret_settings: BTreeSet::new(),
        platforms: tool.platforms,
        broad: true,
        needs_file: has(&|reference| {
            matches!(
                reference,
                Reference::Context(
                    ContextVariable::FilePath
                        | ContextVariable::FileDir
                        | ContextVariable::FilePathRelativeToProjectRoot
                        | ContextVariable::FileDirRelativeToProjectRoot
                )
                    | Reference::Nearest(_)
            )
        }),
        needs_targets: has(&|reference| {
            matches!(
                reference,
                Reference::Context(ContextVariable::FilesPaths | ContextVariable::FilesNames)
            )
        }),
        needs_name: has(&|reference| {
            matches!(
                reference,
                Reference::Context(
                    ContextVariable::FileName
                        | ContextVariable::FileStem
                        | ContextVariable::FileExtension
                )
            )
        }),
        needs_root: context(ContextVariable::ProjectRoot)
            || context(ContextVariable::FilePathRelativeToProjectRoot)
            || context(ContextVariable::FileDirRelativeToProjectRoot)
            || context(ContextVariable::ProjectName),
        needs_line: has(&|reference| {
            matches!(reference, Reference::Context(value) if value.is_position())
        }),
        needs_selection: context(ContextVariable::SelectionText),
        needs_host_os: context(ContextVariable::HostOs),
        needs_host_arch: context(ContextVariable::HostArch),
        git_variables,
        plugin_dir: None,
        nearest,
        required: Default::default(),
        bins: None,
        when: (command.when != When::default())
            .then(|| interface::Conditions::new(&command.when, true)),
        save_when: None,
    }
}