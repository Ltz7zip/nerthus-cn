//! Options' pages other than Compute (`GeneralTab`, `PathsTab`,
//! `ToolboxTab`, `GraphTab`, `NodeTab`, `DataViewTab`, `BuildTab`,
//! `CacheTab`, `ViewportTab`, `NavigationTab`, `LazyTab`,
//! `ExperimentalTab`). The pages work on copies of the user's options and
//! preferences: Accept Changes keeps every page's edits,
//! Cancel drops them, and Reset this page puts the page's settings back to
//! their defaults (to keep or drop in turn).
//!
//! Left out: the licence server, the Houdini server timeout, the old
//! memory pool, and sending crash reports and usage statistics (Nerthus
//! sends nothing; the boxes show, disabled).

use egui::text::{CCursor, CCursorRange};
use egui::{Align, Color32, Layout, Rect, RichText, Sense, Stroke, Ui, Vec2};
use serde_json::{json, Value};

use crate::theme;
use crate::ui::colour_button::{self, colour_button};
use crate::ui::editors;
use crate::ui::file_dialogs::{DialogKind, DialogRequest, FileDialogs};
use crate::ui::options_window::OptionsTab;
use crate::ui::widgets::{selectable_label, Tooltips};
use crate::user::{Preferences, UserOptions};

/// A setting a page changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Setting {
    /// A member of `User.options`.
    Option(&'static str),
    /// A member of `Preferences.options`, in its section (empty for the
    /// top level).
    Preference(&'static str, &'static str),
    /// `verbose.dat` (Enable Verbose Logging, for the next start).
    VerboseFile,
}

use Setting::{Option as Opt, Preference as Pref};

const GENERAL: [Setting; 7] = [
    Opt("Monitor"),
    Opt("MoveLazyCursor"),
    Opt("ShowAdvancedTools"),
    Pref("", "ShowOrphanVariableWarning"),
    Setting::VerboseFile,
    Pref("Locations", "UseProxy"),
    Pref("Locations", "Proxy"),
];
const PATHS: [Setting; 3] = [Opt("ThumbnailStorage"), Pref("Locations", "Documents"), Pref("Locations", "Projects")];
const TOOLBOX: [Setting; 12] = [
    Opt("ToolboxStyle"),
    Opt("ToolboxCompact"),
    Opt("ToolboxLeftAlignLabels"),
    Opt("ToolboxMode"),
    Opt("ToolboxMenus"),
    Opt("ShowIconsInToolbox"),
    Opt("ToolboxHighlightHighUse"),
    Opt("ToolboxPinHighUse"),
    Opt("ShowFamilyName"),
    Opt("ShowIconsInSearchResults"),
    Opt("MaximumSearchResults"),
    Opt("StackedSatelliteMaps"),
];
const GRAPH: [Setting; 5] = [Opt("GridSize"), Opt("ConfineShortcuts"), Opt("HideTabs"), Opt("HideBookmarkShortcuts"), Opt("RecordGraphMovementUndos")];
const NODE: [Setting; 9] = [
    Opt("ClassicNodeStyle"),
    Opt("BuildShine"),
    Opt("ShowBuildTime"),
    Opt("PreciseValue"),
    Opt("AcceptOnLostFocus"),
    Opt("SliderSeed"),
    Opt("SnapToPorts"),
    Opt("DoubleClickConnect"),
    Opt("AlwaysShowMaskPort"),
];
const DATA_VIEW: [Setting; 2] = [Opt("DataViewIcons"), Opt("ExpandDataView")];
const BUILD: [Setting; 6] = [
    Pref("Locations", "Builds"),
    Pref("Defaults", "HeightfieldFormat"),
    Pref("Defaults", "ColorFormat"),
    Pref("Defaults", "MaskFormat"),
    Pref("Defaults", "RemovePrimaryPortName"),
    Pref("Cache", "OffloadBuildCache"),
];
const CACHE: [Setting; 7] = [
    Opt("ClearOldFiles"),
    Pref("Cache", "AlwaysSaveCache"),
    Pref("Cache", "SmartCache"),
    Pref("Cache", "NodeIdleThreshold"),
    Pref("Locations", "Cache"),
    Pref("Locations", "CentralizeCacheFreeze"),
    Pref("Locations", "CentralizeCacheBake"),
];
const VIEWPORT: [Setting; 9] = [
    Opt("ViewportQuality"),
    Opt("DontClearViewport"),
    Opt("ShowGrid"),
    Opt("ShowCompass"),
    Opt("ShowPlace"),
    Opt("PreventHiRes"),
    Opt("ViewportBackground"),
    Opt("MaskGradient"),
    Opt("GizmoType"),
];
const NAVIGATION: [Setting; 13] = [
    Opt("RotateButton"),
    Opt("PanButton"),
    Opt("ZoomButton"),
    Opt("AltRotate"),
    Opt("AltPan"),
    Opt("AltZoom"),
    Opt("RotateSensitivity"),
    Opt("PanSensitivity"),
    Opt("ZoomSensitivity"),
    Opt("InvertY"),
    Opt("FlipQE"),
    Opt("InvertZoom"),
    Opt("ShowNavigationHint"),
];
/// `LazyTab`'s rows: the member, its icon and its label.
const LAZY_ROWS: [(&str, &str, &str); 9] = [
    ("LazyViewport", "viewport2D", "2D 视口"),
    ("LazyLighting", "sun", "Lighting Options"),
    ("LazyGraph", "graph", "图表"),
    ("LazyProperties", "properties", "Properties"),
    ("LazyModifiers", "modifiers", "Modifiers"),
    ("LazyTree", "dataview-tree", "Node Tree"),
    ("LazyVariables", "variable", "Variables View"),
    ("LazyBuild", "build-settings", "Build View"),
    ("LazySettings", "settings", "Build Settings"),
];
const LAZY: [Setting; 9] = [
    Opt("LazyViewport"),
    Opt("LazyLighting"),
    Opt("LazyGraph"),
    Opt("LazyProperties"),
    Opt("LazyModifiers"),
    Opt("LazyTree"),
    Opt("LazyVariables"),
    Opt("LazyBuild"),
    Opt("LazySettings"),
];
const EXPERIMENTAL: [Setting; 7] = [
    Opt("CompactUI"),
    Opt("DisableAnimations"),
    Opt("NewAutolayout"),
    Opt("AdaptiveDebounce"),
    Opt("PopulateMRUOnStart"),
    Pref("Locations", "Custom"),
    Pref("Locations", "ShowCustomOnly"),
];

/// The settings each page changes.
fn page_settings(tab: OptionsTab) -> &'static [Setting] {
    match tab {
        OptionsTab::General => &GENERAL,
        OptionsTab::Paths => &PATHS,
        OptionsTab::Toolbox => &TOOLBOX,
        OptionsTab::Graph => &GRAPH,
        OptionsTab::Node => &NODE,
        OptionsTab::DataView => &DATA_VIEW,
        OptionsTab::Build => &BUILD,
        OptionsTab::Cache => &CACHE,
        OptionsTab::Viewport => &VIEWPORT,
        OptionsTab::Navigation => &NAVIGATION,
        OptionsTab::LazyMenu => &LAZY,
        OptionsTab::Experimental => &EXPERIMENTAL,
        OptionsTab::Compute => &[],
    }
}

const ALL_PAGES: [OptionsTab; 12] = [
    OptionsTab::General,
    OptionsTab::Paths,
    OptionsTab::Toolbox,
    OptionsTab::Graph,
    OptionsTab::Node,
    OptionsTab::DataView,
    OptionsTab::Build,
    OptionsTab::Cache,
    OptionsTab::Viewport,
    OptionsTab::Navigation,
    OptionsTab::LazyMenu,
    OptionsTab::Experimental,
];

/// The pages' copies of the settings (`LoadSettings`).
pub struct OptionsCopy {
    options: UserOptions,
    preferences: Preferences,
    verbose_at_start: bool,
    /// The live values last compared with the draft, in page order.
    baseline: Vec<(Setting, Value)>,
    /// The monitors there are, the primary's index (`Screen.AllScreens`).
    monitors: (usize, Option<usize>),
}

