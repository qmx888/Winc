//! 外部工具配置：全局 `tools.json` 与项目 `.winc/tools.json` 的解析、合并与审批哈希。
//!
//! 项目级配置来自仓库，不可信；是否询问用户由调用方根据 [`ExternalTool::approval`] 与
//! [`approval_key`] 决定。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use winc_backend::fs as backend_fs;

use crate::Json;
use crate::problem::ConfigProblem;
use crate::run::RunConfig;

use crate::plugin::{
    Button, ButtonIcon, ButtonLocation, CommandOutput, CommandSave, CommandStdin, Keybinding,
    KeybindingTarget, Menu, MenuLocation, MenuPosition, Platform, Platforms, Split, When,
};

/// 一个外部工具定义。
#[derive(Debug, Clone, PartialEq)]
pub struct ExternalTool {
    /// 工具标识，在同一个配置范围内唯一。
    pub id: String,
    /// 显示名称。
    pub name: String,
    /// 运行配置（命令、参数、工作目录、环境变量）。
    pub run: RunConfig,
    /// 是否把命令交给 shell 解释。
    pub shell: bool,
    /// 是否优先在终端中运行。
    pub terminal: bool,
    /// 可运行的系统。
    pub platforms: Platforms,
    /// 标准输入来源。
    pub stdin: CommandStdin,
    /// 标准输出去向。
    pub output: CommandOutput,
    /// 运行前保存范围。
    pub save: CommandSave,
    /// 运行前确认文字。
    pub confirm: Option<String>,
    /// 显示与执行条件。
    pub when: When,
    /// 菜单入口声明。
    pub menus: Vec<Menu>,
    /// 快捷键声明。
    pub keybindings: Vec<Keybinding>,
    /// 按钮入口声明。
    pub buttons: Vec<Button>,
}

/// 一个 `tools.json` 文件的解析结果。
#[derive(Debug, Default)]
pub struct LoadedTools {
    /// 可用的工具。
    pub tools: Vec<ExternalTool>,
    /// 该文件禁用的工具标识（来自 `disabled: true` 的条目）。
    pub disabled: Vec<String>,
    /// 解析时遇到的问题。
    pub problems: Vec<ConfigProblem>,
}

/// 合并全局与项目配置后的结果。
#[derive(Debug, Default)]
pub struct MergedTools {
    /// 合并后的可用工具。
    pub tools: Vec<ExternalTool>,
    /// 解析全局与项目配置时遇到的问题。
    pub problems: Vec<ConfigProblem>,
    /// 项目配置文件路径；没有打开项目时为 `None`。
    pub project_path: Option<PathBuf>,
    /// 由项目配置定义或覆盖的工具标识。
    pub project_ids: BTreeSet<String>,
}

impl ExternalTool {
    /// 返回工具内容的原文，用于项目工具审批：命令、参数、目录、环境变量、标准输入、
    /// 输出处理、保存范围、平台或显示条件改变时原文不同。
    pub fn approval(&self) -> String {
        let mut text = String::new();
        let mut add = |item: &str| {
            text.push_str(&item.len().to_string());
            text.push(':');
            text.push_str(item);
        };
        add(&self.run.approval());
        add(if self.shell { "shell" } else { "direct" });
        add(if self.terminal {
            "terminal"
        } else {
            "background"
        });
        let platforms = self
            .platforms
            .iter()
            .map(Platform::key)
            .collect::<Vec<_>>()
            .join(",");
        add(&platforms);
        add(&format!("stdin {:?}", self.stdin));
        add(&format!("output {:?}", self.output));
        add(&format!("save {:?}", self.save));
        add(self.confirm.as_deref().unwrap_or_default());
        add(&format!("when {:?}", self.when));
        text
    }
}

/// 返回全局外部工具配置的路径。
pub fn global_tools_path() -> Option<PathBuf> {
    crate::files::config_dir().map(|dir| dir.join("tools.json"))
}

/// 返回项目外部工具配置的路径：`root/.winc/tools.json`。
pub fn project_tools_path(root: &Path) -> PathBuf {
    root.join(".winc").join("tools.json")
}

