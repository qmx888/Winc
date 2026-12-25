//! 外部工具设置页的状态与操作。

use super::*;
use winc_config::external::{self, ExternalTool};
use winc_layout::{ToolAction, ToolField, ToolRowListed, ToolScope};

/// 工具列表中的一条记录，与 `Listed.tools` 的下标一一对应。
#[derive(Debug, Clone)]
pub struct ToolEntry {
    /// 所属范围。
    pub scope: ToolScope,
    /// 工具标识。
    pub id: String,
}

/// 正在编辑的工具草稿。
#[derive(Debug, Clone)]
pub struct ToolDraft {
    /// 编辑前的工具标识；新建时为 `None`。
    pub original_id: Option<String>,
    /// 所属范围。
    pub scope: ToolScope,
    /// 草稿内容。
    pub tool: ExternalTool,
}

impl ToolDraft {
    /// 返回字段当前文字。
    pub fn field_text(&self, field: ToolField) -> String {
        match field {
            ToolField::Name => self.tool.name.clone(),
            ToolField::Command => self.tool.run.command.clone(),
            ToolField::Args => self.tool.run.args.join("\n"),
            ToolField::Cwd => self.tool.run.cwd.clone().unwrap_or_default(),
            ToolField::Env => self
                .tool
                .run
                .env
                .iter()
                .map(|(key, value)| format!("{key}={value}"))
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }

    /// 写入字段文字。
    pub fn set_field(&mut self, field: ToolField, text: &str) {
        match field {
            ToolField::Name => self.tool.name = text.to_owned(),
            ToolField::Command => self.tool.run.command = text.to_owned(),
            ToolField::Args => {
                self.tool.run.args = text
                    .lines()
                    .filter(|line| !line.is_empty())
                    .map(str::to_owned)
                    .collect();
            }
            ToolField::Cwd => {
                self.tool.run.cwd = (!text.is_empty()).then(|| text.to_owned());
            }
            ToolField::Env => {
                self.tool.run.env = text
                    .lines()
                    .filter_map(|line| line.split_once('='))
                    .map(|(key, value)| (key.trim().to_owned(), value.to_owned()))
                    .filter(|(key, _)| !key.is_empty())
                    .collect();
            }
        }
        self.tool.run.name = self.tool.name.clone();
    }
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
    /// 正在编辑的草稿。
    pub draft: Option<ToolDraft>,
    /// 最近聚焦的编辑字段。
    pub active_field: ToolField,
    /// 配置问题文字。
    pub problems: Vec<String>,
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
                draft: false,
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
                draft: false,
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
                    draft: false,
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
                    draft: false,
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
        self.settings.tools.draft = None;
        self.settings.listed.tool_page = None;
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

    fn open_tool_draft(&mut self, draft: ToolDraft) {
        self.settings.tools.active_field = ToolField::Command;
        self.settings.tools.draft = Some(draft);
        self.settings.listed.tool_page = Some(0);
        self.settings.selected = Setting::ToolField(ToolField::Command);
        self.settings.scroll = 0.0;
        self.settings.cache = None;
        self.request_redraw();
    }

    fn close_tool_editor(&mut self) {
        self.settings.tools.draft = None;
        self.settings.listed.tool_page = None;
        self.settings.selected = Setting::ToolAction(ToolAction::NewGlobal);
        self.settings.scroll = 0.0;
        self.refresh_tools();
        self.request_redraw();
    }

    /// 处理工具设置页动作。
    pub(in crate::app) fn tool_action(&mut self, action: ToolAction) {
        match action {
            ToolAction::NewGlobal => {
                let ids = self.tool_entries_for(ToolScope::Global);
                let id = unique_id(ids, "tool");
                let draft = ToolDraft {
                    original_id: None,
                    scope: ToolScope::Global,
                    tool: blank_tool(id),
                };
                self.open_tool_draft(draft);
            }
            ToolAction::NewProject => {
                if self.settings.tools.root.is_none() {
                    self.show_settings_error(t!("settings-tools-project-required"));
                    return;
                }
                let ids = self.tool_entries_for(ToolScope::Project);
                let id = unique_id(ids, "tool");
                let draft = ToolDraft {
                    original_id: None,
                    scope: ToolScope::Project,
                    tool: blank_tool(id),
                };
                self.open_tool_draft(draft);
            }
            ToolAction::Back | ToolAction::Cancel => self.close_tool_editor(),
            ToolAction::Save => self.save_tool_draft(),
            ToolAction::Copy => self.copy_tool_draft(),
            ToolAction::Delete => self.delete_tool_draft(),
            ToolAction::ToggleEnabled => self.toggle_tool_draft(),
            ToolAction::Test => self.test_tool_draft(),
            ToolAction::OpenConfig => self.open_tool_config(),
            ToolAction::InsertVariable(index) => {
                if let Some(variable) = winc_layout::variables::get(index) {
                    self.insert_tool_variable(variable);
                }
            }
        }
    }

    fn insert_tool_variable(&mut self, variable: &str) {
        let field = self.settings.tools.active_field;
        if let Some(draft) = &mut self.settings.tools.draft {
            let text = format!("{}{variable}", draft.field_text(field));
            draft.set_field(field, &text);
        }
        if let Some((setting, text_field)) = &mut self.settings.editing
            && let Setting::ToolField(tool_field) = setting
        {
            let text = format!("{}{variable}", text_field.text());
            text_field.set_text(&text);
            text_field.set_caret(text.len(), false);
            self.settings.tools.active_field = *tool_field;
        }
        self.request_redraw();
    }

    /// 打开工具编辑页。
    pub(in crate::app) fn open_tool_editor(&mut self, index: usize) {
        let Some(entry) = self.settings.tools.entries.get(index).cloned() else {
            return;
        };
        let tools = match entry.scope {
            ToolScope::Global => &self.settings.tools.global,
            ToolScope::Project => match &self.settings.tools.project {
                Some((tools, _)) => tools,
                None => return,
            },
        };
        let tool = tools
            .iter()
            .find(|tool| tool.id == entry.id)
            .cloned()
            .unwrap_or_else(|| blank_tool(entry.id.clone()));
        let draft = ToolDraft {
            original_id: Some(entry.id),
            scope: entry.scope,
            tool,
        };
        self.open_tool_draft(draft);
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

    fn save_tool_draft(&mut self) {
        let Some(draft) = self.settings.tools.draft.clone() else {
            return;
        };
        if draft.tool.id.trim().is_empty() || draft.tool.run.command.trim().is_empty() {
            self.show_settings_error(t!("settings-tools-save-failed"));
            return;
        }
        if !self.apply_draft(&draft) {
            self.show_settings_error(t!("settings-tools-save-failed"));
            return;
        }
        if !self.save_scope(draft.scope) {
            self.refresh_tools();
            return;
        }
        self.settings.tools.draft = None;
        self.settings.listed.tool_page = None;
        self.refresh_tools();
        self.refresh_plugins();
        if let Some(index) = self
            .settings
            .tools
            .entries
            .iter()
            .position(|entry| entry.id == draft.tool.id && entry.scope == draft.scope)
        {
            self.settings.selected = Setting::Tool(index);
        }
        self.request_redraw();
    }

    fn copy_tool_draft(&mut self) {
        let Some(draft) = self.settings.tools.draft.clone() else {
            return;
        };
        let ids = self.tool_entries_for(draft.scope);
        let id = unique_id(ids, &format!("{}-copy", draft.tool.id));
        let mut tool = draft.tool.clone();
        tool.id = id.clone();
        tool.name = format!("{} copy", tool.name);
        let copy = ToolDraft {
            original_id: None,
            scope: draft.scope,
            tool,
        };
        if self.apply_draft(&copy) && self.save_scope(copy.scope) {
            self.refresh_tools();
            self.refresh_plugins();
        }
        self.request_redraw();
    }

    fn delete_tool_draft(&mut self) {
        let Some(draft) = self.settings.tools.draft.clone() else {
            return;
        };
        let id = draft.original_id.unwrap_or_else(|| draft.tool.id.clone());
        match draft.scope {
            ToolScope::Global => {
                self.settings.tools.global.retain(|tool| tool.id != id);
                self.settings
                    .tools
                    .global_disabled
                    .retain(|item| item != &id);
            }
            ToolScope::Project => {
                if let Some((tools, disabled)) = &mut self.settings.tools.project {
                    tools.retain(|tool| tool.id != id);
                    disabled.retain(|item| item != &id);
                }
            }
        }
        if self.save_scope(draft.scope) {
            self.settings.tools.draft = None;
            self.settings.listed.tool_page = None;
            self.refresh_tools();
            self.refresh_plugins();
        }
        self.request_redraw();
    }

    fn toggle_tool_draft(&mut self) {
        let Some(draft) = self.settings.tools.draft.clone() else {
            return;
        };
        let id = draft.original_id.unwrap_or_else(|| draft.tool.id.clone());
        let disabling = match draft.scope {
            ToolScope::Global => self.settings.tools.global.iter().any(|tool| tool.id == id),
            ToolScope::Project => self
                .settings
                .tools
                .project
                .as_ref()
                .is_some_and(|(tools, _)| tools.iter().any(|tool| tool.id == id)),
        };
        match draft.scope {
            ToolScope::Global => {
                if disabling {
                    self.settings.tools.global.retain(|tool| tool.id != id);
                    if !self.settings.tools.global_disabled.contains(&id) {
                        self.settings.tools.global_disabled.push(id);
                    }
                } else {
                    self.settings
                        .tools
                        .global_disabled
                        .retain(|item| item != &id);
                    let mut tool = draft.tool.clone();
                    tool.id = id.clone();
                    self.settings.tools.global.push(tool);
                }
            }
            ToolScope::Project => {
                if let Some((tools, disabled)) = &mut self.settings.tools.project {
                    if disabling {
                        tools.retain(|tool| tool.id != id);
                        if !disabled.contains(&id) {
                            disabled.push(id);
                        }
                    } else {
                        disabled.retain(|item| item != &id);
                        let mut tool = draft.tool.clone();
                        tool.id = id.clone();
                        tools.push(tool);
                    }
                }
            }
        }
        if self.save_scope(draft.scope) {
            self.settings.tools.draft = None;
            self.settings.listed.tool_page = None;
            self.refresh_tools();
            self.refresh_plugins();
        }
        self.request_redraw();
    }

    fn test_tool_draft(&mut self) {
        let Some(draft) = self.settings.tools.draft.clone() else {
            return;
        };
        if draft.tool.id.trim().is_empty() || draft.tool.run.command.trim().is_empty() {
            self.show_settings_error(t!("settings-tools-test-failed"));
            return;
        }
        if !self.apply_draft(&draft) || !self.save_scope(draft.scope) {
            return;
        }
        self.refresh_tools();
        self.refresh_plugins();
        let command_id = format!("winc.external-tools.{}", draft.tool.id);
        self.run_plugin_command_by_id(&command_id);
        self.request_redraw();
    }

    fn open_tool_config(&mut self) {
        let scope = self
            .settings
            .tools
            .draft
            .as_ref()
            .map(|draft| draft.scope)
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
        if !path.exists() {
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
}