impl OptionsCopy {
    pub fn load(options: &UserOptions, preferences: &Preferences) -> OptionsCopy {
        let mut copy = OptionsCopy {
            options: options.clone(),
            preferences: preferences.clone(),
            verbose_at_start: crate::logging::verbose_at_start(),
            baseline: Vec::new(),
            monitors: monitor_count(),
        };
        for tab in ALL_PAGES {
            for setting in page_settings(tab) {
                let value = copy.get(*setting);
                copy.baseline.push((*setting, value));
            }
        }
        copy
    }

    fn get(&self, setting: Setting) -> Value {
        match setting {
            Setting::Option(name) => self.options.value(name),
            Setting::Preference(section, name) => self.preferences.member(section, name),
            Setting::VerboseFile => Value::Bool(self.verbose_at_start),
        }
    }

    fn set(&mut self, setting: Setting, value: Value) {
        match setting {
            Setting::Option(name) => self.options.set_value(name, value),
            Setting::Preference(section, name) => self.preferences.set_member(section, name, value),
            Setting::VerboseFile => self.verbose_at_start = value.as_bool().unwrap_or(false),
        }
    }

    fn flag(&self, setting: Setting) -> bool {
        self.get(setting).as_bool().unwrap_or(false)
    }

    fn number(&self, setting: Setting) -> f64 {
        self.get(setting).as_f64().unwrap_or(0.0)
    }

    fn text(&self, setting: Setting) -> String {
        self.get(setting).as_str().unwrap_or_default().to_string()
    }

    /// Follow live changes to settings that have not been edited here.
    /// Local edits remain pending until Accept Changes or Cancel.
    pub fn refresh(&mut self, options: &UserOptions, preferences: &Preferences) {
        let verbose_at_start = crate::logging::verbose_at_start();
        for index in 0..self.baseline.len() {
            let setting = self.baseline[index].0;
            let draft = self.get(setting);
            let untouched = draft == self.baseline[index].1;
            let live = match setting {
                Setting::Option(name) => options.value(name),
                Setting::Preference(section, name) => preferences.member(section, name),
                Setting::VerboseFile => Value::Bool(verbose_at_start),
            };
            if untouched {
                self.set(setting, live.clone());
            }
            self.baseline[index].1 = live;
        }
        self.monitors = monitor_count();
    }

    /// `ResetDefaults`: the page's settings back to a fresh `Options` and
    /// `Preferences`.
    pub fn reset(&mut self, tab: OptionsTab) {
        let fresh_options = UserOptions::new();
        let fresh_preferences = Preferences::new();
        for setting in page_settings(tab) {
            let value = match *setting {
                Setting::Option(name) => fresh_options.value(name),
                Setting::Preference(section, name) => fresh_preferences.member(section, name),
                Setting::VerboseFile => Value::Bool(false),
            };
            self.set(*setting, value);
        }
    }

    /// `SaveSettings` for every page, applying only the draft's edits so
    /// other windows' live settings survive accepting this one.
    pub fn save(&self, options: &mut UserOptions, preferences: &mut Preferences) {
        for (setting, baseline) in &self.baseline {
            let value = self.get(*setting);
            if value == *baseline {
                continue;
            }
            match *setting {
                Setting::Option(name) => options.set_value(name, value),
                Setting::Preference(section, name) => preferences.set_member(section, name, value),
                Setting::VerboseFile => {
                    if let Err(error) = crate::logging::set_verbose_at_start(self.verbose_at_start) {
                        log::error!("Cannot set Verbose Logging for the next start: {error}");
                    }
                }
            }
        }
    }
}

/// The monitors Bevy found, kept as they change.
static MONITORS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static PRIMARY_MONITOR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);

fn monitor_count() -> (usize, Option<usize>) {
    let count = MONITORS.load(std::sync::atomic::Ordering::Relaxed);
    let primary = PRIMARY_MONITOR.load(std::sync::atomic::Ordering::Relaxed);
    (count, (primary != usize::MAX).then_some(primary))
}

/// Counts the monitors for General's "启动 Nerthus 时显示在", numbered in the
/// order the system lists them (the window opens on one by that number).
pub fn count_monitors(
    monitors: bevy::prelude::Query<(bevy::prelude::Entity, Option<&bevy::window::PrimaryMonitor>), bevy::prelude::With<bevy::window::Monitor>>,
    listed: Option<bevy::prelude::Res<bevy::winit::WinitMonitors>>,
) {
    let count = monitors.iter().count();
    let mut primary = usize::MAX;
    let primary_entity = monitors.iter().find(|(_, is_primary)| is_primary.is_some()).map(|(entity, _)| entity);
    if let (Some(listed), Some(entity)) = (listed, primary_entity) {
        let handle = listed.find_entity(entity);
        let position = (0..count).position(|index| listed.nth(index) == handle);
        primary = position.unwrap_or(usize::MAX);
    }
    MONITORS.store(count, std::sync::atomic::Ordering::Relaxed);
    PRIMARY_MONITOR.store(primary, std::sync::atomic::Ordering::Relaxed);
}

/// What a page asks of the window around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageRequest {
    /// General's Run Diagnostics and Factory Reset.
    RunDiagnostics,
}

/// Draws the page.
pub fn page(ui: &mut Ui, tab: OptionsTab, copy: &mut OptionsCopy, dialogs: &mut FileDialogs) -> Option<PageRequest> {
    take_folder_answers(copy, dialogs);
    let mut request = None;
    let mut scroll = egui::ScrollArea::vertical();
    scroll = scroll.id_salt(("options-page", tab_key(tab)));
    scroll = scroll.auto_shrink([false, false]);
    scroll.show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        // A horizontal row otherwise tells its check boxes to extend their
        // text beyond the page. That also widens the scroll content and
        // leaves subsequent rows laid out beyond the visible right edge.
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        match tab {
            OptionsTab::General => request = general(ui, copy),
            OptionsTab::Paths => paths(ui, copy, dialogs),
            OptionsTab::Toolbox => toolbox(ui, copy),
            OptionsTab::Graph => graph(ui, copy),
            OptionsTab::Node => node(ui, copy),
            OptionsTab::DataView => data_view(ui, copy),
            OptionsTab::Build => build(ui, copy, dialogs),
            OptionsTab::Cache => cache(ui, copy, dialogs),
            OptionsTab::Viewport => viewport(ui, copy),
            OptionsTab::Navigation => navigation(ui, copy),
            OptionsTab::LazyMenu => lazy(ui, copy),
            OptionsTab::Experimental => experimental(ui, copy),
            OptionsTab::Compute => {}
        }
    });
    request
}

fn tab_key(tab: OptionsTab) -> u8 {
    ALL_PAGES.iter().position(|candidate| *candidate == tab).unwrap_or(99) as u8
}

/// A section's title bar (`TextBlock` on `Panel-Border`, semibold).
fn section(ui: &mut Ui, title: &str, gap_after: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, theme::PANEL_BORDER);
    let galley = ui.painter().layout_no_wrap(title.to_string(), theme::semibold(12.0), theme::LABEL_EMPHASIS);
    let position = egui::Pos2::new(rect.left() + 12.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(position, galley, theme::LABEL_EMPHASIS);
    ui.add_space(gap_after);
}

/// A right-aligned label in a column of `width` (the pages' 96-wide
/// labels).
fn row_label(ui: &mut Ui, text: &str, width: f32) {
    ui.allocate_ui_with_layout(Vec2::new(width, 24.0), Layout::right_to_left(Align::Center), |ui| {
        let text = RichText::new(text).font(theme::interface(12.0)).color(theme::LABEL_DEFAULT);
        ui.add(egui::Label::new(text).wrap_mode(egui::TextWrapMode::Extend));
    });
}

