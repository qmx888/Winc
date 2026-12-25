//! 外部工具设置页的行模型、动作与变量列表。

use super::*;

/// 工具配置所属范围。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolScope {
    /// 全局配置。
    Global,
    /// 项目配置。
    Project,
}

impl ToolScope {
    /// 返回范围的界面文字。
    pub fn label(self) -> &'static str {
        match self {
            ToolScope::Global => t!("settings-tools-global"),
            ToolScope::Project => t!("settings-tools-project"),
        }
    }
}

/// 工具列表中的一行。
#[derive(Debug, Clone, PartialEq)]
pub struct ToolRowListed {
    /// 工具标识。
    pub id: String,
    /// 显示名称。
    pub name: String,
    /// 所属范围。
    pub scope: ToolScope,
    /// 命令摘要。
    pub detail: String,
    /// 是否启用。
    pub enabled: bool,
    /// 是否是尚未保存的草稿。
    pub draft: bool,
}

impl ToolRowListed {
    /// 返回列表行显示的文字：名称、范围、命令摘要与启用状态。
    pub fn label(&self) -> String {
        let status = if self.enabled {
            t!("settings-tools-enabled")
        } else {
            t!("settings-tools-disabled")
        };
        if self.detail.is_empty() {
            format!("{} · {} · {status}", self.name, self.scope.label())
        } else {
            format!(
                "{} · {} · {} · {status}",
                self.name,
                self.scope.label(),
                self.detail
            )
        }
    }
}

/// 工具编辑页中的文本字段。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToolField {
    /// 工具名称。
    Name,
    /// 可执行命令。
    #[default]
    Command,
    /// 命令参数。
    Args,
    /// 工作目录。
    Cwd,
    /// 环境变量。
    Env,
}

impl ToolField {
    /// 返回字段名称。
    pub fn label(self) -> &'static str {
        match self {
            ToolField::Name => t!("settings-tools-field-name"),
            ToolField::Command => t!("settings-tools-field-command"),
            ToolField::Args => t!("settings-tools-field-args"),
            ToolField::Cwd => t!("settings-tools-field-cwd"),
            ToolField::Env => t!("settings-tools-field-env"),
        }
    }
}

/// 工具设置页的动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolAction {
    /// 新建全局工具。
    NewGlobal,
    /// 新建项目工具。
    NewProject,
    /// 返回工具列表。
    Back,
    /// 保存当前工具。
    Save,
    /// 取消编辑。
    Cancel,
    /// 复制当前工具。
    Copy,
    /// 删除当前工具。
    Delete,
    /// 切换禁用/启用。
    ToggleEnabled,
    /// 测试运行当前工具。
    Test,
    /// 打开当前范围的配置文件。
    OpenConfig,
    /// 把第几个变量插入当前字段。
    InsertVariable(usize),
}

impl ToolAction {
    /// 返回动作的界面文字。
    pub fn label(self) -> &'static str {
        match self {
            ToolAction::NewGlobal => t!("settings-tools-new-global"),
            ToolAction::NewProject => t!("settings-tools-new-project"),
            ToolAction::Back => t!("settings-tools-back"),
            ToolAction::Save => t!("settings-tools-save"),
            ToolAction::Cancel => t!("settings-tools-cancel"),
            ToolAction::Copy => t!("settings-tools-copy"),
            ToolAction::Delete => t!("settings-tools-delete"),
            ToolAction::ToggleEnabled => t!("settings-tools-disable"),
            ToolAction::Test => t!("settings-tools-test"),
            ToolAction::OpenConfig => t!("settings-tools-open-config"),
            ToolAction::InsertVariable(index) => variables::get(index).unwrap_or(""),
        }
    }
}

/// 可插入工具字段的 IDEA 宏与内部变量。
pub mod variables {
    /// 变量列表，顺序与界面显示一致。
    pub const ALL: [&str; 17] = [
        "$FilePath$",
        "$FilePathRelativeToProjectRoot$",
        "$FileDir$",
        "$FileDirRelativeToProjectRoot$",
        "$FileName$",
        "$FileNameWithoutExtension$",
        "$FileExtension$",
        "$LineNumber$",
        "$ColumnNumber$",
        "$SelectionStartLineNumber$",
        "$SelectionEndLineNumber$",
        "$SelectionStartColumn$",
        "$SelectionEndColumn$",
        "$SelectedText$",
        "$ProjectFileDir$",
        "$ProjectName$",
        "$Prompt$",
    ];

    /// 返回第 `index` 个变量。
    pub fn get(index: usize) -> Option<&'static str> {
        ALL.get(index).copied()
    }
}

