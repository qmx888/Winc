//! 插件命令和工具命令中的变量。

mod shell;

pub use shell::{ShellSpot, shell_forbidden, shell_spots, shell_words};

/// 插件命令可使用的当前文件与项目变量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextVariable {
    /// 文件的绝对路径。
    FilePath,
    /// 相对于项目根目录的文件路径；文件在项目根外时为绝对路径。
    FilePathRelativeToProjectRoot,
    /// 文件所在目录。
    FileDir,
    /// 相对于项目根目录的文件所在目录；目录在项目根外时为绝对路径。
    FileDirRelativeToProjectRoot,
    /// 文件名。
    FileName,
    /// 去掉最后一个扩展名的文件名。
    FileStem,
    /// 文件扩展名，不含点；没有扩展名时为空字符串。
    FileExtension,
    /// 主光标的行号，从一开始。
    FileLine,
    /// 主光标的列号，从一开始，按行首起的 Unicode 标量值计。
    FileColumn,
    /// 各目标的绝对路径。
    FilesPaths,
    /// 各目标的名称。
    FilesNames,
    /// 当前项目的根目录。
    ProjectRoot,
    /// 当前项目的名称，即项目根目录的文件名。
    ProjectName,
    /// 当前编辑器的主选区文本。
    SelectionText,
    /// 主选区起点的行号，从一开始。没有选中文本时是光标所在的行。
    SelectionStartLine,
    /// 主选区起点的列号，从一开始，按行首起的 Unicode 标量值计。没有选中文本时是光标所在的列。
    SelectionStartColumn,
    /// 主选区终点的行号，从一开始。没有选中文本时是光标所在的行。
    SelectionEndLine,
    /// 主选区终点的列号，从一开始，按行首起的 Unicode 标量值计。没有选中文本时是光标所在的列。
    SelectionEndColumn,
    /// 运行命令的主机的系统，取值为 `macos`、`linux` 或 `windows`。
    HostOs,
    /// 运行命令的主机的处理器架构，写法与 `std::env::consts::ARCH` 相同。
    HostArch,
    /// 插件所在的目录。
    PluginDir,
    /// Git 菜单所在仓库的根目录。
    GitRepository,
    /// Git 菜单所指的完整提交号。
    GitCommit,
    /// Git 菜单所指的分支名。
    GitBranch,
    /// Git 菜单所指的标签名。
    GitTag,
    /// Git 菜单所指的储藏，例如 `stash@{0}`。
    GitStash,
    /// 快速打开面板中来源前缀之后的输入。
    PickerQuery,
    /// 快速打开面板中选中项的值。
    PickerValue,
    /// 快速打开面板中选中项的文字。
    PickerLabel,
    /// 快速打开面板中选中项的说明。
    PickerDetail,
}

impl ContextVariable {
    /// 是否为只有 Git 菜单提供的变量。
    pub fn is_git(self) -> bool {
        matches!(
            self,
            Self::GitRepository | Self::GitCommit | Self::GitBranch | Self::GitTag | Self::GitStash
        )
    }
}

impl ContextVariable {
    /// 是否为只有快速打开面板的来源提供的变量。
    pub fn is_picker(self) -> bool {
        matches!(
            self,
            Self::PickerQuery | Self::PickerValue | Self::PickerLabel | Self::PickerDetail
        )
    }

    /// 是否是光标或选区的行列号：需要当前文件已在编辑器中打开，不要求选中文本。
    pub fn is_position(self) -> bool {
        matches!(
            self,
            Self::FileLine
                | Self::FileColumn
                | Self::SelectionStartLine
                | Self::SelectionStartColumn
                | Self::SelectionEndLine
                | Self::SelectionEndColumn
        )
    }
}