/// `ListBox-OptionsX`: one segment per choice (`OptionsX.Item.Padding`
/// round its text, `OptionsX.Item.Margin` apart); the one clicked.
fn options_x(ui: &mut Ui, choices: &[&str], current: Option<usize>, width: Option<f32>) -> Option<usize> {
    let mut chosen = None;
    let sizes = theme::sizes(ui.ctx());
    let gap = sizes.option_margin;
    let height = 16.0 + 2.0 * sizes.option_padding[1];
    let width = width.map(|width| width.min(ui.available_width()));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
        ui.spacing_mut().button_padding.x = sizes.option_padding[0];
        let segment_width = width.map(|width| ((width - gap * (choices.len() as f32 - 1.0)) / choices.len() as f32).max(0.0));
        for (index, name) in choices.iter().enumerate() {
            let selected = current == Some(index);
            let text_color = if selected { theme::LABEL_EMPHASIS } else { theme::LABEL_DEFAULT };
            let text = RichText::new(*name).font(theme::interface(11.0)).color(text_color);
            let mut button = egui::Button::new(text);
            button = button.fill(if selected { theme::OPTIONS_SELECTION } else { theme::BUTTON_BACKGROUND });
            button = button.stroke(Stroke::new(1.0, theme::BUTTON_BORDER));
            button = button.min_size(Vec2::new(segment_width.unwrap_or(0.0), height));
            if ui.add(button).clicked() && !selected {
                chosen = Some(index);
            }
        }
    });
    chosen
}

/// A labelled choice (`TextBlock` + `ListBox-OptionsX`).
fn choice(ui: &mut Ui, label: &str, label_width: f32, choices: &[&str], current: Option<usize>, width: Option<f32>) -> Option<usize> {
    if ui.available_width() < label_width + 228.0 {
        let label = RichText::new(label).font(theme::interface(12.0)).color(theme::LABEL_DEFAULT);
        ui.label(label);
        return options_x(ui, choices, current, width);
    }
    let mut chosen = None;
    ui.horizontal(|ui| {
        row_label(ui, label, label_width);
        ui.add_space(8.0);
        chosen = options_x(ui, choices, current, width);
    });
    chosen
}

/// A check box `indent` from the left, bound to a flag.
fn check(ui: &mut Ui, copy: &mut OptionsCopy, setting: Setting, indent: f32, text: &str) {
    let indent = indent.min((ui.available_width() - 160.0).max(0.0));
    ui.horizontal(|ui| {
        ui.add_space(indent);
        check_box(ui, copy, setting, text);
    });
}

/// The check box of `check`.
fn check_box(ui: &mut Ui, copy: &mut OptionsCopy, setting: Setting, text: &str) {
    let mut checked = copy.flag(setting);
    if ui.checkbox(&mut checked, RichText::new(text).font(theme::interface(12.0))).changed() {
        copy.set(setting, Value::Bool(checked));
    }
}

/// A check box that shows but cannot change.
fn fixed_check(ui: &mut Ui, indent: f32, text: &str, checked: bool, why: &str) {
    let mut shown = checked;
    let indent = indent.min((ui.available_width() - 160.0).max(0.0));
    ui.horizontal(|ui| {
        ui.add_space(indent);
        ui.add_enabled(false, egui::Checkbox::new(&mut shown, RichText::new(text).font(theme::interface(12.0)))).disabled_tooltip(why);
    });
}

/// A dimmed note under a setting.
fn note(ui: &mut Ui, indent: f32, text: &str, color: Color32) {
    let indent = indent.min((ui.available_width() - 160.0).max(0.0));
    ui.horizontal(|ui| {
        ui.add_space(indent);
        let label = RichText::new(text).font(theme::interface(11.0)).color(color.gamma_multiply(0.75));
        ui.add(egui::Label::new(label).wrap());
    });
}

/// `FileBrowserControl`: a header, the folder's path and a button that
/// picks another. Until it is clicked into, a path too long for its box
/// shows its root, "..." and its end (`TruncatePath`), the whole path as
/// its tooltip.
fn folder_box(ui: &mut Ui, copy: &mut OptionsCopy, dialogs: &mut FileDialogs, setting: Setting, header: &str) {
    let key = folder_key(setting);
    let path = copy.text(setting);
    ui.horizontal(|ui| {
        row_label(ui, header, 92.0);
        ui.add_space(8.0);
        let id = ui.make_persistent_id(&key);
        let font = theme::semibold(12.0);
        let width = ui.available_width() - 40.0;
        let margin = egui::Margin::symmetric(4, 2);
        let typing = ui.memory(|memory| memory.has_focus(id));
        // The text has the box less its margin.
        let mut text = if typing { path.clone() } else { editors::truncate_path(ui, &path, &font, width - margin.sum().x) };
        let shortened = text != path;
        let mut field = egui::TextEdit::singleline(&mut text);
        field = field.id(id);
        field = field.font(font);
        field = field.text_color(theme::TEXTBOX_FILE_FOREGROUND);
        field = field.margin(margin);
        field = field.desired_width(width);
        let response = ui.add(field);
        if shortened {
            // Clicked into: the whole path from the next frame, the caret
            // where it was put in the shortened one.
            if response.has_focus()
                && let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id)
                && let Some(range) = state.cursor.char_range()
            {
                let caret = |cursor: CCursor| CCursor::new(caret_in_path(&text, &path, cursor.index.0));
                state.cursor.set_char_range(Some(CCursorRange::two(caret(range.secondary), caret(range.primary))));
                state.store(ui.ctx(), id);
            }
        } else if response.changed() {
            copy.set(setting, Value::String(text.clone()));
        }
        if !typing && !path.is_empty() {
            response.tooltip(&path);
        }
        if ui.add_enabled(!dialogs.pending(&key), egui::Button::new("…")).clicked() {
            let current = std::path::PathBuf::from(copy.text(setting));
            let request = DialogRequest { key, title: header.to_string(), kind: DialogKind::PickFolder, directory: Some(current) };
            dialogs.ask(request);
        }
    });
}

/// Where a caret put at `caret` in `shown` (`path` as `truncate_path`
/// shortened it) is in `path`: the same place in the root, as far from
/// the end in the end, and where the end starts if it was on the "...".
fn caret_in_path(shown: &str, path: &str, caret: usize) -> usize {
    let shown_length = shown.chars().count();
    let path_length = path.chars().count();
    let root = shown.find("...").map_or(0, |start| shown[..start].chars().count());
    let end = shown_length.saturating_sub(root + 3);
    if caret <= root {
        caret
    } else if caret + end >= shown_length {
        path_length.saturating_sub(shown_length - caret)
    } else {
        path_length.saturating_sub(end)
    }
}

/// The dialog key a folder box asks under.
fn folder_key(setting: Setting) -> String {
    match setting {
        Setting::Preference(section, name) => format!("options-folder-{section}-{name}"),
        Setting::Option(name) => format!("options-folder-{name}"),
        Setting::VerboseFile => "options-folder-verbose".to_string(),
    }
}

/// Folders picked since the last frame.
fn take_folder_answers(copy: &mut OptionsCopy, dialogs: &mut FileDialogs) {
    let folders = [
        Pref("Locations", "Documents"),
        Pref("Locations", "Projects"),
        Pref("Locations", "Builds"),
        Pref("Locations", "Cache"),
    ];
    for setting in folders {
        if let Some(Some(folder)) = dialogs.take(&folder_key(setting)) {
            copy.set(setting, Value::String(folder.to_string_lossy().into_owned()));
        }
    }
}

/// An enum member stored by name: each choice shown, and the name it
/// stores.
fn named_choice(ui: &mut Ui, copy: &mut OptionsCopy, setting: Setting, label: &str, choices: &[(&str, &str)], width: Option<f32>) {
    let current = copy.text(setting);
    let index = choices.iter().position(|(_, name)| *name == current);
    let shown: Vec<&str> = choices.iter().map(|(shown, _)| *shown).collect();
    if let Some(chosen) = choice(ui, label, 96.0, &shown, index, width) {
        copy.set(setting, Value::String(choices[chosen].1.to_string()));
    }
}

/// An integer member stored as the choice's index.
fn indexed_choice(ui: &mut Ui, copy: &mut OptionsCopy, setting: Setting, label: &str, choices: &[&str], width: Option<f32>) {
    let current = copy.number(setting);
    let index = (current >= 0.0 && (current as usize) < choices.len()).then_some(current as usize);
    if let Some(chosen) = choice(ui, label, 96.0, choices, index, width) {
        copy.set(setting, json!(chosen));
    }
}

