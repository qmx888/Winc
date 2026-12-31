//! 外部工具设置页的行模型与变量列表。
//!
//! 工具的新建与编辑使用「插件输入」模态对话框（对齐 IDEA 的 Create Tool 对话框），
//! 列表页只保留新建入口和工具行；右键工具行弹出编辑、复制等操作菜单。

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

/// 工具列表页的动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolAction {
    /// 新建全局工具。
    NewGlobal,
    /// 新建项目工具。
    NewProject,
}

impl ToolAction {
    /// 返回动作的界面文字。
    pub fn label(self) -> &'static str {
        match self {
            ToolAction::NewGlobal => t!("settings-tools-new-global"),
            ToolAction::NewProject => t!("settings-tools-new-project"),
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
    /// 返回工具设置页的分组：两组各带一个「新建」动作，其后是各自的工具行。
    pub(super) fn tool_sections(&self) -> Vec<Section> {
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
            SettingsPage::Tools.first(&Listed::default()),
            Setting::ToolAction(ToolAction::NewGlobal)
        );
        assert_eq!(Setting::Tool(1).page(), SettingsPage::Tools);
        assert_eq!(Setting::ToolProblem(0).page(), SettingsPage::Tools);
        assert_eq!(Setting::Tool(0).page(), SettingsPage::Tools);
    }

    #[test]
    fn tool_sections_list_rows_and_problems() {
        let listed = Listed {
            tools: vec![ToolRowListed {
                id: "fmt".into(),
                name: "Format".into(),
                scope: ToolScope::Global,
                detail: "jq .".into(),
                enabled: true,
            }],
            tool_problems: vec!["bad".into()],
            ..Listed::default()
        };
        let sections = listed.tool_sections();
        assert!(
            sections
                .iter()
                .any(|section| section.items.contains(&Setting::Tool(0)))
        );
        assert!(
            sections
                .iter()
                .any(|section| section.items.contains(&Setting::ToolProblem(0)))
        );
        assert!(sections.iter().any(|section| {
            section
                .items
                .contains(&Setting::ToolAction(ToolAction::NewGlobal))
        }));
        let row = &listed.tools[0];
        assert!(row.label().contains("Format"));
        assert!(row.label().contains("jq ."));
    }
}
