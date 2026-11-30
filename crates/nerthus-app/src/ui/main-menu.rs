//! Main menu contents shared by the native macOS menu bar and egui.

use egui::{Color32, Ui};
use nerthus_engine::StateOverride;

use crate::document::{CombineKind, PortalState, TabTarget};
use crate::editor::{Editor, PREVIEW_RESOLUTIONS, RenderMode};
use crate::files::FileCommand;
use crate::theme;
use crate::ui::UiState;
use crate::ui::commands::Command;
use crate::ui::graph_canvas::{node_color, node_icon};
use crate::ui::graph_commands::GraphCommand;
use crate::ui::tool_commands::ToolCommand;
use crate::ui::widgets::{Tooltips, check_item, menu_item_enabled, menu_separator, menu_style, submenu};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct MainMenu {
    pub title: String,
    pub entries: Vec<MenuEntry>,
    pub icon: Option<String>,
    pub accent: Option<Color32>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum MenuEntry {
    Action {
        label: String,
        shortcut: &'static str,
        enabled: bool,
        checked: Option<bool>,
        command: Option<Command>,
        icon: Option<String>,
        accent: Option<Color32>,
        tooltip: Option<String>,
        secondary_command: Option<Command>,
    },
    Separator,
    Submenu(MainMenu),
}

impl MainMenu {
    fn new(title: impl Into<String>, entries: Vec<MenuEntry>) -> Self {
        Self {
            title: title.into(),
            entries,
            icon: None,
            accent: None,
        }
    }
}

impl MenuEntry {
    fn set_appearance(&mut self, shown_icon: impl Into<String>, shown_accent: Option<Color32>) {
        match self {
            Self::Action { icon, accent, .. } => {
                *icon = Some(shown_icon.into());
                *accent = shown_accent;
            }
            Self::Submenu(menu) => {
                menu.icon = Some(shown_icon.into());
                menu.accent = shown_accent;
            }
            Self::Separator => {}
        }
    }

    fn set_enabled(&mut self, value: bool) {
        if let Self::Action { enabled, .. } = self {
            *enabled = value;
        }
    }

    fn set_tooltip(&mut self, value: String) {
        if let Self::Action { tooltip, .. } = self {
            *tooltip = Some(value);
        }
    }
}

fn action(label: impl Into<String>, shortcut: &'static str, command: Command) -> MenuEntry {
    MenuEntry::Action {
        label: label.into(),
        shortcut,
        enabled: true,
        checked: None,
        command: Some(command),
        icon: None,
        accent: None,
        tooltip: None,
        secondary_command: None,
    }
}

fn styled_action(icon: &str, accent: Option<Color32>, label: impl Into<String>, shortcut: &'static str, command: Command) -> MenuEntry {
    let mut entry = action(label, shortcut, command);
    entry.set_appearance(icon, accent);
    entry
}

fn enabled_action(label: impl Into<String>, shortcut: &'static str, command: Command, enabled: bool) -> MenuEntry {
    let mut entry = action(label, shortcut, command);
    entry.set_enabled(enabled);
    entry
}

fn checked_action(label: impl Into<String>, shortcut: &'static str, command: Command, selected: bool) -> MenuEntry {
    let mut entry = action(label, shortcut, command);
    if let MenuEntry::Action { checked, .. } = &mut entry {
        *checked = Some(selected);
    }
    entry
}

fn caption(label: &str) -> MenuEntry {
    MenuEntry::Action {
        label: label.to_string(),
        shortcut: "",
        enabled: false,
        checked: None,
        command: None,
        icon: None,
        accent: None,
        tooltip: None,
        secondary_command: None,
    }
}

fn submenu_entry(title: impl Into<String>, entries: Vec<MenuEntry>) -> MenuEntry {
    MenuEntry::Submenu(MainMenu::new(title, entries))
}

/// Build from the current document so enabled states, checks and dynamic
/// submenus agree across both platform presentations.
pub(super) fn build_menus(editor: &Editor, ui_state: &UiState) -> Vec<MainMenu> {
    vec![
        file_menu(editor),
        edit_menu(editor, ui_state),
        graph_menu(editor, ui_state),
        node_menu(editor, ui_state.graph.tab),
        preview_menu(editor),
        project_menu(),
        tools_menu(editor),
        help_menu(),
    ]
}

pub(super) fn show_entries(ui: &mut Ui, entries: &[MenuEntry], commands: &mut Vec<Command>) {
    menu_style(ui);
    for entry in entries {
        match entry {
            MenuEntry::Separator => menu_separator(ui),
            MenuEntry::Submenu(menu) => {
                submenu(ui, menu.icon.as_deref(), menu.accent, &menu.title, |ui| {
                    show_entries(ui, &menu.entries, commands);
                });
            }
            MenuEntry::Action {
                label,
                shortcut,
                enabled,
                checked,
                command,
                icon,
                accent,
                tooltip,
                secondary_command,
            } => {
                let response = match checked {
                    Some(selected) if icon.is_none() => {
                        let scope = ui.add_enabled_ui(*enabled, |ui| check_item(ui, *selected, label, shortcut));
                        scope.inner
                    }
                    _ => menu_item_enabled(ui, icon.as_deref(), *accent, label, shortcut, *enabled),
                };
                let response = match tooltip {
                    Some(text) => response.tooltip(text),
                    None => response,
                };
                let requested = if response.secondary_clicked() {
                    secondary_command.as_ref()
                } else if response.clicked() {
                    command.as_ref()
                } else {
                    None
                };
                if let Some(command) = requested {
                    commands.push(command.clone());
                }
            }
        }
    }
}

pub(super) fn file_menu(editor: &Editor) -> MainMenu {
    let recent_entries = recent_entries(editor);
    let mut entries = vec![
        styled_action("file-broken", Some(theme::ACCENT_PRIMARY), "新建", "Ctrl N", Command::NewProject),
        styled_action("folder", None, "打开…", "Ctrl O", Command::Open),
        submenu_entry("最近打开", recent_entries),
        action("打开示例…", "", Command::File(FileCommand::OpenExamples)),
        styled_action("input-spark", Some(theme::ACCENT_YELLOW), "启动对话框", "", Command::File(FileCommand::StartDialog)),
        MenuEntry::Separator,
        styled_action("device-floppy", Some(theme::ACCENT_BLUE), "保存…", "Ctrl S", Command::Save),
        styled_action("device-floppy", None, "另存为…", "Ctrl Shift S", Command::SaveAs),
        styled_action("copy-plus", None, "增量保存", "", Command::File(FileCommand::SaveIncremental)),
        MenuEntry::Separator,
    ];
    let web = cfg!(target_arch = "wasm32");
    if !web {
        entries.push(action("修复文件…", "", Command::File(FileCommand::RepairFile)));
        let imports = [
            ("宏…", FileCommand::ImportMacro),
            ("图表…", FileCommand::ImportGraph),
            ("TORLET...", FileCommand::ImportTorlet),
            ("图像…", FileCommand::ImportImage),
        ];
        let mut import_entries = Vec::new();
        for (label, command) in imports {
            import_entries.push(action(label, "", Command::File(command)));
        }
        entries.push(submenu_entry("导入", import_entries));
    }
    let mut export_entries = Vec::new();
    if !web {
        export_entries.push(action("宏…", "", Command::File(FileCommand::ExportMacro)));
    }
    export_entries.push(action("TORLET...", "", Command::File(FileCommand::ExportTorlet)));
    entries.push(submenu_entry("导出", export_entries));
    let mut share = caption("分享…");
    share.set_appearance("file-barcode", None);
    entries.push(share);
    if !web {
        entries.push(MenuEntry::Separator);
        let mut exit = action("退出", "Alt F4", Command::Exit);
        if let MenuEntry::Action { accent, .. } = &mut exit {
            *accent = Some(theme::ACCENT_RED);
        }
        entries.push(exit);
    }
    MainMenu::new("文件", entries)
}

fn recent_entries(editor: &Editor) -> Vec<MenuEntry> {
    let mut entries = vec![caption("最近文件")];
    let existing = editor.user.recent.files().iter().filter(|file| file.is_file());
    for (index, file) in existing.enumerate() {
        let name = file.file_stem().map(|stem| stem.to_string_lossy().to_string()).unwrap_or_default();
        let mut entry = action(name, "", Command::OpenRecent(file.clone()));
        entry.set_appearance(format!("number-{}-small", index + 1), None);
        let modified = file.metadata().and_then(|metadata| metadata.modified()).ok();
        let modified_text = modified
            .map(|time| chrono::DateTime::<chrono::Local>::from(time).format("%-m/%-d/%Y %-I:%M:%S %p").to_string())
            .unwrap_or_default();
        entry.set_tooltip(format!("{}\n修改时间：{modified_text}", file.display()));
        entries.push(entry);
    }
    entries.push(MenuEntry::Separator);
    entries.push(action("打开自动保存…", "", Command::File(FileCommand::OpenAutosave)));
    entries
}

pub(super) fn edit_menu(editor: &Editor, ui_state: &UiState) -> MainMenu {
    let has_selection = !editor.selection.is_empty();
    let graph = &ui_state.graph;
    let can_rename = has_selection || !graph.selected_groups.is_empty() || graph.selected_note.is_some();
    let can_delete = can_rename || !graph.selected_connections.is_empty();
    let active = editor.active_node().and_then(|id| editor.document.node(id));
    let copied_type = editor.copied_node.as_ref().map(|copied| copied.type_name.as_str());
    let can_paste_properties = active.is_some_and(|node| copied_type == Some(node.type_name.as_str()));
    let mut undo = styled_action("arrow-back-up", None, "撤销", "Ctrl Z", Command::Undo);
    undo.set_enabled(editor.document.can_undo());
    let mut redo = styled_action("arrow-forward-up", None, "重做", "Ctrl Y", Command::Redo);
    redo.set_enabled(editor.document.can_redo());
    let mut paste = styled_action("clipboard-copy", None, "粘贴", "Ctrl V", Command::Graph(GraphCommand::Paste));
    paste.set_enabled(editor.node_clipboard.is_some());
    let mut duplicate = styled_action("stack", None, "创建副本", "Ctrl D", Command::Duplicate);
    duplicate.set_enabled(has_selection);
    let mut delete = styled_action("square-rounded-x", Some(theme::ACCENT_RED), "删除", "Del", Command::Delete);
    delete.set_enabled(can_delete);
    let entries = vec![
        undo,
        redo,
        MenuEntry::Separator,
        enabled_action("剪切", "Ctrl X", Command::Graph(GraphCommand::Cut), has_selection),
        enabled_action("复制", "Ctrl C", Command::Graph(GraphCommand::Copy), has_selection),
        paste,
        MenuEntry::Separator,
        enabled_action("复制属性", "", Command::CopyProperties, active.is_some()),
        enabled_action("粘贴属性", "", Command::Graph(GraphCommand::PastePropertiesToActive), can_paste_properties),
        MenuEntry::Separator,
        enabled_action("重命名", "F2", Command::Rename, can_rename),
        duplicate,
        MenuEntry::Separator,
        delete,
    ];
    MainMenu::new("编辑", entries)
}

pub(super) fn graph_menu(editor: &Editor, ui_state: &UiState) -> MainMenu {
    let mut entries = graph_command_entries(editor, ui_state);
    entries.push(MenuEntry::Separator);
    if !cfg!(target_arch = "wasm32") {
        entries.push(MenuEntry::Submenu(bake_menu(editor, false)));
    }
    entries.push(MenuEntry::Separator);
    let bookmark_entries = bookmark_entries(editor, ui_state);
    entries.push(submenu_entry("书签", bookmark_entries));
    MainMenu::new("Graph", entries)
}

pub(super) fn graph_command_entries(editor: &Editor, ui_state: &UiState) -> Vec<MenuEntry> {
    vec![
        styled_action("square-rounded-plus-2", Some(theme::ACCENT_BLUE), "新建图表标签页", "", Command::NewGraphTab),
        styled_action("note", Some(theme::ACCENT_STRONG_YELLOW), "添加注释", "", Command::AddNote),
        MenuEntry::Separator,
        caption("缩放"),
        styled_action("zoom-scan", None, "全图", "Ctrl 0", Command::ZoomExtents),
        action("重置缩放", "Ctrl 1", Command::ZoomReset),
        action("当前选择", "Ctrl 2", Command::ZoomSelection),
        MenuEntry::Separator,
        caption("图表画布"),
        checked_action("显示网格", "", Command::ToggleGrid, ui_state.graph.show_grid),
        checked_action("吸附到网格", "", Command::ToggleSnapToGrid, ui_state.graph.snap_to_grid),
        checked_action("吸附到对象", "", Command::Graph(GraphCommand::ToggleSnapToItems), editor.user.options.snap_to_items()),
    ]
}

pub(super) fn bookmark_entries(editor: &Editor, ui_state: &UiState) -> Vec<MenuEntry> {
    let mut entries = vec![styled_action("bookmark-plus", None, "添加书签", "", Command::AddBookmark)];
    let bookmarks = editor.document.bookmarks();
    let mut remove_entries = Vec::new();
    if !bookmarks.is_empty() {
        entries.push(MenuEntry::Separator);
    }
    for id in bookmarks {
        let Some(node) = editor.document.node(id) else { continue };
        let removing = ui_state.graph.bookmark_removing == Some(id);
        let label = if removing { "移除？" } else { &node.name };
        let command = if removing { Command::RemoveBookmark(id) } else { Command::GoToBookmark(id) };
        let mut entry = action(label, "", command);
        entry.set_appearance(node_icon(&node.type_name), Some(node_color(node)));
        if let MenuEntry::Action { secondary_command, .. } = &mut entry {
            *secondary_command = Some(Command::ArmBookmarkRemoval(id));
        }
        entries.push(entry);
        remove_entries.push(action(node.name.clone(), "", Command::RemoveBookmark(id)));
    }
    if cfg!(target_os = "macos") && !remove_entries.is_empty() {
        entries.push(MenuEntry::Separator);
        entries.push(submenu_entry("移除书签", remove_entries));
    }
    entries
}

pub(super) fn bake_menu(editor: &Editor, reload_item: bool) -> MainMenu {
    let selected = editor.active_node().and_then(|id| editor.document.node(id));
    let selected_baked = selected.is_some_and(|node| StateOverride::of(node) == StateOverride::Baked);
    let any_baked = !editor.baked_nodes().is_empty();
    let resolution = editor.document.build_definition().bake_resolution;
    let can_bake = selected.is_some() && !selected_baked;
    let label = match selected {
        Some(node) if can_bake => super::menus::bake_estimate(editor, node.id, resolution),
        _ => "烘焙所选".to_string(),
    };
    let mut bake_selected = styled_action("matchstick", None, label, "", Command::BakeSelected);
    bake_selected.set_enabled(can_bake);
    let mut unbake_selected = styled_action("fire-extinguisher", None, "取消烘焙所选", "", Command::UnbakeSelected);
    unbake_selected.set_enabled(selected_baked);
    let mut unbake_all = styled_action("fire-hydrant", Some(theme::ACCENT_MUTED_RED), "取消全部烘焙", "", Command::UnbakeAll);
    unbake_all.set_enabled(any_baked);
    let mut entries = vec![
        bake_selected,
        styled_action("file-shred", None, "烘焙所需节点", "", Command::BakeRequiredNodes),
        enabled_action("强制加载烘焙缓存", "", Command::ForceLoadBakedCache, any_baked),
        MenuEntry::Separator,
        unbake_selected,
        unbake_all,
        MenuEntry::Separator,
        caption("分辨率"),
    ];
    for size in [1024, 2048, 4096, 8192, 16384] {
        let label = format!("{size} x {size}");
        entries.push(checked_action(label, "", Command::SetBakeResolution(size), size == resolution));
    }
    entries.push(MenuEntry::Separator);
    if reload_item {
        entries.push(action("重新加载智能缓存到内存", "", Command::ReloadSmartCache));
        entries.push(MenuEntry::Separator);
    }
    entries.push(caption("缓存到磁盘"));
    entries.push(checked_action("关闭文件时", "", Command::TogglePersistOnSave, editor.persist_on_save()));
    entries.push(checked_action("空闲时", "", Command::ToggleFreezeWhenIdle, crate::disk_cache::freeze_when_idle()));
    entries.push(styled_action("trash-x", Some(theme::ACCENT_MUTED_RED), "删除缓存", "", Command::DeleteDiskCache));
    MainMenu::new("烘焙", entries)
}

pub(super) fn node_menu(editor: &Editor, current_tab: usize) -> MainMenu {
    let has_selection = !editor.selection.is_empty();
    let exporting = editor
        .active_node()
        .and_then(|id| editor.document.export_settings(id))
        .is_some_and(|settings| settings.enabled);
    let export_accent = exporting.then_some(theme::ACCENT_PRIMARY);
    let mut refresh = styled_action("rotate-360", Some(theme::ACCENT_GREEN), "刷新", "F5", Command::Refresh);
    refresh.set_enabled(has_selection);
    let mut bypass = styled_action("road-sign", None, "旁路", "B", Command::Bypass);
    bypass.set_enabled(has_selection);
    let mut export = styled_action("device-floppy", export_accent, "标记为导出", "F3", Command::MarkForExport);
    export.set_enabled(has_selection);
    if let MenuEntry::Action { checked, .. } = &mut export {
        *checked = Some(exporting);
    }
    let mut viewport = styled_action(
        "picture-in-picture",
        Some(theme::ACCENT_MUTED_BLUE),
        "锁定 2D 视口",
        "Ctrl F6",
        Command::ShowLocked2DViewport,
    );
    viewport.set_enabled(has_selection);
    let combine_entries = vec![
        action("合并为输入", "", Command::Graph(GraphCommand::Combine(CombineKind::Inputs))),
        action("混合器作为颜色层", "", Command::Graph(GraphCommand::Combine(CombineKind::Mixer))),
        action("图层作为普通层", "", Command::Graph(GraphCommand::Combine(CombineKind::Layers))),
    ];
    let mut combine = submenu_entry("合并节点", combine_entries);
    combine.set_appearance("arrows-join-2", Some(theme::ACCENT_MUTED_ORANGE));
    let portal_entries = portal_entries(editor);
    let mut portals = submenu_entry("将端口转换为门户", portal_entries);
    portals.set_appearance("keyframe", None);
    let tab_entries = tab_entries(editor, current_tab);
    let preset_entries = preset_entries(editor);
    let entries = vec![
        refresh,
        MenuEntry::Separator,
        bypass,
        enabled_action("锁定预览到节点", "F", Command::LockPreview, has_selection),
        export,
        enabled_action("重置", "Ctrl R", Command::ResetNode, has_selection),
        enabled_action("变异", "", Command::Graph(GraphCommand::Mutate), has_selection),
        MenuEntry::Separator,
        viewport,
        MenuEntry::Separator,
        styled_action("arrow-left-rhombus", Some(theme::ACCENT_PURPLE), "选择上游", "", Command::SelectUpstream),
        styled_action("arrow-right-rhombus", Some(theme::ACCENT_PURPLE), "选择下游", "", Command::SelectDownstream),
        MenuEntry::Separator,
        styled_action("layers-linked", None, "成组 / 解组", "", Command::Graph(GraphCommand::GroupUngroup)),
        combine,
        MenuEntry::Separator,
        portals,
        MenuEntry::Separator,
        submenu_entry("移动到标签页", tab_entries),
        MenuEntry::Separator,
        submenu_entry("预设", preset_entries),
    ];
    MainMenu::new("Node", entries)
}

pub(super) fn portal_entries(editor: &Editor) -> Vec<MenuEntry> {
    let Some(node) = editor.active_node().and_then(|id| editor.document.node(id)) else {
        return Vec::new();
    };
    let mut outputs: Vec<_> = node.ports.iter().filter(|port| port.is_output()).collect();
    outputs.sort_by_key(|port| (!port.is_primary(), port.name.clone()));
    let mut entries = Vec::new();
    for port in outputs {
        let command = GraphCommand::TogglePortPortal {
            node: node.id,
            port: port.name.clone(),
        };
        let mut entry = action(port.name.clone(), "", Command::Graph(command));
        if PortalState::of(port).is_portal() {
            entry.set_appearance("square-rounded-x", Some(theme::ACCENT_RED));
        }
        entries.push(entry);
    }
    entries
}

pub(super) fn tab_entries(editor: &Editor, current_tab: usize) -> Vec<MenuEntry> {
    let tabs = editor.document.graph_tabs();
    let mut entries = Vec::new();
    for tab in &tabs {
        if tab.index != current_tab {
            let command = GraphCommand::MoveToTab(TabTarget::Existing(tab.index));
            entries.push(action(tab.name.clone(), "", Command::Graph(command)));
        }
    }
    if tabs.len() > 1 {
        entries.push(MenuEntry::Separator);
    }
    entries.push(action("新建图表", "", Command::Graph(GraphCommand::MoveToTab(TabTarget::New))));
    entries
}

pub(super) fn preset_entries(editor: &Editor) -> Vec<MenuEntry> {
    let node = editor.active_node().and_then(|id| editor.document.node(id));
    let spec = node.and_then(|node| nerthus_engine::Catalogue::get().node(&node.type_name));
    let node_type = spec.map(|spec| spec.name.as_str()).unwrap_or("none");
    let create = match node {
        Some(node) => action("创建预设", "", Command::CreatePreset(node.id)),
        None => {
            let mut entry = caption("创建预设");
            entry.set_enabled(true);
            entry
        }
    };
    let mut entries = vec![create];
    let presets = editor.presets.of_type(node_type);
    if presets.is_empty() {
        entries.push(caption("未找到预设…"));
        return entries;
    }
    entries.push(MenuEntry::Separator);
    for preset in presets {
        let mut entry = action(preset.name.clone(), "", Command::ApplyPreset(preset.name.clone()));
        if let Some(description) = &preset.description {
            if !description.is_empty() {
                entry.set_tooltip(description.clone());
            }
        }
        entries.push(entry);
    }
    entries
}

pub(super) fn preview_menu(editor: &Editor) -> MainMenu {
    let mut entries = vec![caption("分辨率")];
    for size in PREVIEW_RESOLUTIONS {
        let label = format!("{size} x {size}");
        entries.push(checked_action(label, "", Command::SetPreviewResolution(size), editor.preview_resolution == size));
    }
    entries.push(MenuEntry::Separator);
    let web = cfg!(target_arch = "wasm32");
    if !web {
        entries.push(caption("视口"));
        entries.extend(viewport_entries(editor));
        entries.push(MenuEntry::Separator);
    }
    if super::regions::menus_visible(editor) {
        let region_entries = region_entries(editor, true);
        entries.push(submenu_entry("区域", region_entries));
        entries.push(MenuEntry::Separator);
    }
    let engine_text = if editor.engine_active { "引擎运行中" } else { "引擎已暂停" };
    entries.push(styled_action("engine", Some(theme::ACCENT_GREEN), engine_text, "", Command::ToggleEngine));
    entries.push(styled_action("hexagon-off", Some(theme::ACCENT_BLUE), "清理内存", "", Command::CleanMemory));
    entries.push(action("清除缓存", "", Command::ClearCache));
    entries.push(MenuEntry::Separator);
    entries.push(action("全部重建", "", Command::RefreshAll));
    entries.push(MenuEntry::Separator);
    if !web {
        entries.push(caption("截图"));
        entries.push(styled_action("camera", Some(theme::ACCENT_STRONG_GREEN), "保存截图", "F9", Command::SaveScreenshot));
        let screenshot_entries = screenshot_entries(editor);
        entries.push(submenu_entry("截图选项", screenshot_entries));
        entries.push(MenuEntry::Separator);
        entries.push(styled_action("view-360-number", None, "录制转台动画", "", Command::ShowTurntable));
        entries.push(MenuEntry::Separator);
    }
    entries.push(caption("预览渲染器"));
    let modes = [
        (RenderMode::Data, "可视化数据（关闭渲染）"),
        (RenderMode::Clay, "白模渲染"),
        (RenderMode::Realistic, "写实渲染"),
    ];
    for (mode, label) in modes {
        entries.push(checked_action(label, "", Command::SetRenderMode(mode), editor.render_mode == mode));
    }
    MainMenu::new("Preview", entries)
}

pub(super) fn viewport_entries(editor: &Editor) -> Vec<MenuEntry> {
    let floating = editor.user.options.viewport_floating();
    let mut entries = Vec::new();
    for (label, value) in [("嵌入", false), ("悬浮", true)] {
        let mut entry = checked_action(label, "", Command::SetViewportFloating(value), floating == value);
        if floating == value {
            if let MenuEntry::Action { command, .. } = &mut entry {
                *command = None;
            }
        }
        entries.push(entry);
    }
    entries
}

pub(super) fn region_entries(editor: &Editor, edit_regions: bool) -> Vec<MenuEntry> {
    let previewed = editor.preview_region.as_deref();
    let mut entries = vec![
        checked_action("整片地形", "", Command::PreviewRegion(None), previewed.is_none()),
        MenuEntry::Separator,
        caption("区域"),
    ];
    if editor.preview_node.is_none() {
        return entries;
    }
    for region in editor.document.regions() {
        let selected = previewed == Some(region.name.as_str());
        let command = Command::PreviewRegion(Some(region.name.clone()));
        entries.push(checked_action(region.name, "", command, selected));
    }
    entries.push(MenuEntry::Separator);
    entries.push(action("保存当前节点预览", "", Command::SaveRegionReference));
    if edit_regions {
        entries.push(action("编辑区域", "", Command::EditRegions));
    }
    entries
}

pub(super) fn screenshot_entries(editor: &Editor) -> Vec<MenuEntry> {
    let mut entries = vec![
        action("图表截图另存为…", "", Command::SaveGraphScreenshotAs),
        action("视口截图另存为…", "Ctrl F9", Command::SaveViewportScreenshotAs),
        action("打开截图文件夹", "", Command::OpenScreenshotsFolder),
        MenuEntry::Separator,
        caption("分辨率"),
    ];
    for (scale, label) in [(1, "1x"), (2, "2x"), (4, "4x")] {
        entries.push(checked_action(label, "", Command::SetScreenshotScale(scale), editor.screenshot_supersample == scale));
    }
    entries
}

pub(super) fn project_menu() -> MainMenu {
    let mut entries = Vec::new();
    let web = cfg!(target_arch = "wasm32");
    if !web {
        entries.push(styled_action(
            "atom2",
            Some(theme::ACCENT_GREEN),
            "构建并导出…",
            "Ctrl Shift B",
            Command::BuildAndExport,
        ));
        let mut batch = action("执行批量构建…", "", Command::BatchBuild);
        if let MenuEntry::Action { accent, .. } = &mut batch {
            *accent = Some(theme::ACCENT_MAGENTA);
        }
        entries.push(batch);
        let mut network = caption("执行网络构建…");
        network.set_appearance("timeline-event-plus", Some(theme::ACCENT_MAGENTA));
        entries.push(network);
        entries.push(MenuEntry::Separator);
    }
    entries.push(styled_action("settings", Some(theme::ACCENT_BLUE), "构建设置…", "Ctrl B", Command::BuildSettings));
    entries.push(MenuEntry::Separator);
    if !web {
        entries.push(caption("构建栈"));
        entries.push(action("打开构建文件夹", "", Command::OpenBuildFolder));
        entries.push(MenuEntry::Separator);
    }
    entries.push(caption("报告"));
    entries.push(styled_action("histogram", None, "统计", "", Command::ShowBuildStatistics));
    MainMenu::new("Project", entries)
}

const UI_SCALES: [(&str, f32); 8] = [
    ("80%", 0.8),
    ("100%", 1.0),
    ("110%", 1.1),
    ("120%", 1.2),
    ("125%", 1.25),
    ("130%", 1.3),
    ("150%", 1.5),
    ("175%", 1.75),
];

pub(super) fn tools_menu(editor: &Editor) -> MainMenu {
    let percent = (editor.user.options.ui_scale() * 100.0).round();
    let title = format!("界面缩放（{percent}%）");
    let mut scale_entries = Vec::new();
    for (label, scale) in UI_SCALES {
        scale_entries.push(action(label, "", Command::SetUiScale(scale)));
    }
    let mut entries = vec![submenu_entry(title, scale_entries), MenuEntry::Separator];
    let web = cfg!(target_arch = "wasm32");
    if !web {
        entries.push(styled_action(
            "report-medical",
            None,
            "运行诊断…",
            "",
            Command::Tools(ToolCommand::ShowDiagnostics),
        ));
        entries.push(action("构建产物浏览器…", "", Command::Tools(ToolCommand::ShowArtifactExplorer)));
        entries.push(MenuEntry::Separator);
    }
    entries.push(styled_action(
        "terminal-2",
        Some(theme::ACCENT_MUTED_GREEN),
        "控制台",
        "F12",
        Command::Tools(ToolCommand::ShowConsole),
    ));
    if !web {
        entries.push(checked_action(
            "详细日志",
            "",
            Command::Tools(ToolCommand::ToggleVerboseLogging),
            crate::logging::verbose(),
        ));
        let hint = match &editor.mcp.address {
            Some(address) => format!("正在监听 {address}"),
            None => "允许 AI 助手（如 Claude Code 等 MCP 客户端）编辑并构建当前项目".to_string(),
        };
        let mut mcp = checked_action("MCP 服务器", "", Command::Tools(ToolCommand::ToggleMcpServer), editor.mcp.address.is_some());
        mcp.set_tooltip(hint);
        entries.push(mcp);
    }
    entries.push(MenuEntry::Separator);
    entries.push(styled_action(
        "settings-2",
        Some(theme::ACCENT_MUTED_PURPLE),
        "选项…",
        "Ctrl Alt O",
        Command::ShowOptions(None),
    ));
    MainMenu::new("Tools", entries)
}

pub(super) fn help_menu() -> MainMenu {
    let guide = Command::Tools(ToolCommand::ShowDocs(crate::docs::HOME.to_string()));
    let reference = Command::Tools(ToolCommand::ShowDocs(crate::docs::NODE_REFERENCE.to_string()));
    let mut entries = vec![
        styled_action("help-square-rounded", Some(theme::ACCENT_BLUE), "用户指南", "", guide),
        styled_action("info-square-rounded", None, "节点参考", "", reference),
        styled_action("keyboard", None, "快捷键参考", "", Command::Tools(ToolCommand::ShowShortcuts)),
        MenuEntry::Separator,
        action("此版本有哪些新内容？", "", Command::Tools(ToolCommand::ShowWhatsNew)),
    ];
    if !cfg!(target_arch = "wasm32") {
        entries.push(action("检查更新", "", Command::Tools(ToolCommand::CheckForUpdates)));
        entries.push(MenuEntry::Separator);
        entries.push(styled_action("report-medical", None, "诊断…", "", Command::Tools(ToolCommand::ShowDiagnostics)));
    }
    entries.push(MenuEntry::Separator);
    entries.push(styled_action("versions", None, "关于 Nerthus", "", Command::Tools(ToolCommand::ShowAbout)));
    MainMenu::new("Help", entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Document;

    fn find_action<'a>(menu: &'a MainMenu, wanted: &str) -> &'a MenuEntry {
        menu.entries
            .iter()
            .find(|entry| matches!(entry, MenuEntry::Action { label, .. } if label == wanted))
            .expect("the requested action exists")
    }

    fn find_submenu<'a>(menu: &'a MainMenu, wanted: &str) -> &'a MainMenu {
        menu.entries
            .iter()
            .find_map(|entry| match entry {
                MenuEntry::Submenu(menu) if menu.title == wanted => Some(menu),
                _ => None,
            })
            .expect("the requested submenu exists")
    }

    #[test]
    fn menu_order_and_selection_availability_match_the_editor() {
        let mut editor = Editor::new(Document::new());
        let mut ui_state = UiState::default();
        let menus = build_menus(&editor, &ui_state);
        let titles: Vec<_> = menus.iter().map(|menu| menu.title.as_str()).collect();
        assert_eq!(titles, ["文件", "编辑", "图表", "节点", "预览", "项目", "工具", "帮助"]);
        let empty_edit = edit_menu(&editor, &ui_state);
        assert!(matches!(find_action(&empty_edit, "删除"), MenuEntry::Action { enabled: false, .. }));
        let node = editor.document.add_node("Mountain", [0.0, 0.0]).unwrap();
        ui_state.graph.selected_connections = vec![(node, "In".to_string())];
        let connection_edit = edit_menu(&editor, &ui_state);
        assert!(matches!(find_action(&connection_edit, "删除"), MenuEntry::Action { enabled: true, .. }));
        assert!(matches!(find_action(&connection_edit, "复制"), MenuEntry::Action { enabled: false, .. }));
        editor.select(Some(node));
        let selected_edit = edit_menu(&editor, &ui_state);
        assert!(matches!(find_action(&selected_edit, "复制"), MenuEntry::Action { enabled: true, .. }));
    }

    #[test]
    fn dynamic_submenus_keep_their_command_payloads() {
        let mut editor = Editor::new(Document::new());
        let ui_state = UiState::default();
        let node = editor.document.add_node("Mountain", [0.0, 0.0]).unwrap();
        editor.select(Some(node));
        editor.document.add_bookmark(node);
        let graph = graph_menu(&editor, &ui_state);
        let bookmarks = find_submenu(&graph, "书签");
        let name = &editor.document.node(node).unwrap().name;
        assert!(matches!(find_action(bookmarks, name), MenuEntry::Action { command: Some(Command::GoToBookmark(id)), .. } if *id == node));
        if cfg!(target_os = "macos") {
            let remove = find_submenu(bookmarks, "移除书签");
            assert!(matches!(find_action(remove, name), MenuEntry::Action { command: Some(Command::RemoveBookmark(id)), .. } if *id == node));
        }
        let node_menu = node_menu(&editor, 0);
        let presets = find_submenu(&node_menu, "预设");
        assert!(matches!(find_action(presets, "创建预设"), MenuEntry::Action { command: Some(Command::CreatePreset(id)), .. } if *id == node));
        let region = editor.document.add_region([0.0, 0.0]);
        editor.preview_node = Some(node);
        editor.preview_region = Some(region.clone());
        let preview = preview_menu(&editor);
        let regions = find_submenu(&preview, "区域");
        assert!(matches!(find_action(regions, &region), MenuEntry::Action { checked: Some(true), command: Some(Command::PreviewRegion(Some(name))), .. } if *name == region));
    }

    #[test]
    fn viewport_checkmarks_do_not_repeat_the_active_layout_command() {
        let mut editor = Editor::new(Document::new());
        for floating in [false, true] {
            editor.user.options.set_viewport_floating(floating);
            let preview = preview_menu(&editor);
            for (label, wanted) in [("嵌入", false), ("悬浮", true)] {
                let MenuEntry::Action { checked, command, .. } = find_action(&preview, label) else {
                    unreachable!()
                };
                assert_eq!(*checked, Some(floating == wanted));
                let expected = (floating != wanted).then_some(Command::SetViewportFloating(wanted));
                assert_eq!(*command, expected);
            }
        }
    }
}