/// An integer member stored as one of `values`.
fn valued_choice(ui: &mut Ui, copy: &mut OptionsCopy, setting: Setting, label: &str, values: &[i64], width: Option<f32>) {
    let current = copy.number(setting) as i64;
    let names: Vec<String> = values.iter().map(i64::to_string).collect();
    let choices: Vec<&str> = names.iter().map(String::as_str).collect();
    let index = values.iter().position(|value| *value == current);
    if let Some(chosen) = choice(ui, label, 96.0, &choices, index, width) {
        copy.set(setting, json!(values[chosen]));
    }
}

/// `GeneralTab`.
fn general(ui: &mut Ui, copy: &mut OptionsCopy) -> Option<PageRequest> {
    let mut request = None;
    ui.add_space(8.0);
    section(ui, "常规", 16.0);
    let (count, primary) = copy.monitors;
    let names: Vec<String> = (0..count.max(1)).map(|index| if Some(index) == primary { format!("显示器 {index}（主显示器）") } else { format!("显示器 {index}") }).collect();
    let choices: Vec<&str> = names.iter().map(String::as_str).collect();
    let current = copy.number(Opt("Monitor"));
    let index = (current >= 0.0).then_some(current as usize);
    if let Some(chosen) = choice(ui, "启动 Nerthus 时显示在", 96.0, &choices, index, None) {
        copy.set(Opt("Monitor"), json!(chosen));
    }
    ui.add_space(12.0);
    check(ui, copy, Opt("MoveLazyCursor"), 108.0, "使用快捷菜单时将光标移到目标位置");
    ui.add_space(12.0);
    check(ui, copy, Opt("ShowAdvancedTools"), 108.0, "显示专家工具");
    ui.add_space(12.0);
    check(ui, copy, Pref("", "ShowOrphanVariableWarning"), 108.0, "显示孤立变量警告");
    ui.separator();
    ui.add_space(8.0);
    fixed_check(ui, 108.0, "启动时检查更新", true, "Nerthus 始终会检查（帮助 › 检查更新）。");
    ui.add_space(8.0);
    check(ui, copy, Setting::VerboseFile, 108.0, "启用详细日志（重启 Nerthus 后生效）");
    note(ui, 144.0, "请谨慎使用，这会生成更大的日志文件。", theme::LABEL_DEFAULT);
    ui.add_space(8.0);
    fixed_check(ui, 108.0, "匿名发送崩溃报告", false, "Nerthus 不会发送任何报告。");
    ui.add_space(8.0);
    fixed_check(ui, 108.0, "匿名发送使用统计", false, "Nerthus 不会发送任何统计数据。");
    ui.separator();
    ui.add_space(8.0);
    let mut proxy = copy.text(Pref("Locations", "Proxy"));
    let mut use_proxy = copy.flag(Pref("Locations", "UseProxy"));
    ui.horizontal(|ui| {
        ui.add_space(20.0);
        if ui.checkbox(&mut use_proxy, RichText::new("使用网络代理").font(theme::interface(12.0))).changed() {
            copy.set(Pref("Locations", "UseProxy"), Value::Bool(use_proxy));
        }
        ui.add_space(8.0);
        let mut field = egui::TextEdit::singleline(&mut proxy);
        field = field.desired_width(ui.available_width() - 8.0);
        if ui.add_enabled(use_proxy, field).changed() {
            copy.set(Pref("Locations", "Proxy"), Value::String(proxy.clone()));
        }
    });
    ui.separator();
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button("打开数据文件夹").clicked()
            && let Some(folder) = crate::user::data_folder()
        {
            let _ = std::fs::create_dir_all(&folder);
            crate::export_build::open_folder(&folder);
        }
        ui.add_space(18.0);
        ui.separator();
        ui.add_space(18.0);
        if ui.button("运行诊断").clicked() {
            request = Some(PageRequest::RunDiagnostics);
        }
        if ui.button("恢复出厂设置").clicked() {
            request = Some(PageRequest::RunDiagnostics);
        }
    });
    request
}

/// `PathsTab`.
fn paths(ui: &mut Ui, copy: &mut OptionsCopy, dialogs: &mut FileDialogs) {
    ui.add_space(8.0);
    section(ui, "路径", 16.0);
    let storage = [("不保存", "None"), ("中央数据文件夹", "Central"), ("文件旁", "Local")];
    named_choice(ui, copy, Opt("ThumbnailStorage"), "文件缩略图", &storage, None);
    ui.add_space(12.0);
    folder_box(ui, copy, dialogs, Pref("Locations", "Documents"), "用户文件");
    note(ui, 100.0, "这里存放所有预设、截图及其他 Nerthus 文档。", theme::LABEL_DEFAULT);
    ui.add_space(16.0);
    folder_box(ui, copy, dialogs, Pref("Locations", "Projects"), "项目文件");
    note(ui, 100.0, "这里默认存放所有 Nerthus 项目文件。", theme::LABEL_DEFAULT);
    ui.separator();
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(24.0);
        ui.label(RichText::new("提示").font(theme::semibold(12.0)).color(theme::LABEL_EMPHASIS));
    });
    note(ui, 24.0, "切勿将这些文件夹放在 Nerthus 安装目录的子文件夹中。", theme::LABEL_EMPHASIS);
    note(ui, 24.0, "项目文件通常很小、很轻量，但构建输出非常大且占用较高。如果你经常备份其中任一文件夹，建议将它们分开存放。", theme::LABEL_EMPHASIS);
}

/// `ToolboxTab`: Menus show their layout and organization, the Toolbox
/// its layout and labels.
fn toolbox(ui: &mut Ui, copy: &mut OptionsCopy) {
    ui.add_space(8.0);
    section(ui, "工具箱", 16.0);
    named_choice(ui, copy, Opt("ToolboxStyle"), "配置", &[("菜单", "Menus"), ("面板", "Panel")], Some(220.0));
    ui.add_space(12.0);
    if copy.text(Opt("ToolboxStyle")) == "Panel" {
        let compact = copy.flag(Opt("ToolboxCompact"));
        if let Some(chosen) = choice(ui, "布局", 96.0, &["紧凑", "展开"], Some(usize::from(!compact)), Some(220.0)) {
            copy.set(Opt("ToolboxCompact"), Value::Bool(chosen == 0));
        }
        ui.add_space(8.0);
        check(ui, copy, Opt("ToolboxLeftAlignLabels"), 112.0, "标签左对齐");
    } else {
        let modes = [("紧凑", "Single"), ("按钮", "Double"), ("大", "Expanded")];
        named_choice(ui, copy, Opt("ToolboxMode"), "布局", &modes, Some(220.0));
        ui.add_space(8.0);
        let menus = [("按族嵌套", "嵌套"), ("显示全部", "平铺")];
        named_choice(ui, copy, Opt("ToolboxMenus"), "组织", &menus, Some(220.0));
        ui.add_space(8.0);
        check(ui, copy, Opt("ShowIconsInToolbox"), 112.0, "在工具箱中显示图标");
    }
    ui.add_space(8.0);
    check(ui, copy, Opt("ToolboxHighlightHighUse"), 112.0, "高亮最常用的节点");
    ui.add_space(4.0);
    check(ui, copy, Opt("ToolboxPinHighUse"), 112.0, "置顶最常用的节点");
    ui.add_space(8.0);
    section(ui, "搜索", 8.0);
    // "搜索结果" (margin 26, 6, 0, -25) shares the first check's row.
    let row_top = ui.cursor().top();
    let label_position = egui::pos2(ui.min_rect().left() + 26.0, row_top + 3.0);
    let label_galley = ui.painter().layout_no_wrap("搜索结果".to_string(), theme::interface(12.0), theme::LABEL_DEFAULT);
    ui.painter().galley(label_position, label_galley, theme::LABEL_DEFAULT);
    check(ui, copy, Opt("ShowFamilyName"), 112.0, "显示族名称");
    check(ui, copy, Opt("ShowIconsInSearchResults"), 112.0, "显示图标");
    ui.add_space(8.0);
    valued_choice(ui, copy, Opt("MaximumSearchResults"), "最大结果数", &[5, 10, 15], Some(220.0));
    ui.separator();
    check(ui, copy, Opt("StackedSatelliteMaps"), 112.0, "将卫星图列表显示为单一堆栈");
}