/// 记录项目工具审批时使用的键：项目配置路径与工具标识。
///
/// 标识直接接在路径后面，不用 `Path::join`：标识写成绝对路径时也不会取代整个路径。
pub fn approval_key(root: &Path, id: &str) -> PathBuf {
    let mut key = project_tools_path(root).into_os_string();
    key.push(std::path::MAIN_SEPARATOR_STR);
    key.push(id);
    PathBuf::from(key)
}

/// 读取全局外部工具配置，返回可用工具与遇到的问题。
///
/// 文件不存在时返回空列表；单个工具无效时跳过该项，其余工具仍可用。
/// 读取全局外部工具配置的完整结果（含禁用项与问题）。
pub fn load_global_tools_loaded() -> LoadedTools {
    load_tools_file(global_tools_path().as_deref())
}

/// 读取全局外部工具配置，返回可用工具与遇到的问题。
pub fn load_global_tools() -> (Vec<ExternalTool>, Vec<ConfigProblem>) {
    let loaded = load_tools_file(global_tools_path().as_deref());
    (loaded.tools, loaded.problems)
}

/// 读取项目外部工具配置。
pub fn load_project_tools(root: &Path) -> LoadedTools {
    load_tools_file(Some(&project_tools_path(root)))
}

/// 读取全局与项目外部工具并按标识合并：项目定义覆盖全局定义，项目可禁用全局定义。
pub fn load_merged_tools(root: Option<&Path>) -> MergedTools {
    let global = load_tools_file(global_tools_path().as_deref());
    let project = root.map(load_project_tools);
    let project_path = root.map(project_tools_path);
    merge_tools(global, project, project_path)
}

/// 合并已解析的全局与项目配置。
pub fn merge_tools(
    global: LoadedTools,
    project: Option<LoadedTools>,
    project_path: Option<PathBuf>,
) -> MergedTools {
    let mut order = Vec::new();
    let mut tools = BTreeMap::new();
    let mut problems = global.problems;
    for tool in global.tools {
        order.push(tool.id.clone());
        tools.insert(tool.id.clone(), tool);
    }
    let mut project_ids = BTreeSet::new();
    if let Some(project) = project {
        problems.extend(project.problems);
        for tool in project.tools {
            if !tools.contains_key(&tool.id) {
                order.push(tool.id.clone());
            }
            project_ids.insert(tool.id.clone());
            tools.insert(tool.id.clone(), tool);
        }
        for id in project.disabled {
            tools.remove(&id);
        }
    }
    project_ids.retain(|id| tools.contains_key(id));
    let tools = order
        .into_iter()
        .filter_map(|id| tools.remove(&id))
        .collect();
    MergedTools {
        tools,
        problems,
        project_path,
        project_ids,
    }
}

fn load_tools_file(path: Option<&Path>) -> LoadedTools {
    let Some(path) = path else {
        return LoadedTools::default();
    };
    match backend_fs::read_to_string(path) {
        Ok(text) => parse_tools_loaded(path, &text),
        Err(error) if backend_fs::is_absent(&error) => LoadedTools::default(),
        Err(error) => LoadedTools {
            problems: vec![ConfigProblem::file(
                path,
                format!("无法读取外部工具配置：{error}"),
            )],
            ..LoadedTools::default()
        },
    }
}

/// 把工具与禁用标识写回 `path`，使用原子写入；校验失败或写入失败时不改原文件。
///
/// # Errors
///
/// 工具标识或命令为空、标识重复，或写入文件失败时返回错误说明。
pub fn write_tools(path: &Path, tools: &[ExternalTool], disabled: &[String]) -> Result<(), String> {
    validate_tools(tools, disabled)?;
    let text = format!("{}\n", tools_json(tools, disabled).write(0));
    crate::files::write_atomic(path, &text)
        .map_err(|error| format!("无法写入外部工具配置：{error}"))
}

/// 把工具与禁用标识写回全局 `tools.json`。
///
/// # Errors
///
/// 无法确定全局配置目录，或校验/写入失败时返回错误说明。
pub fn save_global_tools(tools: &[ExternalTool], disabled: &[String]) -> Result<(), String> {
    let path = global_tools_path().ok_or_else(|| "无法确定全局配置目录".to_owned())?;
    write_tools(&path, tools, disabled)
}