impl Listed {
    /// 返回工具设置页的分组。
    pub(super) fn tool_sections(&self) -> Vec<Section> {
        if let Some(index) = self.tool_page
            && self.tools.get(index).is_some()
        {
            return self.tool_editor_sections();
        }
        let mut sections = Vec::new();
        let global: Vec<Setting> = std::iter::once(Setting::ToolAction(ToolAction::NewGlobal))
            .chain(
                self.tools
                    .iter()
                    .enumerate()
                    .filter(|(_, row)| row.scope == ToolScope::Global)
                    .map(|(index, _)| Setting::Tool(index)),
            )
            .collect();
        sections.push(Section {
            title: Some(t!("settings-tools-global")),
            items: global,
        });
        let project: Vec<Setting> = std::iter::once(Setting::ToolAction(ToolAction::NewProject))
            .chain(
                self.tools
                    .iter()
                    .enumerate()
                    .filter(|(_, row)| row.scope == ToolScope::Project)
                    .map(|(index, _)| Setting::Tool(index)),
            )
            .collect();
        sections.push(Section {
            title: Some(t!("settings-tools-project")),
            items: project,
        });
        if !self.tool_problems.is_empty() {
            sections.push(Section {
                title: Some(t!("settings-tools-title")),
                items: (0..self.tool_problems.len())
                    .map(Setting::ToolProblem)
                    .collect(),
            });
        }
        sections
    }

    fn tool_editor_sections(&self) -> Vec<Section> {
        let fields = vec![
            Setting::ToolField(ToolField::Name),
            Setting::ToolField(ToolField::Command),
            Setting::ToolField(ToolField::Args),
            Setting::ToolField(ToolField::Cwd),
            Setting::ToolField(ToolField::Env),
        ];
        let actions = vec![
            Setting::ToolAction(ToolAction::Save),
            Setting::ToolAction(ToolAction::Cancel),
            Setting::ToolAction(ToolAction::Copy),
            Setting::ToolAction(ToolAction::Delete),
            Setting::ToolAction(ToolAction::ToggleEnabled),
            Setting::ToolAction(ToolAction::Test),
            Setting::ToolAction(ToolAction::OpenConfig),
            Setting::ToolAction(ToolAction::Back),
        ];
        let variables = (0..variables::ALL.len())
            .map(|index| Setting::ToolAction(ToolAction::InsertVariable(index)))
            .collect();
        vec![
            Section {
                title: None,
                items: fields,
            },
            Section {
                title: Some(t!("settings-tools-title")),
                items: actions,
            },
            Section {
                title: Some(t!("settings-tools-variables")),
                items: variables,
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_page_is_listed_and_maps_settings() {
        let modules = Modules {
            git: false,
            terminal: false,
            remote: false,
            lsp: false,
            plugins: false,
            debug: false,
        };
        assert!(SettingsPage::ALL.contains(&SettingsPage::Tools));
        assert!(SettingsPage::listed(modules).any(|page| page == SettingsPage::Tools));
        assert_eq!(SettingsPage::Tools.title(), t!("settings-page-tools"));
        assert_eq!(
            SettingsPage::Tools.first(),
            Setting::ToolAction(ToolAction::NewGlobal)
        );
        assert_eq!(Setting::ToolAction(ToolAction::Save).page(), SettingsPage::Tools);
        assert_eq!(Setting::ToolField(ToolField::Command).page(), SettingsPage::Tools);
        assert_eq!(Setting::ToolProblem(0).page(), SettingsPage::Tools);
        assert_eq!(Setting::Tool(0).page(), SettingsPage::Tools);
    }

    #[test]
    fn tool_sections_list_rows_problems_and_variables() {
        let listed = Listed {
            tools: vec![ToolRowListed {
                id: "fmt".into(),
                name: "Format".into(),
                scope: ToolScope::Global,
                detail: "jq .".into(),
                enabled: true,
                draft: false,
            }],
            tool_problems: vec!["bad".into()],
            ..Listed::default()
        };
        let sections = listed.tool_sections();
        assert!(sections.iter().any(|section| section
            .items
            .contains(&Setting::Tool(0))));
        assert!(sections.iter().any(|section| section
            .items
            .contains(&Setting::ToolProblem(0))));
        let row = &listed.tools[0];
        assert!(row.label().contains("Format"));
        assert!(row.label().contains("jq ."));
    }

    #[test]
    fn tool_editor_sections_expose_fields_actions_and_variables() {
        let listed = Listed {
            tools: vec![ToolRowListed {
                id: "fmt".into(),
                name: "Format".into(),
                scope: ToolScope::Global,
                detail: String::new(),
                enabled: true,
                draft: false,
            }],
            tool_page: Some(0),
            ..Listed::default()
        };
        let items: Vec<Setting> = listed
            .tool_sections()
            .into_iter()
            .flat_map(|section| section.items)
            .collect();
        assert!(items.contains(&Setting::ToolField(ToolField::Command)));
        assert!(items.contains(&Setting::ToolAction(ToolAction::Save)));
        assert!(items.contains(&Setting::ToolAction(ToolAction::OpenConfig)));
        assert_eq!(variables::ALL.len(), 17);
        assert!(items.contains(&Setting::ToolAction(ToolAction::InsertVariable(
            variables::ALL.len() - 1
        ))));
    }
}