/// `GraphTab`.
fn graph(ui: &mut Ui, copy: &mut OptionsCopy) {
    ui.add_space(8.0);
    section(ui, "图表", 16.0);
    valued_choice(ui, copy, Opt("GridSize"), "网格吸附尺寸", &[10, 20, 25, 50, 100], Some(220.0));
    ui.separator();
    ui.add_space(8.0);
    check(ui, copy, Opt("ConfineShortcuts"), 108.0, "仅当光标位于图表内时才启用节点快捷键");
    ui.add_space(12.0);
    check(ui, copy, Opt("HideTabs"), 108.0, "隐藏图表标签页");
    ui.add_space(12.0);
    check(ui, copy, Opt("HideBookmarkShortcuts"), 108.0, "隐藏书签快捷键");
    ui.add_space(12.0);
    check(ui, copy, Opt("RecordGraphMovementUndos"), 108.0, "在撤销记录中包含图表移动与缩放");
}

/// `NodeTab`.
fn node(ui: &mut Ui, copy: &mut OptionsCopy) {
    ui.add_space(8.0);
    section(ui, "节点属性", 16.0);
    let classic = copy.flag(Opt("ClassicNodeStyle"));
    if let Some(chosen) = choice(ui, "节点样式", 96.0, &["Muted", "鲜艳"], Some(usize::from(classic)), None) {
        copy.set(Opt("ClassicNodeStyle"), Value::Bool(chosen == 1));
    }
    ui.separator();
    ui.add_space(8.0);
    let flags = [
        ("BuildShine", "构建完成时在节点上显示闪光效果"),
        ("ShowBuildTime", "在节点上显示构建时间"),
        ("PreciseValue", "以高精度显示数值"),
        ("AcceptOnLostFocus", "点击可编辑字段外部时接受数值"),
        ("SliderSeed", "种子使用滑块而非新的种子控件"),
    ];
    for (member, text) in flags {
        check(ui, copy, Opt(member), 100.0, text);
        ui.add_space(8.0);
    }
    ui.separator();
    ui.add_space(8.0);
    check(ui, copy, Opt("SnapToPorts"), 100.0, "将连接吸附到可用端口");
    ui.add_space(8.0);
    check(ui, copy, Opt("DoubleClickConnect"), 100.0, "双击端口以连接");
    ui.add_space(8.0);
    check(ui, copy, Opt("AlwaysShowMaskPort"), 100.0, "始终显示遮罩端口");
    note(ui, 128.0, "你可以将连接拖到节点中部并选择“添加为遮罩”来添加遮罩端口，而不必启用这个旧选项。\n\n这是新的推荐工作方式。（现有节点和文件不会受到影响）", theme::LABEL_DEFAULT);
}

/// `DataViewTab`.
fn data_view(ui: &mut Ui, copy: &mut OptionsCopy) {
    ui.add_space(8.0);
    section(ui, "数据视图", 16.0);
    named_choice(ui, copy, Opt("DataViewIcons"), "图标", &[("彩色", "Color"), ("Muted", "Muted"), ("Hide", "Hide")], None);
    ui.add_space(12.0);
    check(ui, copy, Opt("ExpandDataView"), 112.0, "始终展开");
}

/// `BuildTab`'s format boxes (`LoadFileFormats`: every `FileFormats`
/// member).
fn format_choice(ui: &mut Ui, copy: &mut OptionsCopy, member: &'static str, header: &str) {
    let setting = Pref("Defaults", member);
    let current = copy.text(setting);
    ui.horizontal(|ui| {
        row_label(ui, header, 96.0);
        ui.add_space(8.0);
        let mut combo = egui::ComboBox::from_id_salt(("default-format", member));
        combo = combo.selected_text(current.as_str());
        combo = combo.width(ui.available_width().min(220.0));
        combo.show_ui(ui, |ui| {
            for format in nerthus_export::FileFormat::ALL {
                let name = format.name();
                if selectable_label(ui, name == current, name).clicked() {
                    copy.set(setting, Value::String(name.to_string()));
                }
            }
        });
    });
}

/// `BuildTab`.
fn build(ui: &mut Ui, copy: &mut OptionsCopy, dialogs: &mut FileDialogs) {
    ui.add_space(8.0);
    section(ui, "默认文件格式", 16.0);
    folder_box(ui, copy, dialogs, Pref("Locations", "Builds"), "构建输出");
    note(ui, 100.0, "这里存放构建生成的输出文件。构建设置的“目标”中以 <Builds> 标记表示。", theme::LABEL_DEFAULT);
    ui.separator();
    ui.add_space(8.0);
    format_choice(ui, copy, "HeightfieldFormat", "高度图");
    ui.add_space(8.0);
    format_choice(ui, copy, "ColorFormat", "颜色图");
    ui.add_space(8.0);
    format_choice(ui, copy, "MaskFormat", "遮罩");
    ui.add_space(12.0);
    check(ui, copy, Pref("Defaults", "RemovePrimaryPortName"), 36.0, "在构建输出中移除主端口名称");
    ui.add_space(8.0);
    check(ui, copy, Pref("Cache", "OffloadBuildCache"), 36.0, "构建期间清除不必要的缓存以节省内存。");
}

/// `CacheTab`.
fn cache(ui: &mut Ui, copy: &mut OptionsCopy, dialogs: &mut FileDialogs) {
    ui.add_space(8.0);
    section(ui, "日志与自动保存", 16.0);
    check(ui, copy, Opt("ClearOldFiles"), 108.0, "45 天后删除");
    ui.add_space(8.0);
    section(ui, "智能缓存", 16.0);
    check(ui, copy, Pref("Cache", "AlwaysSaveCache"), 108.0, "关闭时始终缓存到磁盘");
    ui.add_space(8.0);
    check(ui, copy, Pref("Cache", "SmartCache"), 108.0, "使用智能缓存");
    note(ui, 144.0, "超过空闲阈值未访问的 2K 或 4K 缓存会从内存转存到磁盘，需要时会立即重新载入内存。", theme::LABEL_DEFAULT);
    note(ui, 144.0, "使用 SSD 存储时推荐启用。", theme::ACCENT_STRONG_ORANGE);
    ui.add_space(8.0);
    let setting = Pref("Cache", "NodeIdleThreshold");
    let mut seconds = copy.number(setting) as i64;
    ui.horizontal(|ui| {
        row_label(ui, "空闲阈值", 96.0);
        ui.add_space(8.0);
        let drag = egui::DragValue::new(&mut seconds).range(100..=60000).suffix(" 秒");
        if ui.add(drag).changed() {
            copy.set(setting, json!(seconds));
        }
    });
    ui.add_space(8.0);
    section(ui, "缓存位置", 16.0);
    folder_box(ui, copy, dialogs, Pref("Locations", "Cache"), "缓存输出");
    note(ui, 108.0, "建议将缓存位置设在 SSD 上。", theme::LABEL_DEFAULT);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(108.0);
        ui.label(RichText::new("保存到中央缓存文件夹").font(theme::interface(12.0)).color(theme::LABEL_DEFAULT));
    });
    note(ui, 108.0, "禁用时会保存到文件旁的 \\Cache 子文件夹中。", theme::LABEL_DEFAULT);
    check(ui, copy, Pref("Locations", "CentralizeCacheFreeze"), 108.0, "智能缓存与磁盘缓存");
    check(ui, copy, Pref("Locations", "CentralizeCacheBake"), 108.0, "烘焙缓存");
}