/// 把工具与禁用标识写回项目 `.winc/tools.json`。
///
/// # Errors
///
/// 校验或写入失败时返回错误说明。
pub fn save_project_tools(
    root: &Path,
    tools: &[ExternalTool],
    disabled: &[String],
) -> Result<(), String> {
    write_tools(&project_tools_path(root), tools, disabled)
}

fn validate_tools(tools: &[ExternalTool], disabled: &[String]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for tool in tools {
        if tool.id.trim().is_empty() {
            return Err("工具标识不能为空".to_owned());
        }
        if tool.run.command.trim().is_empty() {
            return Err(format!("工具 {} 的命令不能为空", tool.id));
        }
        if !seen.insert(tool.id.as_str()) {
            return Err(format!("工具标识 {} 重复", tool.id));
        }
    }
    for id in disabled {
        if id.trim().is_empty() {
            return Err("禁用的工具标识不能为空".to_owned());
        }
        if !seen.insert(id.as_str()) {
            return Err(format!("工具标识 {} 重复", id));
        }
    }
    Ok(())
}

fn tools_json(tools: &[ExternalTool], disabled: &[String]) -> Json {
    let mut entries: Vec<Json> = tools.iter().map(tool_json).collect();
    entries.extend(disabled.iter().map(|id| {
        Json::object([
            ("id", Json::String(id.clone())),
            ("disabled", Json::Bool(true)),
        ])
    }));
    Json::object([("tools", Json::Array(entries))])
}

fn tool_json(tool: &ExternalTool) -> Json {
    let mut items: Vec<(String, Json)> = Vec::new();
    let mut add = |key: &str, value: Json| items.push((key.to_owned(), value));
    add("id", Json::String(tool.id.clone()));
    add("name", Json::String(tool.name.clone()));
    add("command", Json::String(tool.run.command.clone()));
    add(
        "args",
        Json::Array(
            tool.run
                .args
                .iter()
                .map(|arg| Json::String(arg.clone()))
                .collect(),
        ),
    );
    if let Some(cwd) = &tool.run.cwd {
        add("cwd", Json::String(cwd.clone()));
    }
    if !tool.run.env.is_empty() {
        let env = tool
            .run
            .env
            .iter()
            .map(|(key, value)| (key.clone(), Json::String(value.clone())))
            .collect();
        add("env", Json::Object(env));
    }
    add("shell", Json::Bool(tool.shell));
    add("terminal", Json::Bool(tool.terminal));
    add("platforms", platforms_json(tool.platforms));
    add(
        "stdin",
        Json::String(
            match tool.stdin {
                CommandStdin::None => "none",
                CommandStdin::Selection => "selection",
                CommandStdin::SelectionJson => "selectionJson",
                CommandStdin::CodeBlockJson => "codeBlockJson",
                CommandStdin::Document => "document",
            }
            .to_owned(),
        ),
    );
    add("output", output_json(&tool.output));
    add(
        "save",
        Json::String(
            match tool.save {
                CommandSave::None => "none",
                CommandSave::File => "file",
                CommandSave::All => "all",
            }
            .to_owned(),
        ),
    );
    if let Some(confirm) = &tool.confirm {
        add("confirm", Json::String(confirm.clone()));
    }
    if let Some(when) = when_json(&tool.when) {
        add("when", when);
    }
    if !tool.menus.is_empty() {
        add(
            "menus",
            Json::Array(tool.menus.iter().map(menu_json).collect()),
        );
    }
    if !tool.keybindings.is_empty() {
        add(
            "keybindings",
            Json::Array(tool.keybindings.iter().map(keybinding_json).collect()),
        );
    }
    if !tool.buttons.is_empty() {
        add(
            "buttons",
            Json::Array(tool.buttons.iter().map(button_json).collect()),
        );
    }
    Json::object(items)
}

fn platforms_json(platforms: Platforms) -> Json {
    Json::Array(
        platforms
            .iter()
            .map(|platform| Json::String(platform.key().to_owned()))
            .collect(),
    )
}

