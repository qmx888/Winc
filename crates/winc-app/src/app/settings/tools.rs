//! 外部工具的设置状态与操作。
//!
//! 新建与编辑使用「插件输入」模态对话框（对齐 IDEA 的 Create Tool 对话框）：字段在对话框中
//! 填写，命令与工作目录的输入框带「插入变量」按钮；确认后写回配置文件并刷新命令。
//! 列表行的右键菜单提供编辑、复制、删除、禁用、测试运行与打开配置。

use super::*;
use winc_config::external::{self, ExternalTool};
use winc_config::plugin::{Input, InputType};
use winc_layout::{ToolAction, ToolRowListed, ToolScope};

use crate::app::plugins::inputs::input_field;
use crate::app::plugins::inputs::{PluginInputField, PluginInputMode};

/// 工具列表中的一条记录，与 `Listed.tools` 的下标一一对应。
#[derive(Debug, Clone)]
pub struct ToolEntry {
    /// 所属范围。
    pub scope: ToolScope,
    /// 工具标识。
    pub id: String,
}

/// 对话框中正在编辑的工具草稿。
#[derive(Debug, Clone)]
pub struct ToolDraft {
    /// 编辑前的工具标识；新建时为 `None`。
    pub original_id: Option<String>,
    /// 所属范围。
    pub scope: ToolScope,
    /// 草稿内容。
    pub tool: ExternalTool,
}

/// 工具设置页的应用状态。
#[derive(Debug, Default)]
pub struct ToolsState {
    /// 全局启用的工具。
    pub global: Vec<ExternalTool>,
    /// 全局禁用的标识。
    pub global_disabled: Vec<String>,
    /// 项目启用的工具与禁用标识。
    pub project: Option<(Vec<ExternalTool>, Vec<String>)>,
    /// 当前项目根目录。
    pub root: Option<PathBuf>,
    /// 列表行与存储的对应关系。
    pub entries: Vec<ToolEntry>,
    /// 配置问题文字。
    pub problems: Vec<String>,
    /// 变量菜单插入的目标字段（对话框中的字段序号）。
    pub macro_field: Option<usize>,
    /// 对话框正在编辑的草稿。
    pub draft: Option<ToolDraft>,
}

fn blank_tool(id: String) -> ExternalTool {
    ExternalTool {
        id: id.clone(),
        name: id,
        run: winc_config::RunConfig::default(),
        shell: false,
        terminal: false,
        platforms: winc_config::plugin::Platforms::ALL,
        stdin: Default::default(),
        output: Default::default(),
        save: Default::default(),
        confirm: None,
        when: Default::default(),
        menus: Vec::new(),
        keybindings: Vec::new(),
        buttons: Vec::new(),
    }
}

fn unique_id(existing: Vec<String>, base: &str) -> String {
    if !existing.iter().any(|id| id == base) {
        return base.to_owned();
    }
    for n in 2..1000 {
        let candidate = format!("{base}-{n}");
        if !existing.iter().any(|id| id == &candidate) {
            return candidate;
        }
    }
    format!("{base}-copy")
}

fn command_detail(tool: &ExternalTool) -> String {
    let mut parts = vec![tool.run.command.clone()];
    parts.extend(tool.run.args.iter().cloned());
    parts.join(" ")
}