/// `ViewportTab`.
fn viewport(ui: &mut Ui, copy: &mut OptionsCopy) {
    ui.add_space(8.0);
    section(ui, "视口", 16.0);
    indexed_choice(ui, copy, Opt("ViewportQuality"), "抗锯齿", &["None", "2x", "4x", "8x"], None);
    ui.add_space(12.0);
    let flags = [
        ("DontClearViewport", "取消选择节点时不清空视口"),
        ("ShowGrid", "显示网格"),
        ("ShowCompass", "显示指南针"),
        ("ShowPlace", "显示基准标记"),
        ("PreventHiRes", "显示 4K 地形时节省内存"),
    ];
    for (member, text) in flags {
        check(ui, copy, Opt(member), 108.0, text);
        ui.add_space(8.0);
    }
    let background = copy.get(Opt("ViewportBackground"));
    let component = |name: &str| background.get(name).and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 1.0);
    let colour = [(component("R") * 255.0).round() as u8, (component("G") * 255.0).round() as u8, (component("B") * 255.0).round() as u8];
    ui.horizontal(|ui| {
        row_label(ui, "背景", 96.0);
        ui.add_space(8.0);
        // `viewportBG`: a `ColorPicker` with nothing in it (margin 0, 4,
        // 4, 4).
        let (row, _) = ui.allocate_exact_size(colour_button::empty_button_size() + Vec2::new(4.0, 8.0), Sense::hover());
        let button = Rect::from_min_max(row.min + Vec2::new(0.0, 4.0), row.max - Vec2::splat(4.0));
        if let Some(colour) = colour_button(ui, ui.id().with("viewport-background"), button, colour, "", None) {
            let value = json!({"R": colour[0] as f64 / 255.0, "G": colour[1] as f64 / 255.0, "B": colour[2] as f64 / 255.0});
            copy.set(Opt("ViewportBackground"), value);
        }
        // `btnResetViewportColor`: back to #050505.
        if ui.button("x").tooltip("重置").clicked() {
            let value = UserOptions::new().value("ViewportBackground");
            copy.set(Opt("ViewportBackground"), value);
        }
    });
    ui.add_space(8.0);
    indexed_choice(ui, copy, Opt("MaskGradient"), "遮罩渐变", &["灰度", "热色", "红色", "蓝色", "光谱"], None);
    ui.add_space(8.0);
    indexed_choice(ui, copy, Opt("GizmoType"), "小工具", &["2D 视口", "3D + 2D 视口"], None);
}

/// `GetIndexByButton`: the list shows Left, Middle, Right; Unity numbers
/// the buttons Left 0, Right 1, Middle 2.
fn button_index(button: i64) -> usize {
    match button {
        1 => 2,
        2 => 1,
        _ => 0,
    }
}

/// `GetButtonByIndex`.
fn index_button(index: usize) -> i64 {
    match index {
        1 => 2,
        2 => 1,
        _ => 0,
    }
}

/// `NavigationTab`.
fn navigation(ui: &mut Ui, copy: &mut OptionsCopy) {
    ui.add_space(8.0);
    section(ui, "鼠标导航", 16.0);
    // Gaea gives the mouse buttons and sensitivity the remaining space,
    // with the mouse-button column capped at 280. At smaller widths put
    // each action's controls on separate rows so the slider stays usable.
    let available_width = ui.available_width();
    let compact = available_width < 460.0;
    // Gaea's grid columns: `60 / * (MaxWidth 280) / 90 / *`. The two star
    // columns share the room evenly, the mouse-button column capped at 280.
    let controls_width = available_width - 150.0;
    let buttons_width = (controls_width / 2.0).min(280.0);
    let sensitivity_width = controls_width - buttons_width;
    if !compact {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(60.0);
            let headers = [("鼠标按键", buttons_width), ("按住 Alt", 90.0), ("灵敏度", sensitivity_width)];
            for (header, width) in headers {
                ui.allocate_ui_with_layout(Vec2::new(width, 18.0), Layout::top_down(Align::Center), |ui| {
                    ui.label(RichText::new(header).font(theme::interface(12.0)).color(theme::LABEL_DEFAULT));
                });
            }
        });
    }
    let rows = [
        ("旋转", "旋转灵敏度", "RotateButton", "AltRotate", "RotateSensitivity", theme::ACCENT_MUTED_BLUE),
        ("平移", "平移灵敏度", "PanButton", "AltPan", "PanSensitivity", theme::ACCENT_MUTED_GREEN),
        ("缩放", "缩放灵敏度", "ZoomButton", "AltZoom", "ZoomSensitivity", theme::ACCENT_MUTED_MAGENTA),
    ];
    for (label, tooltip, button, alt, sensitivity, colour) in rows {
        ui.push_id(button, |ui| {
            let current = Some(button_index(copy.number(Opt(button)) as i64));
            if compact {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).font(theme::semibold(12.0)).color(colour));
                    ui.add_space(8.0);
                    check_box(ui, copy, Opt(alt), "按住 Alt");
                });
                let width = (ui.available_width() - 120.0).clamp(0.0, 220.0);
                if let Some(chosen) = choice(ui, "鼠标按键", 96.0, &["左", "中", "右"], current, Some(width)) {
                    copy.set(Opt(button), json!(index_button(chosen)));
                }
                ui.horizontal(|ui| {
                    row_label(ui, "灵敏度", 96.0);
                    ui.add_space(8.0);
                    let width = ui.available_width();
                    navigation_slider(ui, copy, sensitivity, tooltip, colour, width);
                });
            } else {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    row_label(ui, label, 52.0);
                    ui.add_space(8.0);
                    ui.allocate_ui_with_layout(Vec2::new(buttons_width, 26.0), Layout::left_to_right(Align::Center), |ui| {
                        if let Some(chosen) = options_x(ui, &["左", "中", "右"], current, Some(buttons_width)) {
                            copy.set(Opt(button), json!(index_button(chosen)));
                        }
                    });
                    ui.allocate_ui_with_layout(Vec2::new(90.0, 26.0), Layout::top_down(Align::Center), |ui| {
                        check_box(ui, copy, Opt(alt), "");
                    });
                    navigation_slider(ui, copy, sensitivity, tooltip, colour, sensitivity_width);
                });
            }
        });
        ui.add_space(4.0);
    }
    ui.add_space(12.0);
    check(ui, copy, Opt("InvertY"), 60.0, "反转 Y 轴");
    ui.add_space(8.0);
    check(ui, copy, Opt("FlipQE"), 60.0, "反转 QE 键的 Y 轴平移方向");
    note(ui, 96.0, "禁用时，Q 向上平移，E 向下平移；启用时方向相反。", theme::LABEL_DEFAULT);
    ui.add_space(8.0);
    check(ui, copy, Opt("InvertZoom"), 60.0, "反转缩放方向");
    ui.add_space(8.0);
    check(ui, copy, Opt("ShowNavigationHint"), 60.0, "Nerthus 启动时显示 10 秒视口导航提示");
}

fn navigation_slider(ui: &mut Ui, copy: &mut OptionsCopy, sensitivity: &'static str, tooltip: &str, colour: Color32, width: f32) {
    let mut value = copy.number(Opt(sensitivity)) as f32;
    let mut slider = egui::Slider::new(&mut value, 0.0..=2.0);
    slider = slider.show_value(false);
    slider = slider.trailing_fill(true);
    let response = ui.scope(|ui| {
        ui.visuals_mut().selection.bg_fill = colour;
        // Slider uses this spacing value for its interactive track; a
        // larger add_sized allocation only enlarges the surrounding UI.
        ui.spacing_mut().slider_width = width;
        ui.add(slider)
    });
    let response = response.inner.tooltip(tooltip);
    if response.changed() {
        copy.set(Opt(sensitivity), json!(value as f64));
    }
}

/// `LazyTab`: each part of the Lazy Menu hidden, muted or bright.
fn lazy(ui: &mut Ui, copy: &mut OptionsCopy) {
    ui.add_space(8.0);
    section(ui, "快捷菜单", 8.0);
    // The grid's columns: 32 for the icon, the rest shared by the name and
    // the choice.
    let column = ((ui.available_width() - 32.0) / 2.0).max(120.0);
    for (member, icon, label) in LAZY_ROWS {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(32.0, 26.0), egui::Sense::hover());
            let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(16.0));
            crate::icons::paint(ui, icon_rect, icon, theme::LABEL_DEFAULT);
            ui.allocate_ui_with_layout(Vec2::new(column, 26.0), Layout::left_to_right(Align::Center), |ui| {
                ui.set_min_size(Vec2::new(column, 26.0));
                ui.label(RichText::new(label).font(theme::interface(12.0)).color(theme::LABEL_DEFAULT));
            });
            let current = copy.number(Opt(member));
            let index = (0.0..3.0).contains(&current).then_some(current as usize);
            if let Some(chosen) = options_x(ui, &["Hide", "Muted", "明亮"], index, Some(column - 8.0)) {
                copy.set(Opt(member), json!(chosen));
            }
        });
    }
}