fn output_json(output: &CommandOutput) -> Json {
    match output {
        CommandOutput::Notify => Json::String("notify".to_owned()),
        CommandOutput::NotifyPlain => Json::String("notifyPlain".to_owned()),
        CommandOutput::Popup => Json::String("popup".to_owned()),
        CommandOutput::ReplaceSelection => Json::String("replaceSelection".to_owned()),
        CommandOutput::ReplaceSelectionAndKeep => {
            Json::String("replaceSelectionAndKeep".to_owned())
        }
        CommandOutput::Insert => Json::String("insert".to_owned()),
        CommandOutput::ReplaceDocument => Json::String("replaceDocument".to_owned()),
        CommandOutput::NewDocument { language, split } => {
            if language.is_none() && split.is_none() {
                Json::String("newDocument".to_owned())
            } else {
                let fields: Vec<(&str, Json)> = language
                    .iter()
                    .map(|language| ("language", Json::String(language.clone())))
                    .chain(split.iter().map(|split| {
                        let side = match split {
                            Split::Left => "left",
                            Split::Right => "right",
                            Split::Up => "up",
                            Split::Down => "down",
                        };
                        ("split", Json::String(side.to_owned()))
                    }))
                    .collect();
                Json::object([("newDocument", Json::object(fields))])
            }
        }
        CommandOutput::Clipboard => Json::String("clipboard".to_owned()),
        CommandOutput::OpenFolder => Json::String("openFolder".to_owned()),
        CommandOutput::Open { path } => {
            Json::object([("open", Json::object([("path", Json::String(path.clone()))]))])
        }
    }
}

fn when_json(when: &When) -> Option<Json> {
    if when == &When::default() {
        return None;
    }
    let mut map = std::collections::BTreeMap::new();
    let strings = |values: &Option<Vec<String>>| {
        values
            .as_ref()
            .map(|list| Json::Array(list.iter().cloned().map(Json::String).collect()))
    };
    if let Some(value) = strings(&when.languages) {
        map.insert("languages".to_owned(), value);
    }
    if let Some(value) = strings(&when.extensions) {
        map.insert("extensions".to_owned(), value);
    }
    if let Some(value) = strings(&when.file_names) {
        map.insert("fileNames".to_owned(), value);
    }
    if let Some(value) = strings(&when.project_files) {
        map.insert("projectFiles".to_owned(), value);
    }
    if let Some(value) = strings(&when.git_hosts) {
        map.insert("gitHosts".to_owned(), value);
    }
    if let Some(remote) = when.remote {
        map.insert("remote".to_owned(), Json::Bool(remote));
    }
    if let Some(platforms) = when.platforms {
        map.insert("platforms".to_owned(), platforms_json(platforms));
    }
    Some(Json::Object(map))
}

fn target_json(target: &KeybindingTarget) -> Option<Json> {
    let id = target.id();
    (!id.is_empty()).then(|| Json::String(id.to_owned()))
}

fn menu_json(menu: &Menu) -> Json {
    let mut items: Vec<(String, Json)> = Vec::new();
    if let Some(command) = target_json(&menu.target) {
        items.push(("command".to_owned(), command));
    }
    items.push((
        "where".to_owned(),
        Json::Array(
            menu.locations
                .iter()
                .map(|location| Json::String(location.name().to_owned()))
                .collect(),
        ),
    ));
    if let Some(title) = &menu.title {
        items.push(("title".to_owned(), Json::String(title.clone())));
    }
    items.push((
        "position".to_owned(),
        Json::String(
            match menu.position {
                MenuPosition::Start => "start",
                MenuPosition::End => "end",
            }
            .to_owned(),
        ),
    ));
    if let Some(when) = when_json(&menu.when) {
        items.push(("when".to_owned(), when));
    }
    Json::object(items)
}

fn keybinding_json(binding: &Keybinding) -> Json {
    let mut items: Vec<(String, Json)> = Vec::new();
    items.push(("key".to_owned(), Json::String(binding.key.clone())));
    if let Some(command) = target_json(&binding.target) {
        items.push(("command".to_owned(), command));
    }
    items.push(("platforms".to_owned(), platforms_json(binding.platforms)));
    if let Some(when) = when_json(&binding.when) {
        items.push(("when".to_owned(), when));
    }
    Json::object(items)
}