/// 插件贡献中的引用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reference<'a> {
    /// 插件设置的标识。
    Setting(&'a str),
    /// 插件运行时输入的标识。
    Input(&'a str),
    /// 当前文件或项目的值。
    Context(ContextVariable),
    /// 运行时输入对话框中的一个字段。
    Prompt,
    /// 当前文件的上级目录中，最近一个含有该名称的目录。
    Nearest(&'a str),
    /// 插件变量的名称无法识别。
    Unknown(&'a str),
}

/// 按出现顺序返回插件变量，并保留变量之前的原文。
///
/// 同时识别插件自身的 `${...}` 写法与 IDEA 风格的 `$Macro$` 写法；未知的 IDEA 宏原样保留。
pub fn references(text: &str) -> impl Iterator<Item = (&str, Option<Reference<'_>>)> {
    let mut segment = 0usize;
    let mut scan = 0usize;
    std::iter::from_fn(move || {
        if scan >= text.len() {
            if segment >= text.len() {
                return None;
            }
            let before = &text[segment..];
            segment = text.len();
            return Some((before, None));
        }
        loop {
            let rest = &text[scan..];
            let brace = rest.find("${").map(|index| scan + index);
            let idea = next_idea_macro(rest)
                .map(|(start, end, reference)| (scan + start, scan + end, reference));
            let next = match (brace, idea) {
                (None, None) => {
                    let before = &text[segment..];
                    segment = text.len();
                    scan = text.len();
                    return Some((before, None));
                }
                (Some(brace), None) => Next::Brace(brace),
                (None, Some(idea)) => Next::Idea(idea.0, idea.1, idea.2),
                (Some(brace), Some(idea)) => {
                    if brace <= idea.0 {
                        Next::Brace(brace)
                    } else {
                        Next::Idea(idea.0, idea.1, idea.2)
                    }
                }
            };
            match next {
                Next::Brace(start) => {
                    let Some(close) = text[start + 2..].find('}') else {
                        let before = &text[segment..];
                        segment = text.len();
                        scan = text.len();
                        return Some((before, None));
                    };
                    let end = start + 2 + close + 1;
                    let name = &text[start + 2..end - 1];
                    let Some(reference) = brace_reference(name) else {
                        scan = end;
                        continue;
                    };
                    let before = &text[segment..start];
                    segment = end;
                    scan = end;
                    return Some((before, Some(reference)));
                }
                Next::Idea(start, end, reference) => {
                    if let Some(reference) = reference {
                        let before = &text[segment..start];
                        segment = end;
                        scan = end;
                        return Some((before, Some(reference)));
                    }
                    scan = end;
                }
            }
        }
    })
}

enum Next {
    Brace(usize),
    Idea(usize, usize, Option<Reference<'static>>),
}

fn next_idea_macro(text: &str) -> Option<(usize, usize, Option<Reference<'static>>)> {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'$' {
            let start = index;
            let mut end = index + 1;
            if end < bytes.len() && (bytes[end].is_ascii_alphabetic() || bytes[end] == b'_') {
                end += 1;
                while end < bytes.len()
                    && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_')
                {
                    end += 1;
                }
                if end < bytes.len() && bytes[end] == b'$' {
                    let name = &text[start + 1..end];
                    return Some((start, end + 1, idea_reference(name)));
                }
            }
        }
        index += 1;
    }
    None
}

fn idea_reference(name: &str) -> Option<Reference<'static>> {
    let variable = match name {
        "FilePath" => ContextVariable::FilePath,
        "FilePathRelativeToProjectRoot" => ContextVariable::FilePathRelativeToProjectRoot,
        "FileDir" => ContextVariable::FileDir,
        "FileDirRelativeToProjectRoot" => ContextVariable::FileDirRelativeToProjectRoot,
        "FileName" => ContextVariable::FileName,
        "FileNameWithoutExtension" => ContextVariable::FileStem,
        "FileExtension" => ContextVariable::FileExtension,
        "LineNumber" => ContextVariable::FileLine,
        "ColumnNumber" => ContextVariable::FileColumn,
        "SelectionStartLineNumber" => ContextVariable::SelectionStartLine,
        "SelectionEndLineNumber" => ContextVariable::SelectionEndLine,
        "SelectionStartColumn" => ContextVariable::SelectionStartColumn,
        "SelectionEndColumn" => ContextVariable::SelectionEndColumn,
        "SelectedText" => ContextVariable::SelectionText,
        "ProjectFileDir" => ContextVariable::ProjectRoot,
        "ProjectName" => ContextVariable::ProjectName,
        "Prompt" => return Some(Reference::Prompt),
        _ => return None,
    };
    Some(Reference::Context(variable))
}

fn brace_reference(name: &str) -> Option<Reference<'_>> {
    let variable = match name {
        "file:path" => ContextVariable::FilePath,
        "file:pathRelativeToProjectRoot" => ContextVariable::FilePathRelativeToProjectRoot,
        "file:dir" => ContextVariable::FileDir,
        "file:dirRelativeToProjectRoot" => ContextVariable::FileDirRelativeToProjectRoot,
        "file:name" => ContextVariable::FileName,
        "file:stem" => ContextVariable::FileStem,
        "file:extension" => ContextVariable::FileExtension,
        "file:line" => ContextVariable::FileLine,
        "file:column" => ContextVariable::FileColumn,
        "files:paths" => ContextVariable::FilesPaths,
        "files:names" => ContextVariable::FilesNames,
        "project:root" => ContextVariable::ProjectRoot,
        "project:name" => ContextVariable::ProjectName,
        "selection:text" => ContextVariable::SelectionText,
        "selection:startLine" => ContextVariable::SelectionStartLine,
        "selection:startColumn" => ContextVariable::SelectionStartColumn,
        "selection:endLine" => ContextVariable::SelectionEndLine,
        "selection:endColumn" => ContextVariable::SelectionEndColumn,
        "host:os" => ContextVariable::HostOs,
        "host:arch" => ContextVariable::HostArch,
        "plugin:dir" => ContextVariable::PluginDir,
        "git:repository" => ContextVariable::GitRepository,
        "git:commit" => ContextVariable::GitCommit,
        "git:branch" => ContextVariable::GitBranch,
        "git:tag" => ContextVariable::GitTag,
        "git:stash" => ContextVariable::GitStash,
        "picker:query" => ContextVariable::PickerQuery,
        "picker:value" => ContextVariable::PickerValue,
        "picker:label" => ContextVariable::PickerLabel,
        "picker:detail" => ContextVariable::PickerDetail,
        _ => {
            if let Some(key) = name.strip_prefix("setting:") {
                return Some(Reference::Setting(key));
            }
            if let Some(marker) = name.strip_prefix("file:nearest:") {
                return Some(Reference::Nearest(marker));
            }
            if let Some(key) = name.strip_prefix("input:") {
                return Some(Reference::Input(key));
            }
            if name.starts_with("file:")
                || name.starts_with("files:")
                || name.starts_with("project:")
                || name.starts_with("selection:")
                || name.starts_with("host:")
                || name.starts_with("plugin:")
                || name.starts_with("git:")
                || name.starts_with("picker:")
            {
                return Some(Reference::Unknown(name));
            }
            return None;
        }
    };
    Some(Reference::Context(variable))
}