impl App {
    /// 重新读取全局与项目工具配置并刷新工具设置页的行。
    pub(in crate::app) fn refresh_tools(&mut self) {
        let root = self.editor.root().map(Path::to_path_buf);
        let merged = external::load_merged_tools(root.as_deref());
        let loaded_global = external::load_global_tools_loaded();
        let global = loaded_global.tools.clone();
        let project = root.as_deref().map(|root| {
            let loaded = external::load_project_tools(root);
            (loaded.tools, loaded.disabled)
        });
        self.settings.tools.global = global;
        self.settings.tools.global_disabled = loaded_global.disabled.clone();
        self.settings.tools.project = project;
        self.settings.tools.root = root;
        self.settings.tools.problems = merged
            .problems
            .iter()
            .map(|problem| problem.message.clone())
            .collect();

        let mut entries = Vec::new();
        let mut rows = Vec::new();
        for tool in &self.settings.tools.global {
            entries.push(ToolEntry {
                scope: ToolScope::Global,
                id: tool.id.clone(),
            });
            rows.push(ToolRowListed {
                id: tool.id.clone(),
                name: tool.name.clone(),
                scope: ToolScope::Global,
                detail: command_detail(tool),
                enabled: true,
            });
        }
        for id in &self.settings.tools.global_disabled {
            entries.push(ToolEntry {
                scope: ToolScope::Global,
                id: id.clone(),
            });
            rows.push(ToolRowListed {
                id: id.clone(),
                name: id.clone(),
                scope: ToolScope::Global,
                detail: String::new(),
                enabled: false,
            });
        }
        if let Some((tools, disabled)) = &self.settings.tools.project {
            for tool in tools {
                entries.push(ToolEntry {
                    scope: ToolScope::Project,
                    id: tool.id.clone(),
                });
                rows.push(ToolRowListed {
                    id: tool.id.clone(),
                    name: tool.name.clone(),
                    scope: ToolScope::Project,
                    detail: command_detail(tool),
                    enabled: true,
                });
            }
            for id in disabled {
                entries.push(ToolEntry {
                    scope: ToolScope::Project,
                    id: id.clone(),
                });
                rows.push(ToolRowListed {
                    id: id.clone(),
                    name: id.clone(),
                    scope: ToolScope::Project,
                    detail: String::new(),
                    enabled: false,
                });
            }
        }
        self.settings.tools.entries = entries;
        self.settings.listed.tools = rows;
        self.settings.listed.tool_problems = self.settings.tools.problems.clone();
        self.settings.cache = None;
    }

    /// 打开工具设置页时刷新数据。
    pub(in crate::app) fn tools_page_opened(&mut self) {
        self.refresh_tools();
    }

    fn tool_entries_for(&self, scope: ToolScope) -> Vec<String> {
        self.settings
            .tools
            .entries
            .iter()
            .filter(|entry| entry.scope == scope)
            .map(|entry| entry.id.clone())
            .collect()
    }

    /// 打开新建工具的对话框。
    pub(in crate::app) fn new_tool_dialog(&mut self, scope: ToolScope) {
        if scope == ToolScope::Project && self.settings.tools.root.is_none() {
            self.show_settings_error(t!("settings-tools-project-required"));
            return;
        }
        let ids = self.tool_entries_for(scope);
        let id = unique_id(ids, "tool");
        let draft = ToolDraft {
            original_id: None,
            scope,
            tool: blank_tool(id),
        };
        self.open_tool_dialog(draft);
    }

    /// 打开编辑工具的对话框。
    pub(in crate::app) fn edit_tool_dialog(&mut self, index: usize) {
        let Some(entry) = self.settings.tools.entries.get(index).cloned() else {
            return;
        };
        let tool = match entry.scope {
            ToolScope::Global => self
                .settings
                .tools
                .global
                .iter()
                .find(|tool| tool.id == entry.id)
                .cloned(),
            ToolScope::Project => self
                .settings
                .tools
                .project
                .as_ref()
                .and_then(|(tools, _)| tools.iter().find(|tool| tool.id == entry.id).cloned()),
        };
        let Some(tool) = tool else {
            return;
        };
        let draft = ToolDraft {
            original_id: Some(entry.id),
            scope: entry.scope,
            tool,
        };
        self.open_tool_dialog(draft);
    }

    /// 打开新建（编辑）工具的模态对话框：字段与 IDEA 的 Create Tool 对话框相同。
    fn open_tool_dialog(&mut self, draft: ToolDraft) {
        let title = match &draft.original_id {
            Some(_) => t!("settings-tools-dialog-edit").to_owned(),
            None => t!("settings-tools-dialog-new").to_owned(),
        };
        let fields = tool_dialog_fields(&draft.tool);
        let project = self.editor.root().map(Path::to_path_buf);
        self.settings.tools.draft = Some(draft.clone());
        self.show_plugin_input_dialog(
            "winc.external-tools".to_owned(),
            t!("settings-tools-title").to_owned(),
            title,
            PluginInputMode::ToolEdit(Box::new(draft)),
            project,
            None,
            fields,
            false,
            false,
        );
    }