fn button_json(button: &Button) -> Json {
    let mut items: Vec<(String, Json)> = Vec::new();
    if let Some(command) = target_json(&button.target) {
        items.push(("command".to_owned(), command));
    }
    items.push((
        "where".to_owned(),
        Json::String(
            match button.location {
                ButtonLocation::TabBar => "tabBar",
                ButtonLocation::StatusBar => "statusBar",
                ButtonLocation::Sidebar => "sidebar",
                ButtonLocation::Toolbar => "toolbar",
                ButtonLocation::GitCommit => "gitCommit",
            }
            .to_owned(),
        ),
    ));
    items.push(("title".to_owned(), Json::String(button.title.clone())));
    if let Some(icon) = &button.icon {
        items.push((
            "icon".to_owned(),
            Json::String(match icon {
                ButtonIcon::Builtin(name) => format!("winc:{name}"),
                ButtonIcon::File(path) => path.to_string_lossy().into_owned(),
            }),
        ));
    }
    if let Some(when) = when_json(&button.when) {
        items.push(("when".to_owned(), when));
    }
    Json::object(items)
}

/// 解析 `path` 中的外部工具配置文本。
///
/// 单项无效时跳过该项并记录问题，其余工具仍返回。
pub fn parse_tools(path: &Path, source: &str) -> (Vec<ExternalTool>, Vec<ConfigProblem>) {
    let loaded = parse_tools_loaded(path, source);
    (loaded.tools, loaded.problems)
}

fn parse_tools_loaded(path: &Path, source: &str) -> LoadedTools {
    let Some((root, _)) = Json::parse_jsonc(source) else {
        return LoadedTools {
            problems: vec![ConfigProblem::file(
                path,
                "外部工具配置不是有效的 JSON".to_owned(),
            )],
            ..LoadedTools::default()
        };
    };
    let Some(tools) = root.get("tools") else {
        return LoadedTools {
            problems: vec![ConfigProblem::file(
                path,
                "外部工具配置缺少 tools 数组".to_owned(),
            )],
            ..LoadedTools::default()
        };
    };
    let Some(items) = tools.as_array() else {
        return LoadedTools {
            problems: vec![ConfigProblem::file(
                path,
                "外部工具配置的 tools 必须是数组".to_owned(),
            )],
            ..LoadedTools::default()
        };
    };
    let mut loaded = LoadedTools::default();
    let mut seen = BTreeSet::new();
    for (index, item) in items.iter().enumerate() {
        match parse_tool_entry(item) {
            Ok(ParsedTool::Enabled(tool)) => {
                if seen.insert(tool.id.clone()) {
                    loaded.tools.push(*tool);
                } else {
                    loaded.problems.push(ConfigProblem::file(
                        path,
                        format!("第 {} 项的工具标识 {} 重复", index + 1, tool.id),
                    ));
                }
            }
            Ok(ParsedTool::Disabled(id)) => {
                if seen.insert(id.clone()) {
                    loaded.disabled.push(id);
                } else {
                    loaded.problems.push(ConfigProblem::file(
                        path,
                        format!("第 {} 项的工具标识 {} 重复", index + 1, id),
                    ));
                }
            }
            Err(message) => loaded.problems.push(ConfigProblem::file(
                path,
                format!("第 {} 项外部工具无效：{message}", index + 1),
            )),
        }
    }
    loaded
}

enum ParsedTool {
    Enabled(Box<ExternalTool>),
    Disabled(String),
}