/// 命令行中引用插件内文件的写法，后接文件在插件目录内的相对路径。
const PLUGIN_FILE_PREFIX: &str = "${plugin:dir}/";

/// 返回文字中以 `${plugin:dir}/` 引用的插件内相对路径，按出现顺序。
///
/// `shell` 为真时文字是交给 shell 的命令行，路径在引号之外的空白、引号和 shell 运算符处
/// 结束，引号之内在匹配的引号处结束。否则文字是一个程序或一个参数，路径延伸到文字末尾。
/// 路径含有其他变量、不是有效的相对路径或某一段以 `.` 开头时不返回。以 `.` 开头的路径不会
/// 打包，指向的是安装后才出现的文件。
pub(super) fn plugin_files(text: &str, shell: bool) -> Vec<&str> {
    let mut files = Vec::new();
    let mut quote = None;
    for (at, c) in text.char_indices() {
        if shell {
            match (quote, c) {
                (None, '"' | '\'') => quote = Some(c),
                (Some(open), _) if open == c => quote = None,
                _ => {}
            }
        }
        if !text[at..].starts_with(PLUGIN_FILE_PREFIX) {
            continue;
        }
        let rest = &text[at + PLUGIN_FILE_PREFIX.len()..];
        let end = if !shell {
            rest.len()
        } else if let Some(open) = quote {
            rest.find(open).unwrap_or(rest.len())
        } else {
            rest.find(|c: char| c.is_whitespace() || "\"'`;|&<>()".contains(c))
                .unwrap_or(rest.len())
        };
        let path = &rest[..end];
        let hidden = path.split(['/', '\\']).any(|part| part.starts_with('.'));
        if !path.contains("${") && !hidden && super::relative_path(path).is_some() {
            files.push(path);
        }
        if !shell {
            break;
        }
    }
    files
}