    /// 应用对话框提交的工具内容：写回草稿并保存到配置文件。
    pub(in crate::app) fn tool_dialog_submitted(
        &mut self,
        mut draft: Box<ToolDraft>,
        values: &std::collections::BTreeMap<String, crate::app::plugins::inputs::ResolvedInput>,
    ) {
        let text = |key: &str| {
            values
                .get(key)
                .map(|item| item.substituted.clone())
                .unwrap_or_default()
        };
        let flag = |key: &str| {
            values
                .get(key)
                .and_then(|item| item.json.as_bool())
                .unwrap_or(false)
        };
        let choice = |key: &str| text(key);
        let lines = |key: &str| {
            text(key)
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        draft.tool.name = text("name");
        draft.tool.run.command = text("command");
        draft.tool.run.args = lines("args");
        draft.tool.run.cwd =
            (!text("cwd").trim().is_empty()).then(|| text("cwd").trim().to_owned());
        draft.tool.run.env = lines("env")
            .iter()
            .filter_map(|line| line.split_once('='))
            .map(|(key, value)| (key.trim().to_owned(), value.to_owned()))
            .filter(|(key, _)| !key.is_empty())
            .collect();
        draft.tool.run.name = draft.tool.name.clone();
        draft.tool.shell = flag("shell");
        draft.tool.terminal = flag("terminal");
        draft.tool.stdin = match choice("stdin").as_str() {
            "selection" => winc_config::plugin::CommandStdin::Selection,
            "document" => winc_config::plugin::CommandStdin::Document,
            _ => winc_config::plugin::CommandStdin::None,
        };
        draft.tool.output = match choice("output").as_str() {
            "notifyPlain" => winc_config::plugin::CommandOutput::NotifyPlain,
            "popup" => winc_config::plugin::CommandOutput::Popup,
            "clipboard" => winc_config::plugin::CommandOutput::Clipboard,
            "insert" => winc_config::plugin::CommandOutput::Insert,
            "replaceSelection" => winc_config::plugin::CommandOutput::ReplaceSelection,
            "replaceDocument" => winc_config::plugin::CommandOutput::ReplaceDocument,
            _ => winc_config::plugin::CommandOutput::Notify,
        };
        draft.tool.save = match choice("save").as_str() {
            "file" => winc_config::plugin::CommandSave::File,
            "all" => winc_config::plugin::CommandSave::All,
            _ => winc_config::plugin::CommandSave::None,
        };
        let confirm = text("confirm").trim().to_owned();
        draft.tool.confirm = (!confirm.is_empty()).then_some(confirm);
        // 工具出现的位置不在对话框里挑选：空的 `menus` 表示自动出现在所有上下文菜单
        // 的「外部工具」组（见 `interface.rs`），配置文件里的 `menus` 是手动覆盖。
        self.settings.tools.draft = Some(*draft.clone());
        let draft = *draft;
        if draft.tool.id.trim().is_empty() || draft.tool.run.command.trim().is_empty() {
            self.show_settings_error(t!("settings-tools-save-failed"));
            return;
        }
        if !self.apply_draft(&draft) {
            self.show_settings_error(t!("settings-tools-save-failed"));
            return;
        }
        if self.save_scope(draft.scope) {
            self.refresh_tools();
            self.refresh_plugins();
            self.notify(NoticeKind::Info, t!("settings-tools-saved"));
        } else {
            self.refresh_tools();
        }
    }

    fn apply_draft(&mut self, draft: &ToolDraft) -> bool {
        let tool = draft.tool.clone();
        let original = draft.original_id.clone();
        let update = |tools: &mut Vec<ExternalTool>, disabled: &mut Vec<String>| -> bool {
            if let Some(original) = &original {
                if let Some(slot) = tools.iter_mut().find(|tool| &tool.id == original) {
                    *slot = tool.clone();
                } else if !tools.iter().any(|item| item.id == tool.id) {
                    tools.push(tool.clone());
                } else {
                    return false;
                }
            } else if tools.iter().any(|item| item.id == tool.id) {
                return false;
            } else {
                tools.push(tool.clone());
            }
            disabled.retain(|id| id != &tool.id);
            true
        };
        match draft.scope {
            ToolScope::Global => update(
                &mut self.settings.tools.global,
                &mut self.settings.tools.global_disabled,
            ),
            ToolScope::Project => {
                let Some((tools, disabled)) = &mut self.settings.tools.project else {
                    return false;
                };
                update(tools, disabled)
            }
        }
    }

    fn save_scope(&mut self, scope: ToolScope) -> bool {
        let (tools, disabled, path) = match scope {
            ToolScope::Global => (
                self.settings.tools.global.clone(),
                self.settings.tools.global_disabled.clone(),
                external::global_tools_path(),
            ),
            ToolScope::Project => match &self.settings.tools.project {
                Some((tools, disabled)) => (
                    tools.clone(),
                    disabled.clone(),
                    self.settings
                        .tools
                        .root
                        .as_deref()
                        .map(external::project_tools_path),
                ),
                None => (Vec::new(), Vec::new(), None),
            },
        };
        let Some(path) = path else {
            self.show_settings_error(t!("settings-tools-save-failed"));
            return false;
        };
        match external::write_tools(&path, &tools, &disabled) {
            Ok(()) => true,
            Err(error) => {
                self.show_settings_error(&error);
                false
            }
        }
    }

    /// 处理工具设置页动作：新建全局或项目工具。
    pub(in crate::app) fn tool_action(&mut self, action: ToolAction) {
        match action {
            ToolAction::NewGlobal => self.new_tool_dialog(ToolScope::Global),
            ToolAction::NewProject => self.new_tool_dialog(ToolScope::Project),
        }
    }

    /// 复制列表中第 `index` 个工具：以新的标识保存一份副本。
    pub(in crate::app) fn copy_tool(&mut self, index: usize) {
        let Some(entry) = self.settings.tools.entries.get(index).cloned() else {
            return;
        };
        let mut tool = match entry.scope {
            ToolScope::Global => self
                .settings
                .tools
                .global
                .iter()
                .find(|tool| tool.id == entry.id)
                .cloned(),
            ToolScope::Project => self
                .settings
                .tools
                .project
                .as_ref()
                .and_then(|(tools, _)| tools.iter().find(|tool| tool.id == entry.id).cloned()),
        }
        .unwrap_or_else(|| blank_tool(entry.id.clone()));
        let ids = self.tool_entries_for(entry.scope);
        tool.id = unique_id(ids, &format!("{}-copy", tool.id));
        tool.run.name = format!("{} copy", tool.name);
        let draft = ToolDraft {
            original_id: None,
            scope: entry.scope,
            tool,
        };
        if self.apply_draft(&draft) && self.save_scope(draft.scope) {
            self.refresh_tools();
            self.refresh_plugins();
        }
        self.request_redraw();
    }

    /// 删除列表中第 `index` 个工具。
    pub(in crate::app) fn delete_tool(&mut self, index: usize) {
        let Some(entry) = self.settings.tools.entries.get(index).cloned() else {
            return;
        };
        match entry.scope {
            ToolScope::Global => {
                self.settings
                    .tools
                    .global
                    .retain(|tool| tool.id != entry.id);
                self.settings
                    .tools
                    .global_disabled
                    .retain(|item| item != &entry.id);
            }
            ToolScope::Project => {
                if let Some((tools, disabled)) = &mut self.settings.tools.project {
                    tools.retain(|tool| tool.id != entry.id);
                    disabled.retain(|item| item != &entry.id);
                }
            }
        }
        if self.save_scope(entry.scope) {
            self.refresh_tools();
            self.refresh_plugins();
        }
        self.request_redraw();
    }

    /// 切换列表中第 `index` 个工具的启用状态：禁用的工具以 `disabled: true` 记录在配置中。
    pub(in crate::app) fn toggle_tool(&mut self, index: usize, enable: bool) {
        let Some(entry) = self.settings.tools.entries.get(index).cloned() else {
            return;
        };
        let enabled = match entry.scope {
            ToolScope::Global => self
                .settings
                .tools
                .global
                .iter()
                .any(|tool| tool.id == entry.id),
            ToolScope::Project => self
                .settings
                .tools
                .project
                .as_ref()
                .is_some_and(|(tools, _)| tools.iter().any(|tool| tool.id == entry.id)),
        };
        if !enable && !enabled {
            return;
        }
        if enable && enabled {
            return;
        }
        if !enable {
            match entry.scope {
                ToolScope::Global => {
                    self.settings
                        .tools
                        .global
                        .retain(|tool| tool.id != entry.id);
                    if !self.settings.tools.global_disabled.contains(&entry.id) {
                        self.settings.tools.global_disabled.push(entry.id.clone());
                    }
                }
                ToolScope::Project => {
                    if let Some((tools, disabled)) = &mut self.settings.tools.project {
                        tools.retain(|tool| tool.id != entry.id);
                        disabled.push(entry.id.clone());
                    }
                }
            }
        } else {
            // 重新启用需要完整的工具内容；禁用项只存了标识，先打开编辑对话框重建。
            let draft = ToolDraft {
                original_id: None,
                scope: entry.scope,
                tool: blank_tool(entry.id.clone()),
            };
            self.settings
                .tools
                .global_disabled
                .retain(|id| id != &entry.id);
            if let Some((_, disabled)) = &mut self.settings.tools.project {
                disabled.retain(|id| id != &entry.id);
            }
            self.settings.tools.draft = Some(draft.clone());
            self.open_tool_dialog(draft);
            return;
        }
        if self.save_scope(entry.scope) {
            self.refresh_tools();
            self.refresh_plugins();
        }
        self.request_redraw();
    }

    /// 测试运行列表中第 `index` 个工具。
    pub(in crate::app) fn test_tool(&mut self, index: usize) {
        let Some(entry) = self.settings.tools.entries.get(index).cloned() else {
            return;
        };
        let command_id = format!("winc.external-tools.{}", entry.id);
        self.run_plugin_command_by_id(&command_id);
        self.request_redraw();
    }

    /// 打开工具配置文件：不存在时先写当前内容。
    pub(in crate::app) fn open_tool_config(&mut self, index: Option<usize>) {
        let scope = index
            .and_then(|index| self.settings.tools.entries.get(index))
            .map(|entry| entry.scope)
            .unwrap_or(ToolScope::Global);
        let path = match scope {
            ToolScope::Global => external::global_tools_path(),
            ToolScope::Project => self
                .settings
                .tools
                .root
                .as_deref()
                .map(external::project_tools_path),
        };
        let Some(path) = path else {
            self.show_settings_error(t!("settings-tools-project-required"));
            return;
        };
        if !winc_backend::fs::exists(&path) {
            let (tools, disabled) = match scope {
                ToolScope::Global => (
                    self.settings.tools.global.clone(),
                    self.settings.tools.global_disabled.clone(),
                ),
                ToolScope::Project => self
                    .settings
                    .tools
                    .project
                    .clone()
                    .unwrap_or_else(|| (Vec::new(), Vec::new())),
            };
            if let Err(error) = external::write_tools(&path, &tools, &disabled) {
                self.show_settings_error(&error);
                return;
            }
        }
        self.open_path(&path);
    }

    /// 把选中的变量插入对话框中第 `field` 个字段的输入框光标处。
    pub(in crate::app) fn insert_tool_dialog_variable(&mut self, field: usize, variable: &str) {
        let Some(dialog) = self.overlays.plugin_input.as_mut() else {
            return;
        };
        let Some(item) = dialog.fields.get_mut(field) else {
            return;
        };
        item.text.insert(variable);
        item.show_error = true;
        crate::app::plugins::inputs::validate_field(item, None);
        self.request_redraw();
    }
}

/// 按草稿构建工具对话框的字段，与 IDEA 的 Create Tool 对话框一致。
fn tool_dialog_fields(tool: &ExternalTool) -> Vec<PluginInputField> {
    let text = |key: &'static str,
                title: &'static str,
                value: String,
                required: bool,
                description: &'static str| Input {
        key: key.to_owned(),
        title: title.to_owned(),
        description: description.to_owned(),
        kind: InputType::Text,
        default: Some(winc_config::Json::String(value)),
        required,
        remember: false,
        placeholder: String::new(),
        constraints: Default::default(),
        options: Vec::new(),
        option_labels: Vec::new(),
        extensions: Vec::new(),
        flag: None,
        discover: None,
    };
    let multiline =
        |key: &'static str, title: &'static str, value: String, description: &'static str| Input {
            key: key.to_owned(),
            title: title.to_owned(),
            description: description.to_owned(),
            kind: InputType::Text,
            default: Some(winc_config::Json::String(value)),
            required: false,
            remember: false,
            placeholder: String::new(),
            constraints: Default::default(),
            options: Vec::new(),
            option_labels: Vec::new(),
            extensions: Vec::new(),
            flag: None,
            discover: None,
        };
    let choice = |key: &'static str,
                  title: &'static str,
                  value: &str,
                  options: &[&str],
                  labels: Vec<String>| Input {
        key: key.to_owned(),
        title: title.to_owned(),
        description: String::new(),
        kind: InputType::Choice,
        default: Some(winc_config::Json::String(value.to_owned())),
        required: false,
        remember: false,
        placeholder: String::new(),
        constraints: Default::default(),
        options: options.iter().map(|option| (*option).to_owned()).collect(),
        option_labels: labels,
        extensions: Vec::new(),
        flag: None,
        discover: None,
    };
    let boolean = |key: &'static str, title: &'static str, value: bool| Input {
        key: key.to_owned(),
        title: title.to_owned(),
        description: String::new(),
        kind: InputType::Boolean,
        default: Some(winc_config::Json::Bool(value)),
        required: false,
        remember: false,
        placeholder: String::new(),
        constraints: Default::default(),
        options: Vec::new(),
        option_labels: Vec::new(),
        extensions: Vec::new(),
        flag: None,
        discover: None,
    };
    let fields = vec![
        text(
            "name",
            t!("settings-tools-field-name"),
            tool.name.clone(),
            true,
            "",
        ),
        text(
            "command",
            t!("settings-tools-field-command"),
            tool.run.command.clone(),
            true,
            t!("settings-tools-desc-command"),
        ),
        multiline(
            "args",
            t!("settings-tools-field-args"),
            tool.run
                .args
                .iter()
                .map(|arg| winc_config::external::shell_join(arg))
                .collect::<Vec<_>>()
                .join("\n"),
            t!("settings-tools-desc-args"),
        ),
        text(
            "cwd",
            t!("settings-tools-field-cwd"),
            tool.run.cwd.clone().unwrap_or_default(),
            false,
            t!("settings-tools-desc-cwd"),
        ),
        multiline(
            "env",
            t!("settings-tools-field-env"),
            tool.run
                .env
                .iter()
                .map(|(key, value)| format!("{key}={value}"))
                .collect::<Vec<_>>()
                .join("\n"),
            t!("settings-tools-desc-env"),
        ),
        boolean("shell", t!("settings-tools-field-shell"), tool.shell),
        boolean(
            "terminal",
            t!("settings-tools-field-terminal"),
            tool.terminal,
        ),
        choice(
            "stdin",
            t!("settings-tools-field-stdin"),
            match tool.stdin {
                winc_config::plugin::CommandStdin::None => "none",
                winc_config::plugin::CommandStdin::Selection
                | winc_config::plugin::CommandStdin::SelectionJson => "selection",
                winc_config::plugin::CommandStdin::Document
                | winc_config::plugin::CommandStdin::CodeBlockJson => "document",
            },
            &["none", "selection", "document"],
            vec![
                t!("settings-tools-stdin-none").to_owned(),
                t!("settings-tools-stdin-selection").to_owned(),
                t!("settings-tools-stdin-document").to_owned(),
            ],
        ),
        choice(
            "output",
            t!("settings-tools-field-output"),
            match &tool.output {
                winc_config::plugin::CommandOutput::Notify => "notify",
                winc_config::plugin::CommandOutput::NotifyPlain => "notifyPlain",
                winc_config::plugin::CommandOutput::Popup => "popup",
                winc_config::plugin::CommandOutput::Clipboard => "clipboard",
                winc_config::plugin::CommandOutput::Insert => "insert",
                winc_config::plugin::CommandOutput::ReplaceSelection
                | winc_config::plugin::CommandOutput::ReplaceSelectionAndKeep => "replaceSelection",
                winc_config::plugin::CommandOutput::ReplaceDocument => "replaceDocument",
                _ => "notify",
            },
            &[
                "notify",
                "notifyPlain",
                "popup",
                "clipboard",
                "insert",
                "replaceSelection",
                "replaceDocument",
            ],
            vec![
                t!("settings-tools-output-notify").to_owned(),
                t!("settings-tools-output-notify-plain").to_owned(),
                t!("settings-tools-output-popup").to_owned(),
                t!("settings-tools-output-clipboard").to_owned(),
                t!("settings-tools-output-insert").to_owned(),
                t!("settings-tools-output-replace-selection").to_owned(),
                t!("settings-tools-output-replace-document").to_owned(),
            ],
        ),
        choice(
            "save",
            t!("settings-tools-field-save"),
            match tool.save {
                winc_config::plugin::CommandSave::None => "none",
                winc_config::plugin::CommandSave::File => "file",
                winc_config::plugin::CommandSave::All => "all",
            },
            &["none", "file", "all"],
            vec![
                t!("settings-tools-save-none").to_owned(),
                t!("settings-tools-save-file").to_owned(),
                t!("settings-tools-save-all").to_owned(),
            ],
        ),
        text(
            "confirm",
            t!("settings-tools-field-confirm"),
            tool.confirm.clone().unwrap_or_default(),
            false,
            t!("settings-tools-desc-confirm"),
        ),
    ];
    fields
        .into_iter()
        .map(|spec| {
            let default = spec.default.clone();
            let mut field = input_field(&spec, None, None, default);
            // 文本字段带「插入变量」按钮：点击弹出 IDEA 宏菜单（对齐 IDEA 的 ＋ 按钮）。
            if matches!(
                spec.key.as_str(),
                "command" | "cwd" | "args" | "env" | "confirm"
            ) {
                field.browse = true;
            }
            field
        })
        .collect()
}