fn parse_tool_entry(value: &Json) -> Result<ParsedTool, String> {
    let object = value.as_object().ok_or("工具必须是对象")?;
    let id = required_string(object, "id")?;
    let disabled = match object.get("disabled") {
        Some(value) => value.as_bool().ok_or("disabled 必须是布尔值")?,
        None => false,
    };
    if disabled {
        return Ok(ParsedTool::Disabled(id.to_owned()));
    }
    let name = object
        .get("name")
        .and_then(Json::as_str)
        .map_or_else(|| id.to_owned(), str::to_owned);
    let command = required_string(object, "command")?;
    // 与 IDEA 一致：参数按空格分词，引号包住含空格的参数；每一行（数组项）先分词再拼接。
    let args = string_array(object.get("args"), "args")?
        .iter()
        .flat_map(|arg| shell_split(arg))
        .collect();
    let cwd = match object.get("cwd") {
        Some(value) => Some(value.as_str().ok_or("cwd 必须是字符串")?.to_owned()),
        None => None,
    };
    let env = env_pairs(object.get("env"))?;
    let shell = object.get("shell").map_or(Ok(false), |value| {
        value.as_bool().ok_or("shell 必须是布尔值")
    })?;
    let terminal = object.get("terminal").map_or(Ok(false), |value| {
        value.as_bool().ok_or("terminal 必须是布尔值")
    })?;
    let platforms = parse_platforms(object.get("platforms"))?;
    let stdin = parse_stdin(object.get("stdin"))?;
    let output = parse_output(object.get("output"))?;
    let save = parse_save(object.get("save"))?;
    let confirm = match object.get("confirm") {
        Some(value) => Some(value.as_str().ok_or("confirm 必须是字符串")?.to_owned()),
        None => None,
    };
    let when = parse_when(object.get("when"))?;
    let command_id = format!("winc.external-tools.{id}");
    let menus = parse_menus(object.get("menus"), &command_id)?;
    let keybindings = parse_keybindings(object.get("keybindings"), &command_id, platforms)?;
    let buttons = parse_buttons(object.get("buttons"), &command_id)?;
    Ok(ParsedTool::Enabled(Box::new(ExternalTool {
        id: id.to_owned(),
        name: name.clone(),
        run: RunConfig {
            name,
            command: command.to_owned(),
            args,
            cwd,
            env,
            ..RunConfig::default()
        },
        shell,
        terminal,
        platforms,
        stdin,
        output,
        save,
        confirm,
        when,
        menus,
        keybindings,
        buttons,
    })))
}

fn external_target(value: Option<&Json>, default_id: &str) -> Result<KeybindingTarget, String> {
    let command = match value {
        Some(value) => value
            .as_str()
            .filter(|command| !command.trim().is_empty())
            .ok_or("command 必须是非空字符串")?,
        None => default_id,
    };
    let id = if command.starts_with("winc.external-tools.") {
        command.to_owned()
    } else {
        format!("winc.external-tools.{command}")
    };
    Ok(KeybindingTarget::Command(id))
}

/// 按空格把一行参数拆成多个：引号里的空格不拆，引号本身去掉；未闭合的引号按原文收尾。
pub fn shell_split(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote = None::<char>;
    for ch in text.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => word.push(ch),
            None if ch == '\'' || ch == '"' => quote = Some(ch),
            None if ch.is_whitespace() => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            }
            None => word.push(ch),
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

/// [`shell_split`] 的逆操作：含空格或引号的参数用单引号包住，其余原样。
pub fn shell_join(word: &str) -> String {
    if word.contains('\'') || (word.chars().all(|ch| !ch.is_whitespace()) && !word.contains('"')) {
        word.to_owned()
    } else {
        format!("'{word}'")
    }
}

fn menu_location(name: &str) -> Option<MenuLocation> {
    Some(match name {
        "file" => MenuLocation::File,
        "folder" => MenuLocation::Folder,
        "tab" => MenuLocation::Tab,
        "editor" => MenuLocation::Editor,
        "selection" => MenuLocation::Selection,
        "project" => MenuLocation::Project,
        "commit" => MenuLocation::Commit,
        "change" => MenuLocation::Change,
        "branch" => MenuLocation::Branch,
        "tag" => MenuLocation::Tag,
        "stash" => MenuLocation::Stash,
        "repository" => MenuLocation::Repository,
        _ => return None,
    })
}

fn button_location(name: &str) -> Option<ButtonLocation> {
    Some(match name {
        "tabBar" => ButtonLocation::TabBar,
        "statusBar" => ButtonLocation::StatusBar,
        "sidebar" => ButtonLocation::Sidebar,
        "toolbar" => ButtonLocation::Toolbar,
        "gitCommit" => ButtonLocation::GitCommit,
        _ => return None,
    })
}