/// 替换引用，其他文字保持原样。任一变量没有值时返回 `None`。
pub fn substitute(
    text: &str,
    mut value: impl FnMut(Reference<'_>) -> Option<String>,
) -> Option<String> {
    let mut output = String::with_capacity(text.len());
    for (before, reference) in references(text) {
        output.push_str(before);
        if let Some(reference) = reference {
            output.push_str(&value(reference)?);
        }
    }
    Some(output)
}

/// 返回文字恰为一个引用时的该引用。
pub fn whole_reference(text: &str) -> Option<Reference<'_>> {
    let mut found = references(text);
    match (found.next(), found.next()) {
        (Some(("", Some(reference))), None)
            if text == written(reference) || idea_written(reference).as_deref() == Some(text) =>
        {
            Some(reference)
        }
        _ => None,
    }
}

/// 返回文本中是否包含运行时输入引用。
pub(super) fn has_input_reference(text: &str) -> bool {
    references(text).any(|(_, reference)| matches!(reference, Some(Reference::Input(_))))
}

/// 返回引用在清单文字中的写法，例如 `${file:path}`。
pub fn written(reference: Reference<'_>) -> String {
    match reference {
        Reference::Setting(key) => format!("${{setting:{key}}}"),
        Reference::Input(key) => format!("${{input:{key}}}"),
        Reference::Context(variable) => format!("${{{}}}", variable_name(variable)),
        Reference::Nearest(name) => format!("${{file:nearest:{name}}}"),
        Reference::Unknown(name) => format!("${{{name}}}"),
        Reference::Prompt => "$Prompt$".to_owned(),
    }
}

/// 返回引用对应的 IDEA 宏写法；没有对应宏时为 `None`。
pub fn idea_written(reference: Reference<'_>) -> Option<String> {
    match reference {
        Reference::Context(ContextVariable::FilePath) => Some("$FilePath$".to_owned()),
        Reference::Context(ContextVariable::FilePathRelativeToProjectRoot) => {
            Some("$FilePathRelativeToProjectRoot$".to_owned())
        }
        Reference::Context(ContextVariable::FileDir) => Some("$FileDir$".to_owned()),
        Reference::Context(ContextVariable::FileDirRelativeToProjectRoot) => {
            Some("$FileDirRelativeToProjectRoot$".to_owned())
        }
        Reference::Context(ContextVariable::FileName) => Some("$FileName$".to_owned()),
        Reference::Context(ContextVariable::FileStem) => {
            Some("$FileNameWithoutExtension$".to_owned())
        }
        Reference::Context(ContextVariable::FileExtension) => Some("$FileExtension$".to_owned()),
        Reference::Context(ContextVariable::FileLine) => Some("$LineNumber$".to_owned()),
        Reference::Context(ContextVariable::FileColumn) => Some("$ColumnNumber$".to_owned()),
        Reference::Context(ContextVariable::SelectionStartLine) => {
            Some("$SelectionStartLineNumber$".to_owned())
        }
        Reference::Context(ContextVariable::SelectionEndLine) => {
            Some("$SelectionEndLineNumber$".to_owned())
        }
        Reference::Context(ContextVariable::SelectionStartColumn) => {
            Some("$SelectionStartColumn$".to_owned())
        }
        Reference::Context(ContextVariable::SelectionEndColumn) => {
            Some("$SelectionEndColumn$".to_owned())
        }
        Reference::Context(ContextVariable::SelectionText) => Some("$SelectedText$".to_owned()),
        Reference::Context(ContextVariable::ProjectRoot) => Some("$ProjectFileDir$".to_owned()),
        Reference::Context(ContextVariable::ProjectName) => Some("$ProjectName$".to_owned()),
        Reference::Prompt => Some("$Prompt$".to_owned()),
        _ => None,
    }
}