/// `ExperimentalTab`.
fn experimental(ui: &mut Ui, copy: &mut OptionsCopy) {
    ui.add_space(8.0);
    section(ui, "预览选项", 16.0);
    let flags = [
        ("CompactUI", "紧凑界面"),
        ("DisableAnimations", "禁用界面动画"),
        ("NewAutolayout", "使用新的自动布局方法"),
        ("AdaptiveDebounce", "使用自适应防抖使节点更新更平滑"),
        ("PopulateMRUOnStart", "在启动界面中填充最近列表"),
    ];
    for (member, text) in flags {
        check(ui, copy, Opt(member), 16.0, text);
        ui.add_space(4.0);
    }
    ui.separator();
    ui.add_space(8.0);
    ui.label(RichText::new("文件对话框中显示的自定义位置（每行一个）").font(theme::interface(12.0)).color(theme::LABEL_DEFAULT));
    let setting = Pref("Locations", "Custom");
    let mut locations = copy.text(setting);
    let mut field = egui::TextEdit::multiline(&mut locations);
    field = field.desired_rows(8);
    field = field.desired_width(f32::INFINITY);
    if ui.add_sized(Vec2::new(ui.available_width(), 200.0), field).changed() {
        copy.set(setting, Value::String(locations));
    }
    ui.add_space(8.0);
    check(ui, copy, Pref("Locations", "ShowCustomOnly"), 0.0, "仅显示这些位置");
    note(ui, 0.0, "这会减少目录树中的杂乱项。你仍可输入路径或使用顶部的面包屑访问任意位置。", theme::LABEL_DEFAULT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};

    /// The page's place in the window at its full size, its border and
    /// margin left out.
    const PLACE: Rect = Rect { min: Pos2::new(160.0, 100.0), max: Pos2::new(845.0, 660.0) };

    fn context() -> egui::Context {
        let context = egui::Context::default();
        theme::apply(&context);
        context.global_style_mut(|style| {
            style.interaction.tooltip_delay = 0.0;
            style.interaction.show_tooltips_only_when_still = false;
        });
        context
    }

    fn copy() -> OptionsCopy {
        OptionsCopy::load(&UserOptions::new(), &Preferences::new())
    }

    /// A text drawn: what it says, its rect, and the rect it is clipped to.
    type Drawn = (String, Rect, Rect);

    /// A frame of `tab` with these events. Returns the texts drawn.
    fn frame(context: &egui::Context, tab: OptionsTab, copy: &mut OptionsCopy, events: Vec<Event>) -> Vec<Drawn> {
        frame_at(context, tab, copy, events, PLACE)
    }

    fn frame_at(context: &egui::Context, tab: OptionsTab, copy: &mut OptionsCopy, events: Vec<Event>, place: Rect) -> Vec<Drawn> {
        let screen_size = Vec2::new(1333.0, (place.bottom() + 16.0).max(800.0));
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen_size)), events, ..Default::default() };
        let mut dialogs = FileDialogs::default();
        let output = context.run_ui(input, |ui| {
            let mut page_ui = ui.new_child(egui::UiBuilder::new().max_rect(place).layout(Layout::top_down(Align::Min)));
            page(&mut page_ui, tab, copy, &mut dialogs);
        });
        let mut texts = Vec::new();
        let mut shapes: Vec<(Shape, Rect)> = output.shapes.iter().map(|clipped| (clipped.shape.clone(), clipped.clip_rect)).collect();
        while let Some((shape, clip)) = shapes.pop() {
            match shape {
                Shape::Vec(inner) => shapes.extend(inner.into_iter().map(|shape| (shape, clip))),
                Shape::Text(text) => texts.push((text.galley.text().to_string(), text.galley.rect.translate(text.pos.to_vec2()), clip)),
                _ => {}
            }
        }
        output.drop_without_applying_deltas();
        texts
    }

    fn settle(context: &egui::Context, tab: OptionsTab, copy: &mut OptionsCopy) -> Vec<Drawn> {
        frame(context, tab, copy, Vec::new());
        frame(context, tab, copy, Vec::new())
    }

    fn rect_of(texts: &[Drawn], wanted: &str) -> Rect {
        let found = texts.iter().find(|(text, ..)| text == wanted);
        found.unwrap_or_else(|| panic!("{wanted} is not drawn")).1
    }

    fn click(context: &egui::Context, tab: OptionsTab, copy: &mut OptionsCopy, position: Pos2) {
        let button = |pressed| Event::PointerButton { pos: position, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        frame(context, tab, copy, vec![Event::PointerMoved(position)]);
        frame(context, tab, copy, vec![button(true)]);
        frame(context, tab, copy, vec![button(false)]);
    }

    #[test]
    fn accepting_edits_preserves_other_windows_live_settings() {
        let mut options = UserOptions::new();
        let mut preferences = Preferences::new();
        let mut copy = OptionsCopy::load(&options, &preferences);
        copy.set(Opt("GridSize"), json!(50));
        copy.set(Pref("Cache", "SmartCache"), json!(true));

        options.set_value("ExpandDataView", json!(false));
        options.set_value("ShowGrid", json!(false));
        preferences.set_member("Locations", "Projects", json!("/external/projects"));
        copy.save(&mut options, &mut preferences);

        assert_eq!(options.value("GridSize"), json!(50));
        assert_eq!(preferences.member("Cache", "SmartCache"), json!(true));
        assert_eq!(options.value("ExpandDataView"), json!(false));
        assert_eq!(options.value("ShowGrid"), json!(false));
        assert_eq!(preferences.member("Locations", "Projects"), json!("/external/projects"));
    }

    #[test]
    fn untouched_drafts_follow_live_settings_without_becoming_edits() {
        let mut options = UserOptions::new();
        let mut preferences = Preferences::new();
        let mut copy = OptionsCopy::load(&options, &preferences);

        options.set_value("ExpandDataView", json!(false));
        options.set_value("ShowGrid", json!(false));
        options.set_value("AltRotate", json!(true));
        options.set_value("AltPan", json!(true));
        options.set_value("AltZoom", json!(true));
        options.set_value("ToolboxStyle", json!("Panel"));
        preferences.set_member("Locations", "Projects", json!("/onboard/projects"));
        copy.refresh(&options, &preferences);

        for name in ["ExpandDataView", "ShowGrid", "AltRotate", "AltPan", "AltZoom", "ToolboxStyle"] {
            assert_eq!(copy.get(Opt(name)), options.value(name));
        }
        assert_eq!(copy.get(Pref("Locations", "Projects")), json!("/onboard/projects"));

        // An external change after the last refresh still wins when the
        // user has not edited that setting in Options.
        options.set_value("ShowGrid", json!(true));
        preferences.set_member("Locations", "Projects", json!("/latest/projects"));
        copy.save(&mut options, &mut preferences);
        assert_eq!(options.value("ShowGrid"), json!(true));
        assert_eq!(preferences.member("Locations", "Projects"), json!("/latest/projects"));
    }

    #[test]
    fn refresh_preserves_edits_until_the_live_settings_match() {
        let mut options = UserOptions::new();
        let mut preferences = Preferences::new();
        let mut copy = OptionsCopy::load(&options, &preferences);
        copy.set(Opt("GridSize"), json!(50));
        copy.set(Pref("Locations", "Projects"), json!("/draft/projects"));

        options.set_value("GridSize", json!(75));
        preferences.set_member("Locations", "Projects", json!("/external/projects"));
        copy.refresh(&options, &preferences);
        assert_eq!(copy.get(Opt("GridSize")), json!(50));
        assert_eq!(copy.get(Pref("Locations", "Projects")), json!("/draft/projects"));

        options.set_value("GridSize", json!(50));
        preferences.set_member("Locations", "Projects", json!("/draft/projects"));
        copy.refresh(&options, &preferences);
        options.set_value("GridSize", json!(100));
        preferences.set_member("Locations", "Projects", json!("/latest/projects"));
        copy.refresh(&options, &preferences);
        assert_eq!(copy.get(Opt("GridSize")), json!(100));
        assert_eq!(copy.get(Pref("Locations", "Projects")), json!("/latest/projects"));
    }

    #[test]
    fn page_reset_stays_pending_and_preserves_other_pages_live_values() {
        let mut options = UserOptions::new();
        let mut preferences = Preferences::new();
        options.set_value("GridSize", json!(75));
        options.set_value("ShowGrid", json!(false));
        let mut copy = OptionsCopy::load(&options, &preferences);

        copy.reset(OptionsTab::Graph);
        preferences.set_member("Locations", "Projects", json!("/external/projects"));
        copy.refresh(&options, &preferences);
        assert_eq!(copy.get(Opt("GridSize")), UserOptions::new().value("GridSize"));
        assert_eq!(options.value("GridSize"), json!(75));
        copy.save(&mut options, &mut preferences);

        assert_eq!(options.value("GridSize"), UserOptions::new().value("GridSize"));
        assert_eq!(options.value("ShowGrid"), json!(false));
        assert_eq!(preferences.member("Locations", "Projects"), json!("/external/projects"));
    }

    #[test]
    fn accepting_an_untouched_draft_keeps_settings_clean() {
        let mut options = UserOptions::new();
        let mut preferences = Preferences::new();
        let copy = OptionsCopy::load(&options, &preferences);
        copy.save(&mut options, &mut preferences);
        assert!(!options.changed());
        assert!(!preferences.changed());
    }

    #[test]
    fn toolbox_labels_keep_their_96_column() {
        for style in ["Menus", "Panel"] {
            let context = context();
            let mut copy = copy();
            copy.set(Opt("ToolboxStyle"), Value::String(style.to_string()));
            let texts = settle(&context, OptionsTab::Toolbox, &mut copy);
            let mut labels = vec!["配置", "布局", "最大结果数"];
            if style == "Menus" {
                labels.push("组织");
            }
            // Right-aligned in the 96 column, "Maximum Results" running out
            // of it on the left as it does in Gaea.
            let column = rect_of(&texts, "配置").right();
            for label in labels {
                let rect = rect_of(&texts, label);
                assert!((rect.right() - column).abs() <= 0.5, "{style}: {label} ends at {}, not {column}", rect.right());
            }
            // "Search Results" 26 in, in the row of the first of its check
            // boxes, which line up with the other checks at 112.
            let search = rect_of(&texts, "搜索结果");
            let family = rect_of(&texts, "显示族名称");
            assert!((search.left() - (column - 96.0 + 26.0)).abs() <= 0.5, "{style}: {search:?}");
            assert!((search.center().y - family.center().y).abs() <= 1.0, "{style}: {search:?} is not in the row of {family:?}");
            for check in ["显示图标", "高亮最常用的节点"] {
                assert!((family.left() - rect_of(&texts, check).left()).abs() <= 0.5, "{style}: {check} does not line up");
            }
        }
    }

    #[test]
    fn long_folder_paths_show_their_ends() {
        let context = context();
        let mut copy = copy();
        let shared = "/home/someone/Documents/Terrains/Clients/Northern Range Survey/Season Two/Exports/Working Copies/Revisions/";
        let user_files = format!("{shared}user files kept for the alpine set");
        let project_files = format!("{shared}project files kept for the coastal set");
        copy.set(Pref("Locations", "Documents"), Value::String(user_files.clone()));
        copy.set(Pref("Locations", "Projects"), Value::String(project_files.clone()));
        let texts = settle(&context, OptionsTab::Paths, &mut copy);
        for (path, end) in [(&user_files, "alpine set"), (&project_files, "coastal set")] {
            let shown = texts.iter().find(|(text, ..)| text.starts_with("/...") && text.ends_with(end));
            let (_, rect, clip) = shown.unwrap_or_else(|| panic!("{path} is not shown by its end: {texts:?}"));
            assert!(clip.expand(0.5).contains_rect(*rect), "{rect:?} is cut off at {clip:?}");
        }

        // Hovered, the whole path shows as the tooltip.
        let shown = texts.iter().find(|(text, ..)| text.starts_with("/...") && text.ends_with("alpine set")).unwrap().1;
        frame(&context, OptionsTab::Paths, &mut copy, vec![Event::PointerMoved(shown.center())]);
        let texts = frame(&context, OptionsTab::Paths, &mut copy, vec![Event::PointerMoved(shown.center())]);
        assert!(texts.iter().any(|(text, ..)| *text == user_files), "no tooltip with {user_files}");

        // Clicked at its end, the whole path is typed in at its end.
        click(&context, OptionsTab::Paths, &mut copy, Pos2::new(shown.right() + 1.0, shown.center().y));
        frame(&context, OptionsTab::Paths, &mut copy, Vec::new());
        frame(&context, OptionsTab::Paths, &mut copy, vec![Event::Text("s".to_string())]);
        assert_eq!(copy.text(Pref("Locations", "Documents")), format!("{user_files}s"));
        assert_eq!(copy.text(Pref("Locations", "Projects")), project_files);
    }

    #[test]
    fn pages_keep_their_labels_inside_narrow_viewports() {
        for width in [300.0, 380.0, 430.0, 685.0] {
            let place = Rect::from_min_size(PLACE.min, Vec2::new(width, 1600.0));
            for tab in ALL_PAGES {
                let context = context();
                let mut copy = copy();
                frame_at(&context, tab, &mut copy, Vec::new(), place);
                let texts = frame_at(&context, tab, &mut copy, Vec::new(), place);
                for (text, rect, _) in texts {
                    assert!(rect.right() <= place.right() + 0.5, "{tab:?} at {width}: {text:?} extends beyond the page: {rect:?}");
                }
            }
        }
    }

    #[test]
    fn narrow_navigation_sliders_can_reach_their_right_end() {
        for width in [300.0, 380.0, 430.0] {
            let context = context();
            let mut copy = copy();
            let place = Rect::from_min_size(PLACE.min, Vec2::new(width, 1000.0));
            frame_at(&context, OptionsTab::Navigation, &mut copy, Vec::new(), place);
            let texts = frame_at(&context, OptionsTab::Navigation, &mut copy, Vec::new(), place);
            let sensitivity = texts.iter().filter(|(text, ..)| text == "灵敏度").min_by(|left, right| left.1.top().total_cmp(&right.1.top()));
            let sensitivity = sensitivity.expect("the sensitivity label must remain visible").1;
            let position = Pos2::new(place.right() - 4.0, sensitivity.center().y);
            let button = |pressed| Event::PointerButton { pos: position, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            frame_at(&context, OptionsTab::Navigation, &mut copy, vec![Event::PointerMoved(position)], place);
            frame_at(&context, OptionsTab::Navigation, &mut copy, vec![button(true)], place);
            frame_at(&context, OptionsTab::Navigation, &mut copy, vec![button(false)], place);
            assert!(copy.number(Opt("RotateSensitivity")) > 1.99, "at {width}, the visible slider cannot reach its maximum");
        }
    }

    #[test]
    fn carets_go_to_the_same_place_in_the_whole_path() {
        let path = "C:\\Users\\someone\\Documents\\Terrains";
        let shown = "C:\\...Terrains";
        // In the root.
        assert_eq!(caret_in_path(shown, path, 0), 0);
        assert_eq!(caret_in_path(shown, path, 3), 3);
        // On the "...": where the end starts.
        assert_eq!(caret_in_path(shown, path, 4), path.len() - 8);
        // In the end, as far from the path's end.
        assert_eq!(caret_in_path(shown, path, 6), path.len() - 8);
        assert_eq!(caret_in_path(shown, path, 10), path.len() - 4);
        assert_eq!(caret_in_path(shown, path, shown.len()), path.len());
        // A path with no root.
        assert_eq!(caret_in_path("...Terrains", "Documents/Terrains", 11), 18);
        assert_eq!(caret_in_path("...Terrains", "Documents/Terrains", 0), 0);
        assert_eq!(caret_in_path("...Terrains", "Documents/Terrains", 2), 10);
    }
}