fn parse_menus(value: Option<&Json>, command_id: &str) -> Result<Vec<Menu>, String> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let items = value.as_array().ok_or("menus 必须是数组")?;
    let mut menus = Vec::with_capacity(items.len());
    for (entry, item) in items.iter().enumerate() {
        let object = item.as_object().ok_or("menus 项必须是对象")?;
        let target = external_target(object.get("command"), command_id)?;
        let values = object
            .get("where")
            .and_then(Json::as_array)
            .ok_or("menus[].where 必须是数组")?;
        if values.is_empty() {
            return Err("menus[].where 不能为空".to_owned());
        }
        let mut locations = Vec::new();
        for value in values {
            let name = value.as_str().ok_or("menus[].where 必须是字符串数组")?;
            let location = menu_location(name).ok_or_else(|| format!("未知菜单位置 {name}"))?;
            if !locations.contains(&location) {
                locations.push(location);
            }
        }
        let title = match object.get("title") {
            Some(value) => Some(
                value
                    .as_str()
                    .ok_or("menus[].title 必须是字符串")?
                    .to_owned(),
            ),
            None => None,
        };
        let position = match object.get("position").and_then(Json::as_str) {
            Some("start") => MenuPosition::Start,
            _ => MenuPosition::End,
        };
        let when = parse_when(object.get("when"))?;
        menus.push(Menu {
            target,
            locations,
            title,
            icon: None,
            position,
            when,
            entry,
        });
    }
    Ok(menus)
}

fn parse_buttons(value: Option<&Json>, command_id: &str) -> Result<Vec<Button>, String> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let items = value.as_array().ok_or("buttons 必须是数组")?;
    let mut buttons = Vec::with_capacity(items.len());
    for (entry, item) in items.iter().enumerate() {
        let object = item.as_object().ok_or("buttons 项必须是对象")?;
        let title = required_string(object, "title")?.to_owned();
        let target = external_target(object.get("command"), command_id)?;
        let location = match object.get("where").and_then(Json::as_str) {
            Some(name) => button_location(name).ok_or_else(|| format!("未知按钮位置 {name}"))?,
            None => ButtonLocation::Toolbar,
        };
        let icon = object.get("icon").and_then(ButtonIcon::from_json);
        let when = parse_when(object.get("when"))?;
        buttons.push(Button {
            target,
            location,
            title,
            icon,
            when,
            entry,
        });
    }
    Ok(buttons)
}

fn parse_keybindings(
    value: Option<&Json>,
    command_id: &str,
    default_platforms: Platforms,
) -> Result<Vec<Keybinding>, String> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let items = value.as_array().ok_or("keybindings 必须是数组")?;
    let mut bindings = Vec::with_capacity(items.len());
    for item in items {
        let object = item.as_object().ok_or("keybindings 项必须是对象")?;
        let key = required_string(object, "key")?.to_owned();
        let target = external_target(object.get("command"), command_id)?;
        let platforms = if object.get("platforms").is_some() {
            parse_platforms(object.get("platforms"))?
        } else {
            default_platforms
        };
        let when = parse_when(object.get("when"))?;
        bindings.push(Keybinding {
            key,
            languages: None,
            target,
            platforms,
            when,
        });
    }
    Ok(bindings)
}

fn required_string<'a>(
    object: &'a std::collections::BTreeMap<String, Json>,
    key: &str,
) -> Result<&'a str, String> {
    object
        .get(key)
        .and_then(Json::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("{key} 必须是非空字符串"))
}

fn string_array(value: Option<&Json>, field: &str) -> Result<Vec<String>, String> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let items = value
        .as_array()
        .ok_or(format!("{field} 必须是字符串数组"))?;
    items
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{field} 必须是字符串数组"))
        })
        .collect()
}

fn env_pairs(value: Option<&Json>) -> Result<Vec<(String, String)>, String> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let object = value.as_object().ok_or("env 必须是对象")?;
    let mut pairs = Vec::new();
    for (key, value) in object {
        let value = value.as_str().ok_or("env 的值必须是字符串")?;
        pairs.push((key.clone(), value.to_owned()));
    }
    Ok(pairs)
}

fn parse_platforms(value: Option<&Json>) -> Result<Platforms, String> {
    let Some(value) = value else {
        return Ok(Platforms::ALL);
    };
    let items = value.as_array().ok_or("platforms 必须是字符串数组")?;
    if items.is_empty() {
        return Err("platforms 不能为空".to_owned());
    }
    let mut platforms = Platforms::default();
    for item in items {
        let name = item.as_str().ok_or("platforms 必须是字符串数组")?;
        let platform = match name {
            "macos" => Platform::Macos,
            "linux" => Platform::Linux,
            "windows" => Platform::Windows,
            other => return Err(format!("未知平台 {other}")),
        };
        platforms = platforms.with(platform);
    }
    Ok(platforms)
}