/// 返回引用的原始名称。
pub(super) fn variable_name(variable: ContextVariable) -> &'static str {
    match variable {
        ContextVariable::FilePath => "file:path",
        ContextVariable::FilePathRelativeToProjectRoot => "file:pathRelativeToProjectRoot",
        ContextVariable::FileDir => "file:dir",
        ContextVariable::FileDirRelativeToProjectRoot => "file:dirRelativeToProjectRoot",
        ContextVariable::FileName => "file:name",
        ContextVariable::FileStem => "file:stem",
        ContextVariable::FileExtension => "file:extension",
        ContextVariable::FileLine => "file:line",
        ContextVariable::FileColumn => "file:column",
        ContextVariable::FilesPaths => "files:paths",
        ContextVariable::FilesNames => "files:names",
        ContextVariable::ProjectRoot => "project:root",
        ContextVariable::ProjectName => "project:name",
        ContextVariable::SelectionText => "selection:text",
        ContextVariable::SelectionStartLine => "selection:startLine",
        ContextVariable::SelectionStartColumn => "selection:startColumn",
        ContextVariable::SelectionEndLine => "selection:endLine",
        ContextVariable::SelectionEndColumn => "selection:endColumn",
        ContextVariable::HostOs => "host:os",
        ContextVariable::HostArch => "host:arch",
        ContextVariable::PluginDir => "plugin:dir",
        ContextVariable::GitRepository => "git:repository",
        ContextVariable::GitCommit => "git:commit",
        ContextVariable::GitBranch => "git:branch",
        ContextVariable::GitTag => "git:tag",
        ContextVariable::GitStash => "git:stash",
        ContextVariable::PickerQuery => "picker:query",
        ContextVariable::PickerValue => "picker:value",
        ContextVariable::PickerLabel => "picker:label",
        ContextVariable::PickerDetail => "picker:detail",
    }
}

/// 为工具命令替换设置值，保持参数边界及原有引号。
pub fn tool_command(text: &str, mut value: impl FnMut(&str) -> Option<String>) -> Option<String> {
    let mut output = String::with_capacity(text.len());
    let mut quote = None;
    for (before, reference) in references(text) {
        output.push_str(before);
        let mut chars = before.chars().peekable();
        while let Some(c) = chars.next() {
            match quote {
                Some('"') if c == '\\' && matches!(chars.peek(), Some('"' | '\\')) => {
                    chars.next();
                }
                Some(end) if c == end => quote = None,
                None if matches!(c, '"' | '\'') => quote = Some(c),
                _ => {}
            }
        }
        if let Some(Reference::Setting(key)) = reference {
            let value = value(key)?;
            if let Some(end) = quote {
                output.push(end);
                // 双引号末尾的反斜线不能吞掉这里的结束引号。
                if end == '"' && before.ends_with('\\') {
                    let slashes = before.chars().rev().take_while(|&c| c == '\\').count();
                    if slashes % 2 != 0 {
                        output.pop();
                        output.push('\\');
                        output.push(end);
                    }
                }
            }
            output.push('"');
            for c in value.chars() {
                if matches!(c, '"' | '\\') {
                    output.push('\\');
                }
                output.push(c);
            }
            output.push('"');
            if let Some(start) = quote {
                output.push(start);
            }
        } else if reference.is_some() {
            return None;
        }
    }
    Some(output)
}