fn parse_stdin(value: Option<&Json>) -> Result<CommandStdin, String> {
    let Some(value) = value else {
        return Ok(CommandStdin::None);
    };
    match value.as_str().ok_or("stdin 必须是字符串")? {
        "none" => Ok(CommandStdin::None),
        "selection" => Ok(CommandStdin::Selection),
        "selectionJson" => Ok(CommandStdin::SelectionJson),
        "codeBlockJson" => Ok(CommandStdin::CodeBlockJson),
        "document" => Ok(CommandStdin::Document),
        other => Err(format!("未知 stdin {other}")),
    }
}

fn parse_output(value: Option<&Json>) -> Result<CommandOutput, String> {
    let Some(value) = value else {
        return Ok(CommandOutput::Notify);
    };
    if let Some(name) = value.as_str() {
        return match name {
            "notify" => Ok(CommandOutput::Notify),
            "notifyPlain" => Ok(CommandOutput::NotifyPlain),
            "popup" => Ok(CommandOutput::Popup),
            "replaceSelection" => Ok(CommandOutput::ReplaceSelection),
            "replaceSelectionAndKeep" => Ok(CommandOutput::ReplaceSelectionAndKeep),
            "insert" => Ok(CommandOutput::Insert),
            "replaceDocument" => Ok(CommandOutput::ReplaceDocument),
            "newDocument" => Ok(CommandOutput::NewDocument {
                language: None,
                split: None,
            }),
            "clipboard" => Ok(CommandOutput::Clipboard),
            "openFolder" => Ok(CommandOutput::OpenFolder),
            other => Err(format!("未知 output {other}")),
        };
    }
    let object = value.as_object().ok_or("output 必须是字符串或对象")?;
    if let Some(open) = object.get("open") {
        let path = open
            .get("path")
            .and_then(Json::as_str)
            .ok_or("output.open.path 必须是字符串")?;
        return Ok(CommandOutput::Open {
            path: path.to_owned(),
        });
    }
    if let Some(new_document) = object.get("newDocument") {
        let language = new_document
            .get("language")
            .and_then(Json::as_str)
            .map(str::to_owned);
        let split = match new_document.get("split").and_then(Json::as_str) {
            None => None,
            Some("left") => Some(Split::Left),
            Some("right") => Some(Split::Right),
            Some("up") => Some(Split::Up),
            Some("down") => Some(Split::Down),
            Some(other) => return Err(format!("未知 output.newDocument.split {other}")),
        };
        return Ok(CommandOutput::NewDocument { language, split });
    }
    Err("output 对象只支持 open 与 newDocument".to_owned())
}

fn parse_save(value: Option<&Json>) -> Result<CommandSave, String> {
    let Some(value) = value else {
        return Ok(CommandSave::None);
    };
    match value.as_str().ok_or("save 必须是字符串")? {
        "none" => Ok(CommandSave::None),
        "file" => Ok(CommandSave::File),
        "all" => Ok(CommandSave::All),
        other => Err(format!("未知 save {other}")),
    }
}

fn parse_when(value: Option<&Json>) -> Result<When, String> {
    let Some(value) = value else {
        return Ok(When::default());
    };
    let object = value.as_object().ok_or("when 必须是对象")?;
    let list = |key: &str| -> Result<Option<Vec<String>>, String> {
        let Some(value) = object.get(key) else {
            return Ok(None);
        };
        Ok(Some(string_array(Some(value), key)?))
    };
    let remote = match object.get("remote") {
        Some(value) => Some(value.as_bool().ok_or("when.remote 必须是布尔值")?),
        None => None,
    };
    let platforms = match object.get("platforms") {
        Some(value) => Some(parse_platforms(Some(value))?),
        None => None,
    };
    Ok(When {
        languages: list("languages")?,
        extensions: list("extensions")?,
        file_names: list("fileNames")?,
        project_files: list("projectFiles")?,
        git_hosts: list("gitHosts")?,
        remote,
        platforms,
        ..When::default()
    })
}

#[cfg(test)]
mod tests;
