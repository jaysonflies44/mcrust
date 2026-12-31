//! C8/C9/G1 menu flow state machine (platform glue, no
//! game rules): title to select world to create/load world
//! to generating to in game to pause to save + title, plus
//! options from title/pause. G1 makes title/select/create
//! exact-OG complete: full title button set with
//! present-but-disabled Multiplayer/Realms/friends/
//! language/accessibility, SelectWorld search + scrollable
//! list + Play/Edit/Delete/Re-Create(disabled)/Create/Back
//! with OG enablement, EditWorld rename, delete ConfirmScreen,
//! CreateWorld Game/World/More tabs with gamemode (Survival
//! and Creative selectable, Hardcore present-but-disabled),
//! difficulty, allow-cheats, seed, world-type/customize and
//! structures/bonus-chest switches present-but-disabled,
//! More-tab buttons present-but-disabled. Layout/labels
//! come from the mirrored screen classes; this module owns
//! transitions, back behaviour, touch tap/drag handling and
//! pending platform actions the Android layer executes.
//! Integrated-server decision: DECISIONS.md C8.
//!
//! GUI scale: all layout is in OG gui units; the platform
//! converts pixels by gui_scale_factor (auto fits ~480x270
//! gui units, explicit 1..=4; stated adaptation of OG
//! guiScale) and every screen above lays out from the
//! resulting gui width/height, so OG coordinates hold at
//! any scale.

use crate::net::minecraft::client::gui::components::abstract_slider_button;
use crate::net::minecraft::client::gui::components::button::Button;
use crate::net::minecraft::client::gui::components::options_list::{self, Entry, ListLayout};
use crate::net::minecraft::client::gui::gui::{Gui, ScreenKind};
use crate::net::minecraft::client::gui::screens::credits_and_attribution_screen;
use crate::net::minecraft::client::gui::screens::inventory::creative_mode_inventory_screen::{
    self, CreativeClick, CreativeSlot,
};
use crate::net::minecraft::client::gui::screens::inventory::creative_mode_inventory_screen__item_picker_menu::ItemPickerMenu;
use crate::net::minecraft::client::gui::screens::inventory::inventory_screen;
use crate::net::minecraft::world::item::creative_mode_tab__type::Type as CreativeTabType;
use crate::net::minecraft::world::item::creative_mode_tabs;
use crate::net::minecraft::world::level::game_type::GameType;
use crate::net::minecraft::client::gui::screens::options::controls::{
    controls_screen, key_binds_list, key_binds_screen,
};
use crate::net::minecraft::client::gui::screens::options::{
    accessibility_options_screen, chat_options_screen, font_options_screen, language_select_screen,
    mouse_settings_screen, online_options_screen, options_screen, options_sub_screen,
    skin_customization_screen, sound_options_screen, video_settings_screen,
};
use crate::net::minecraft::client::gui::screens::packs::pack_selection_screen;
use crate::net::minecraft::client::gui::screens::pause_screen;
use crate::net::minecraft::client::gui::screens::telemetry::telemetry_info_screen;
use crate::net::minecraft::client::gui::screens::title_screen;
use crate::net::minecraft::client::gui::screens::world_options_screen::{self, WorldOptionsState};
use crate::net::minecraft::client::gui::screens::worldselection::{
    create_world_screen::{self, CreateTab},
    edit_world_screen, select_world_screen,
    world_creation_ui_state::WorldCreationUiState,
    world_selection_list,
};
use crate::net::minecraft::client::gui::screens::{
    confirm_screen, death_screen, death_screen__title_confirm_screen,
};
use crate::net::minecraft::client::options::Options;
use crate::net::minecraft::world::inventory::abstract_container_menu::OUTSIDE_SLOT;
use crate::net::minecraft::world::inventory::container_input::ContainerInput;
use crate::net::minecraft::world::inventory::inventory_menu::InventoryMenu;
use crate::net::minecraft::world::level::levelgen::world_options::WorldOptions;
use crate::net::minecraft::world::level::storage::level_summary::LevelSummary;

/// Platform autosave interval: 6,000 game ticks (5 minutes
/// at OG 20 TPS). Stated McRust base policy, not OG.
pub const AUTOSAVE_INTERVAL_TICKS: u64 = 6_000;
/// Double-tap window for world-row join (touch adaptation
/// of OG double-click; platform value, stated).
pub const DOUBLE_TAP_MS: u64 = 400;
/// Drag distance before a touch becomes a list scroll
/// instead of a tap (platform value, stated).
pub const DRAG_THRESHOLD: f64 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppScreen {
    Loading,
    Title,
    SelectWorld,
    CreateWorld,
    EditWorld,
    ConfirmDelete,
    Options,
    SkinCustomization,
    SoundOptions,
    VideoSettings,
    Controls,
    KeyBinds,
    MouseSettings,
    LanguageSelect,
    FontOptions,
    ChatOptions,
    AccessibilityOptions,
    OnlineOptions,
    ResourcePacks,
    Telemetry,
    Credits,
    WorldOptions,
    Generating,
    InGame,
    Pause,
    /// G4 survival InventoryScreen (isPauseScreen true).
    Inventory,
    /// G5 CreativeModeInventoryScreen (isPauseScreen
    /// true via AbstractContainerScreen).
    CreativeInventory,
    /// G3 DeathScreen (isPauseScreen false).
    Death,
    /// G3 DeathScreen$TitleConfirmScreen.
    ConfirmDeathTitle,
}

impl AppScreen {
    pub fn is_options_screen(&self) -> bool {
        matches!(
            self,
            AppScreen::Options
                | AppScreen::SkinCustomization
                | AppScreen::SoundOptions
                | AppScreen::VideoSettings
                | AppScreen::Controls
                | AppScreen::KeyBinds
                | AppScreen::MouseSettings
                | AppScreen::LanguageSelect
                | AppScreen::FontOptions
                | AppScreen::ChatOptions
                | AppScreen::AccessibilityOptions
                | AppScreen::OnlineOptions
                | AppScreen::ResourcePacks
                | AppScreen::Telemetry
                | AppScreen::Credits
                | AppScreen::WorldOptions
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingAction {
    Quit,
    /// Open Android keyboard for "name"/"seed"/"search"/
    /// "edit_name".
    TextInput(&'static str),
    /// Build the world on a worker thread. Settings are the
    /// G1 create-screen values to persist (level.dat
    /// GameType/difficulty_settings/allowCommands +
    /// world_gen_settings generate_structures/bonus_chest).
    CreateWorld {
        name: String,
        seed: i64,
        game_type: i32,
        difficulty: String,
        allow_commands: bool,
        generate_structures: bool,
        bonus_chest: bool,
    },
    LoadWorld {
        id: String,
    },
    /// Delete confirmed on the OG ConfirmScreen; platform
    /// deletes the folder, refreshes, then calls
    /// on_world_deleted / on_world_delete_failed.
    DeleteWorld {
        id: String,
    },
    /// Rename confirmed in EditWorld; platform rewrites
    /// level.dat, refreshes, then calls on_world_renamed /
    /// on_world_rename_failed.
    RenameWorld {
        id: String,
        name: String,
    },
    SaveAndQuit,
    Autosave,
    SaveOptions,
    /// WorldOptionsScreen Apply Changes: platform writes
    /// level.dat GameType/difficulty_settings/allowCommands
    /// and saves the world.
    ApplyWorldOptions {
        game_type: i32,
        /// G5 personal gamemode: applied live to the
        /// player (abilities), default stays in level.dat.
        personal_game_type: i32,
        difficulty: String,
        difficulty_locked: bool,
        allow_commands: bool,
    },
    /// G3 DeathScreen Respawn: platform respawns the player
    /// at world spawn (keepInventory false) and calls
    /// on_respawned.
    Respawn,
    /// G4: drop selected hotbar item (Q key / DROP).
    DropSelected {
        all: bool,
    },
    /// G4: swap selected with offhand (F key).
    SwapOffhand,
}

#[derive(Clone, Debug)]
struct TouchState {
    start_x: f64,
    start_y: f64,
    last_y: f64,
    hit_id: Option<&'static str>,
    hit_arg: &'static str,
    /// Active slider drag: (button id, arg, x, width).
    slider: Option<(&'static str, &'static str, i32, i32)>,
    in_options_list: bool,
    row_position: Option<usize>,
    in_list: bool,
    on_scrollbar: bool,
    dragged: bool,
}

#[derive(Clone, Debug)]
pub struct MenuState {
    pub screen: AppScreen,
    pub gui: Gui,
    pub options: Options,
    options_return: AppScreen,
    /// Create-screen name/seed mirrors (keyboard dialog +
    /// platform create read these; kept in sync with
    /// create_state).
    pub world_name: String,
    pub seed_text: String,
    pub create_state: WorldCreationUiState,
    pub create_tab: CreateTab,
    create_return: AppScreen,
    pub status: String,
    pub pending: Option<PendingAction>,
    pub game_ticks: u64,
    pub splash_index: usize,
    pub saved_worlds: Vec<LevelSummary>,
    /// True once the platform has listed saves at least
    /// once; gates the OG empty-list to CreateWorld jump so
    /// an unloaded list is never mistaken for empty.
    pub saved_worlds_loaded: bool,
    pub search_text: String,
    pub selected_world_id: Option<String>,
    pub list_scroll: f64,
    pub edit_world_id: Option<String>,
    pub edit_world_name: String,
    pub delete_world: Option<LevelSummary>,
    pub options_unknown: Vec<(String, String)>,
    /// Options navigation stack (lastScreen chain).
    pub nav_stack: Vec<AppScreen>,
    pub options_scroll: f64,
    pub language_search: String,
    pub pack_search: String,
    pub world_options_initial: WorldOptionsState,
    pub world_options_wanted: WorldOptionsState,
    pub last_autosave_tick: u64,
    /// G3 death-screen state (score/cause snapshot at
    /// death, OG DeathScreen constructor args).
    pub death_score: i32,
    pub death_cause_key: Option<&'static str>,
    pub death_delay_ticker: i32,
    touch: Option<TouchState>,
    last_row_tap: Option<(String, u64)>,
    /// G4 survival inventory menu (carried + crafting).
    pub inventory_menu: InventoryMenu,
    /// Queued container clicks for the platform to
    /// apply against the player inventory.
    pub inventory_clicks: Vec<(i32, i32, ContainerInput)>,
    /// Set when inventory closes: platform must run
    /// InventoryMenu::removed place-back-or-drop.
    pub inventory_close_pending: bool,
    pub inventory_hover_slot: Option<usize>,
    /// Last touch/mouse position in gui units (OG mouseX/Y
    /// for EntityPortraitWidget follow-cursor).
    pub cursor: (f64, f64),
    /// Touch-pressed widget (id, action_arg) between
    /// down and up/cancel: OG isHoveredOrFocused while
    /// holding, so the highlighted sprite (white outline)
    /// shows as press feedback. Cleared on release; the
    /// cursor stays, so hover highlight remains like OG
    /// mouse hover after a click.
    pub pressed_button: Option<(&'static str, &'static str)>,
    pub inventory_tooltip_slot: Option<usize>,
    pub inventory_quick_move_armed: bool,
    inv_touch: Option<InvTouch>,
    last_slot_tap: Option<(usize, u64)>,
    /// G5 player gamemode mirror (platform syncs on
    /// install/apply; decides survival vs creative
    /// inventory on INV/E, OG hasInfiniteMaterials).
    pub player_game_type: GameType,
    /// G5 creative screen state. Selected tab persists
    /// across opens (OG static selectedTab).
    pub creative_tab: usize,
    pub creative_search: String,
    pub creative_scroll: f32,
    pub creative_hover: Option<CreativeSlot>,
    pub creative_tooltip: Option<CreativeSlot>,
    pub creative_tab_tooltip: Option<usize>,
    pub creative_clicks: Vec<CreativeClick>,
    creative_touch: Option<CreativeTouch>,
    last_creative_tap: Option<(CreativeSlot, u64)>,
    /// G12 AbstractWidget.playDownSound count (drained
    /// by the platform sound engine).
    pub ui_clicks: u32,
}

/// G5 creative touch gesture state (platform).
#[derive(Clone, Debug)]
struct CreativeTouch {
    start_x: f64,
    start_y: f64,
    start_ms: u64,
    slot: Option<CreativeSlot>,
    tab: Option<usize>,
    button_id: Option<&'static str>,
    on_search_box: bool,
    on_scrollbar: bool,
    dragged: bool,
}

/// G4 inventory touch gesture state (platform).
#[derive(Clone, Debug)]
struct InvTouch {
    start_x: f64,
    start_y: f64,
    start_ms: u64,
    slot: Option<usize>,
    button_id: Option<&'static str>,
    dragged: bool,
}

/// Long-press threshold for split/place-one + tooltip
/// (touch adaptation of OG secondary click; platform).
pub const LONG_PRESS_MS: u64 = 450;

impl Default for MenuState {
    fn default() -> Self {
        Self::new()
    }
}

impl MenuState {
    pub fn new() -> Self {
        let create_state = WorldCreationUiState::new();
        Self {
            screen: AppScreen::Loading,
            gui: Gui::new(),
            options: Options::new(),
            options_return: AppScreen::Title,
            world_name: create_state.name.clone(),
            seed_text: create_state.seed.clone(),
            create_state,
            create_tab: CreateTab::Game,
            create_return: AppScreen::SelectWorld,
            status: "starting".to_string(),
            pending: None,
            game_ticks: 0,
            splash_index: 0,
            saved_worlds: Vec::new(),
            saved_worlds_loaded: false,
            search_text: String::new(),
            selected_world_id: None,
            list_scroll: 0.0,
            edit_world_id: None,
            edit_world_name: String::new(),
            delete_world: None,
            options_unknown: Vec::new(),
            nav_stack: Vec::new(),
            options_scroll: 0.0,
            language_search: String::new(),
            pack_search: String::new(),
            world_options_initial: WorldOptionsState::default(),
            world_options_wanted: WorldOptionsState::default(),
            last_autosave_tick: 0,
            death_score: 0,
            death_cause_key: None,
            death_delay_ticker: 0,
            touch: None,
            last_row_tap: None,
            inventory_menu: InventoryMenu::new(),
            inventory_clicks: Vec::new(),
            inventory_close_pending: false,
            inventory_hover_slot: None,
            cursor: (240.0, 135.0),
            pressed_button: None,
            inventory_tooltip_slot: None,
            inventory_quick_move_armed: false,
            inv_touch: None,
            last_slot_tap: None,
            player_game_type: GameType::Survival,
            creative_tab: creative_mode_tabs::BUILDING_BLOCKS,
            creative_search: String::new(),
            creative_scroll: 0.0,
            creative_hover: None,
            creative_tooltip: None,
            creative_tab_tooltip: None,
            creative_clicks: Vec::new(),
            creative_touch: None,
            last_creative_tap: None,
            ui_clicks: 0,
        }
    }

    fn set_screen(&mut self, screen: AppScreen) {
        self.screen = screen;
        self.gui.set_screen(match screen {
            AppScreen::Title => Some(ScreenKind::Title),
            AppScreen::SelectWorld => Some(ScreenKind::SelectWorld),
            AppScreen::CreateWorld => Some(ScreenKind::CreateWorld),
            AppScreen::EditWorld => Some(ScreenKind::EditWorld),
            AppScreen::ConfirmDelete => Some(ScreenKind::ConfirmDelete),
            AppScreen::Options
            | AppScreen::SkinCustomization
            | AppScreen::SoundOptions
            | AppScreen::VideoSettings
            | AppScreen::Controls
            | AppScreen::KeyBinds
            | AppScreen::MouseSettings
            | AppScreen::LanguageSelect
            | AppScreen::FontOptions
            | AppScreen::ChatOptions
            | AppScreen::AccessibilityOptions
            | AppScreen::OnlineOptions
            | AppScreen::ResourcePacks
            | AppScreen::Telemetry
            | AppScreen::Credits
            | AppScreen::WorldOptions => Some(ScreenKind::Options),
            AppScreen::Pause => Some(ScreenKind::Pause),
            AppScreen::Inventory => Some(ScreenKind::Inventory),
            AppScreen::CreativeInventory => Some(ScreenKind::CreativeInventory),
            AppScreen::Death | AppScreen::ConfirmDeathTitle => Some(ScreenKind::Death),
            AppScreen::Generating => Some(ScreenKind::Generating),
            AppScreen::Loading | AppScreen::InGame => None,
        });
    }

    pub fn on_data_ready(&mut self, splash_count: usize) {
        if splash_count > 0 {
            self.splash_index %= splash_count;
        }
        self.set_screen(AppScreen::Title);
    }

    pub fn is_paused(&self) -> bool {
        matches!(
            self.screen,
            AppScreen::Pause | AppScreen::Inventory | AppScreen::CreativeInventory
        ) || (self.screen.is_options_screen() && self.options_return == AppScreen::Pause)
    }

    /// Open an options-tree screen, pushing lastScreen.
    pub fn open_options_screen(&mut self, screen: AppScreen) {
        if self.screen == AppScreen::Title || self.screen == AppScreen::Pause {
            self.options_return = self.screen;
            self.nav_stack.clear();
        } else {
            self.nav_stack.push(self.screen);
        }
        self.options_scroll = 0.0;
        self.set_screen(screen);
    }

    /// Done/onClose: return to lastScreen; leaving the
    /// tree saves options (OG removed()).
    pub fn close_options_screen(&mut self) {
        if let Some(parent) = self.nav_stack.pop() {
            self.options_scroll = 0.0;
            self.set_screen(parent);
        } else {
            let back = self.options_return;
            if self.pending.is_none() {
                self.pending = Some(PendingAction::SaveOptions);
            }
            self.set_screen(back);
        }
    }

    /// Platform sync of WorldOptions state from level.dat.
    pub fn sync_world_options(&mut self, state: WorldOptionsState) {
        self.world_options_initial = state;
        self.world_options_wanted = state;
    }

    /// OptionsList entries for sub-screens (None for
    /// screens with custom layouts).
    pub fn options_entries(&self) -> Option<Vec<Entry>> {
        Some(match self.screen {
            AppScreen::SkinCustomization => skin_customization_screen::entries(),
            AppScreen::SoundOptions => sound_options_screen::entries(),
            AppScreen::VideoSettings => video_settings_screen::entries(),
            AppScreen::Controls => controls_screen::entries(),
            AppScreen::MouseSettings => mouse_settings_screen::entries(),
            AppScreen::FontOptions => font_options_screen::entries(),
            AppScreen::ChatOptions => chat_options_screen::entries(),
            AppScreen::AccessibilityOptions => accessibility_options_screen::entries(),
            AppScreen::OnlineOptions => online_options_screen::entries(),
            _ => return None,
        })
    }

    pub fn options_list_layout(&self, gui_width: i32, gui_height: i32) -> Option<ListLayout> {
        let entries = self.options_entries()?;
        Some(options_list::layout(
            &entries,
            gui_width,
            gui_height,
            options_sub_screen::HEADER_HEIGHT,
            options_sub_screen::FOOTER_HEIGHT,
            self.options_scroll,
            &self.options,
        ))
    }

    /// Title lang key for options-tree screens.
    pub fn options_title_key(&self) -> Option<&'static str> {
        Some(match self.screen {
            AppScreen::Options => options_screen::TITLE_KEY,
            AppScreen::SkinCustomization => skin_customization_screen::TITLE_KEY,
            AppScreen::SoundOptions => sound_options_screen::TITLE_KEY,
            AppScreen::VideoSettings => video_settings_screen::TITLE_KEY,
            AppScreen::Controls => controls_screen::TITLE_KEY,
            AppScreen::KeyBinds => key_binds_screen::TITLE_KEY,
            AppScreen::MouseSettings => mouse_settings_screen::TITLE_KEY,
            AppScreen::LanguageSelect => language_select_screen::TITLE_KEY,
            AppScreen::FontOptions => font_options_screen::TITLE_KEY,
            AppScreen::ChatOptions => chat_options_screen::TITLE_KEY,
            AppScreen::AccessibilityOptions => accessibility_options_screen::TITLE_KEY,
            AppScreen::OnlineOptions => online_options_screen::TITLE_KEY,
            AppScreen::ResourcePacks => pack_selection_screen::TITLE_KEY,
            AppScreen::Telemetry => telemetry_info_screen::TITLE_KEY,
            AppScreen::Credits => credits_and_attribution_screen::TITLE_KEY,
            AppScreen::WorldOptions => world_options_screen::TITLE_KEY,
            _ => return None,
        })
    }

    /// (content_height, list_height) for scroll clamping.
    fn options_scroll_bounds(&self, gui_height: i32) -> Option<(i32, i32)> {
        if let Some(entries) = self.options_entries() {
            return Some((options_list::content_height(&entries), gui_height - 66));
        }
        match self.screen {
            AppScreen::KeyBinds => Some((
                key_binds_list::content_height(key_binds_list::rows(&|k| k.to_string()).len()),
                gui_height - 66,
            )),
            AppScreen::WorldOptions => Some((188, gui_height - 66)),
            AppScreen::LanguageSelect => Some((
                language_select_screen::filtered(&self.language_search).len() as i32
                    * language_select_screen::ENTRY_HEIGHT
                    + 4,
                gui_height
                    - language_select_screen::HEADER_HEIGHT
                    - language_select_screen::FOOTER_HEIGHT,
            )),
            _ => None,
        }
    }

    pub fn tick_game(&mut self) -> bool {
        if self.screen == AppScreen::InGame {
            self.game_ticks += 1;
            true
        } else {
            false
        }
    }

    /// Effective create state (name/seed mirrors win, so
    /// direct field writes by platform/tests are honoured).
    pub fn effective_create_state(&self) -> WorldCreationUiState {
        let mut state = self.create_state.clone();
        state.name = self.world_name.clone();
        state.seed = self.seed_text.clone();
        state
    }

    fn sync_create_mirrors(&mut self) {
        self.world_name = self.create_state.name.clone();
        self.seed_text = self.create_state.seed.clone();
    }

    /// OG CreateWorldScreen.openFresh: fresh ui state, Game
    /// tab first.
    fn open_create(&mut self, return_to: AppScreen) {
        self.create_state = WorldCreationUiState::new();
        self.create_tab = CreateTab::Game;
        self.create_return = return_to;
        self.sync_create_mirrors();
        self.set_screen(AppScreen::CreateWorld);
    }

    pub fn selected_summary(&self) -> Option<&LevelSummary> {
        let id = self.selected_world_id.as_ref()?;
        self.saved_worlds.iter().find(|w| &w.level_id == id)
    }

    /// Filtered saved-world indices in OG list order.
    pub fn filtered_world_indices(&self) -> Vec<usize> {
        world_selection_list::filtered_indices(&self.search_text, &self.saved_worlds)
    }

    /// Platform refresh of the saves list. Selection is
    /// preserved by level id (OG fillLevels); scroll is
    /// clamped (refreshScrollAmount). OG handleNewLevels:
    /// an empty singleplayer list opens CreateWorld fresh
    /// (cancel returns to title, the setScreen(null) case).
    pub fn set_saved_worlds(&mut self, worlds: Vec<LevelSummary>) {
        self.saved_worlds = worlds;
        self.saved_worlds_loaded = true;
        if let Some(id) = &self.selected_world_id {
            if !self.saved_worlds.iter().any(|w| &w.level_id == id) {
                self.selected_world_id = None;
            }
        }
        self.list_scroll = self.list_scroll.max(0.0);
        if self.screen == AppScreen::SelectWorld && self.saved_worlds.is_empty() {
            self.open_create(AppScreen::Title);
        }
    }

    pub fn buttons(&self, gui_width: i32, gui_height: i32) -> Vec<Button> {
        let mut out = match self.screen {
            AppScreen::Title => title_screen::buttons(gui_width, gui_height),
            AppScreen::SelectWorld => select_world_screen::buttons(
                gui_width,
                gui_height,
                &self.search_text,
                self.selected_summary(),
            ),
            AppScreen::CreateWorld => create_world_screen::buttons(
                gui_width,
                gui_height,
                self.create_tab,
                &self.effective_create_state(),
            ),
            AppScreen::EditWorld => {
                let has_icon = self
                    .edit_world_id
                    .as_ref()
                    .and_then(|id| self.saved_worlds.iter().find(|w| &w.level_id == id))
                    .map(|w| w.has_icon)
                    .unwrap_or(false);
                edit_world_screen::buttons(gui_width, gui_height, &self.edit_world_name, has_icon).1
            }
            AppScreen::ConfirmDelete => {
                confirm_screen::layout(
                    gui_width,
                    gui_height,
                    1,
                    "selectWorld.deleteButton",
                    "gui.cancel",
                )
                .2
            }
            AppScreen::Options => options_screen::buttons(gui_width, gui_height, &self.options),
            AppScreen::Pause => pause_screen::buttons(gui_width, gui_height),
            AppScreen::KeyBinds => {
                let mut out = key_binds_list::layout(
                    gui_width,
                    gui_height,
                    self.options_scroll,
                    &self.options,
                    &|k| k.to_string(),
                )
                .buttons;
                out.extend(options_sub_screen::footer_row(
                    gui_width,
                    gui_height,
                    &[
                        ("key_reset_all", "controls.resetAll", true),
                        ("done", "gui.done", false),
                    ],
                ));
                out
            }
            AppScreen::LanguageSelect => {
                let mut search = Button::literal(
                    "language_search",
                    gui_width / 2 - 100,
                    18,
                    language_select_screen::SEARCH_WIDTH,
                    language_select_screen::SEARCH_HEIGHT,
                    self.language_search.clone(),
                );
                search.kind =
                    crate::net::minecraft::client::gui::components::button::ButtonKind::TextField;
                search.hint_key = Some("gui.language.search");
                let fy = gui_height - language_select_screen::FOOTER_HEIGHT + 33;
                vec![
                    search,
                    Button::new(
                        "open_font",
                        gui_width / 2 - 154,
                        fy,
                        150,
                        20,
                        "options.font",
                    ),
                    Button::new("done", gui_width / 2 + 4, fy, 150, 20, "gui.done"),
                ]
            }
            AppScreen::ResourcePacks => {
                let mut search = Button::literal(
                    "pack_search",
                    gui_width / 2 - 100,
                    30,
                    200,
                    15,
                    self.pack_search.clone(),
                );
                search.kind =
                    crate::net::minecraft::client::gui::components::button::ButtonKind::TextField;
                search.hint_key = Some("gui.packSelection.search");
                vec![
                    search,
                    Button::new(
                        "pack_open_folder",
                        gui_width / 2 - 154,
                        gui_height - 27,
                        150,
                        20,
                        "pack.openFolder",
                    )
                    .disabled(),
                    Button::new(
                        "done",
                        gui_width / 2 + 4,
                        gui_height - 27,
                        150,
                        20,
                        "gui.done",
                    ),
                ]
            }
            AppScreen::Telemetry => {
                let mut out = telemetry_info_screen::header_buttons(gui_width);
                out.extend(options_sub_screen::footer_row(
                    gui_width,
                    gui_height,
                    &[
                        (
                            "telemetry_view_data",
                            "telemetry_info.button.show_data",
                            true,
                        ),
                        ("done", "gui.done", false),
                    ],
                ));
                out
            }
            AppScreen::Credits => {
                let mut out = credits_and_attribution_screen::buttons(gui_width, gui_height);
                out.push(options_sub_screen::done_button(gui_width, gui_height));
                out
            }
            AppScreen::WorldOptions => {
                world_options_screen::layout(
                    gui_width,
                    gui_height,
                    self.options_scroll,
                    &self.world_options_wanted,
                    &self.world_options_initial,
                )
                .buttons
            }
            AppScreen::AccessibilityOptions => {
                let mut out = self
                    .options_list_layout(gui_width, gui_height)
                    .map(|l| l.buttons)
                    .unwrap_or_default();
                out.extend(options_sub_screen::footer_row(
                    gui_width,
                    gui_height,
                    &[
                        ("accessibility_link", "options.accessibility.link", true),
                        ("done", "gui.done", false),
                    ],
                ));
                out
            }
            AppScreen::SkinCustomization
            | AppScreen::SoundOptions
            | AppScreen::VideoSettings
            | AppScreen::Controls
            | AppScreen::MouseSettings
            | AppScreen::FontOptions
            | AppScreen::ChatOptions
            | AppScreen::OnlineOptions => {
                let mut out = self
                    .options_list_layout(gui_width, gui_height)
                    .map(|l| l.buttons)
                    .unwrap_or_default();
                out.push(options_sub_screen::done_button(gui_width, gui_height));
                out
            }
            AppScreen::Death => {
                death_screen::buttons(gui_width, gui_height, false, self.death_delay_ticker)
            }
            AppScreen::ConfirmDeathTitle => death_screen__title_confirm_screen::buttons(
                gui_width,
                gui_height,
                self.death_delay_ticker,
            ),
            AppScreen::Inventory | AppScreen::CreativeInventory => {
                inventory_touch_buttons(gui_width, gui_height)
            }
            AppScreen::Loading | AppScreen::Generating | AppScreen::InGame => Vec::new(),
        };
        // OG AbstractWidget.extractWidgetRenderState:
        // hovered = isMouseOver(mouseX, mouseY) every
        // frame; AbstractButton.isHighlighted =
        // isHoveredOrFocused picks the *_highlighted
        // sprite (white outline). Touch press counts as
        // hovered while held (pressed_button), and the
        // cursor position persists after release like
        // the OG mouse. This was never wired: hovered
        // stayed false, so no outline ever showed.
        for button in &mut out {
            button.widget.hovered = button.widget.is_mouse_over(self.cursor.0, self.cursor.1)
                || self.pressed_button == Some((button.id, button.action_arg));
        }
        out
    }

    pub fn resolved_seed(&self, random_seed: i64) -> i64 {
        WorldOptions::parse_seed(&self.seed_text).unwrap_or(random_seed)
    }

    fn play_selected(&mut self) {
        let Some(world) = self.selected_summary().cloned() else {
            return;
        };
        if world.corrupted {
            self.status = format!("{} is corrupted and cannot be loaded", world.level_name);
        } else if world.primary_action_active() {
            self.status = format!("loading {}...", world.level_name);
            self.pending = Some(PendingAction::LoadWorld { id: world.level_id });
            self.set_screen(AppScreen::Generating);
        }
    }

    /// Row tap (touch adaptation of OG entry mouseClicked):
    /// selects; icon tap or double-tap joins (joinWorld).
    pub fn on_world_row_tap(
        &mut self,
        position: usize,
        gui_width: i32,
        gui_height: i32,
        x: f64,
        y: f64,
        now_ms: u64,
    ) {
        if self.screen != AppScreen::SelectWorld {
            return;
        }
        let indices = self.filtered_world_indices();
        let Some(&index) = indices.get(position) else {
            return;
        };
        let world = self.saved_worlds[index].clone();
        self.selected_world_id = Some(world.level_id.clone());
        let icon = world_selection_list::mouse_over_icon(
            gui_width,
            gui_height,
            self.list_scroll,
            position,
            x,
            y,
        );
        let double = matches!(
            &self.last_row_tap,
            Some((id, at)) if *id == world.level_id && now_ms.saturating_sub(*at) <= DOUBLE_TAP_MS
        );
        self.last_row_tap = Some((world.level_id, now_ms));
        if icon || double {
            self.play_selected();
        }
    }

    /// Scroll the world list by a gui-unit delta (drag).
    pub fn scroll_world_list(&mut self, delta: f64, gui_height: i32) {
        let count = self.filtered_world_indices().len();
        self.list_scroll =
            world_selection_list::clamp_scroll(self.list_scroll + delta, count, gui_height);
    }

    pub fn on_button(&mut self, id: &str, random_seed: i64) {
        self.on_button_arg(id, "", random_seed);
    }

    pub fn on_button_arg(&mut self, id: &str, arg: &str, random_seed: i64) {
        // G2 options-tree generic handling.
        if self.screen == AppScreen::Title && id == "language" {
            self.open_options_screen(AppScreen::LanguageSelect);
            return;
        }
        if self.screen == AppScreen::Title && id == "accessibility" {
            self.open_options_screen(AppScreen::AccessibilityOptions);
            return;
        }
        if self.screen == AppScreen::Pause && id == "world_options" {
            self.world_options_wanted = self.world_options_initial;
            self.open_options_screen(AppScreen::WorldOptions);
            return;
        }
        if self.screen.is_options_screen() {
            match id {
                "done" => {
                    if self.screen == AppScreen::WorldOptions {
                        // Cancel discards wanted changes.
                        self.world_options_wanted = self.world_options_initial;
                    }
                    self.close_options_screen();
                    return;
                }
                "option" => {
                    if let Some(d) = crate::net::minecraft::client::options::option_def(arg) {
                        if d.enabled && !d.kind.is_slider() {
                            self.options.cycle(arg);
                            self.pending = Some(PendingAction::SaveOptions);
                        }
                    }
                    return;
                }
                "model_part" => {
                    if let Some(i) = crate::net::minecraft::client::options::MODEL_PARTS
                        .iter()
                        .position(|(part, _)| *part == arg)
                    {
                        self.options.model_parts[i] = !self.options.model_parts[i];
                        self.pending = Some(PendingAction::SaveOptions);
                    }
                    return;
                }
                "open_skin" => return self.open_options_screen(AppScreen::SkinCustomization),
                "open_sounds" => return self.open_options_screen(AppScreen::SoundOptions),
                "open_video" => return self.open_options_screen(AppScreen::VideoSettings),
                "open_controls" => return self.open_options_screen(AppScreen::Controls),
                "open_language" => return self.open_options_screen(AppScreen::LanguageSelect),
                "open_chat" => return self.open_options_screen(AppScreen::ChatOptions),
                "open_packs" => return self.open_options_screen(AppScreen::ResourcePacks),
                "open_accessibility" => {
                    return self.open_options_screen(AppScreen::AccessibilityOptions)
                }
                "open_telemetry" => return self.open_options_screen(AppScreen::Telemetry),
                "open_credits" => return self.open_options_screen(AppScreen::Credits),
                "open_online" => return self.open_options_screen(AppScreen::OnlineOptions),
                "open_mouse" => return self.open_options_screen(AppScreen::MouseSettings),
                "open_keybinds" => return self.open_options_screen(AppScreen::KeyBinds),
                "open_font" => return self.open_options_screen(AppScreen::FontOptions),
                "language_search" => {
                    self.pending = Some(PendingAction::TextInput("language_search"));
                    return;
                }
                "pack_search" => {
                    self.pending = Some(PendingAction::TextInput("pack_search"));
                    return;
                }
                "world_default_gamemode" => {
                    use crate::net::minecraft::world::level::game_type::GameType;
                    let id = self.world_options_wanted.game_type.get_id();
                    self.world_options_wanted.game_type = GameType::by_id((id + 1) % 4);
                    return;
                }
                "world_personal_gamemode" => {
                    use crate::net::minecraft::world::level::game_type::GameType;
                    let id = self.world_options_wanted.personal_game_type.get_id();
                    self.world_options_wanted.personal_game_type = GameType::by_id((id + 1) % 4);
                    return;
                }
                "world_allow_commands" => {
                    self.world_options_wanted.allow_commands =
                        !self.world_options_wanted.allow_commands;
                    return;
                }
                "world_difficulty" => {
                    if !self.world_options_wanted.difficulty_locked {
                        self.world_options_wanted.difficulty =
                            self.world_options_wanted.difficulty.next();
                    }
                    return;
                }
                "world_difficulty_lock" => {
                    self.world_options_wanted.difficulty_locked =
                        !self.world_options_wanted.difficulty_locked;
                    return;
                }
                "world_apply" => {
                    if self.world_options_wanted != self.world_options_initial {
                        let wanted = self.world_options_wanted;
                        self.pending = Some(PendingAction::ApplyWorldOptions {
                            game_type: wanted.game_type.get_id(),
                            personal_game_type: wanted.personal_game_type.get_id(),
                            difficulty: wanted.difficulty.get_serialized_name().to_string(),
                            difficulty_locked: wanted.difficulty_locked,
                            allow_commands: wanted.allow_commands,
                        });
                        self.world_options_initial = wanted;
                        self.close_options_screen();
                    }
                    return;
                }
                // Legacy C8 option ids (host tests).
                "fov" => {
                    self.options.cycle_fov();
                    self.pending = Some(PendingAction::SaveOptions);
                    return;
                }
                "sensitivity" => {
                    self.options.cycle_sensitivity();
                    self.pending = Some(PendingAction::SaveOptions);
                    return;
                }
                "gui_scale" => {
                    self.options.cycle_gui_scale();
                    self.pending = Some(PendingAction::SaveOptions);
                    return;
                }
                _ => {}
            }
        }
        match (self.screen, id) {
            (AppScreen::Title, "singleplayer") => {
                if self.saved_worlds_loaded && self.saved_worlds.is_empty() {
                    // OG: empty list -> CreateWorld fresh.
                    self.open_create(AppScreen::Title);
                } else {
                    self.set_screen(AppScreen::SelectWorld);
                }
            }
            (AppScreen::Title, "options") => {
                self.options_return = AppScreen::Title;
                self.set_screen(AppScreen::Options);
            }
            (AppScreen::Title, "quit") => self.pending = Some(PendingAction::Quit),
            // Present-but-disabled title buttons never
            // activate (also non-hit-testable via contains).
            (AppScreen::Title, "multiplayer" | "realms" | "friends") => {}
            (AppScreen::SelectWorld, "search") => {
                self.pending = Some(PendingAction::TextInput("search"))
            }
            (AppScreen::SelectWorld, "play_world") => self.play_selected(),
            (AppScreen::SelectWorld, "create_world") => self.open_create(AppScreen::SelectWorld),
            (AppScreen::SelectWorld, "edit_world") => {
                if let Some(world) = self.selected_summary().cloned() {
                    if world.can_edit() {
                        self.edit_world_id = Some(world.level_id);
                        self.edit_world_name = world.level_name;
                        self.set_screen(AppScreen::EditWorld);
                    }
                }
            }
            (AppScreen::SelectWorld, "delete_world") => {
                if let Some(world) = self.selected_summary().cloned() {
                    if world.can_delete() {
                        self.delete_world = Some(world);
                        self.set_screen(AppScreen::ConfirmDelete);
                    }
                }
            }
            // Re-Create present-but-disabled in G1.
            (AppScreen::SelectWorld, "recreate_world") => {}
            (AppScreen::SelectWorld, "back") => self.set_screen(AppScreen::Title),
            (AppScreen::ConfirmDelete, "confirm_yes") => {
                if let Some(world) = self.delete_world.clone() {
                    self.pending = Some(PendingAction::DeleteWorld { id: world.level_id });
                }
            }
            (AppScreen::ConfirmDelete, "confirm_no") => {
                self.delete_world = None;
                self.set_screen(AppScreen::SelectWorld);
            }
            (AppScreen::EditWorld, "edit_world_name") => {
                self.pending = Some(PendingAction::TextInput("edit_name"))
            }
            (AppScreen::EditWorld, "save_world_name") => {
                if !self.edit_world_name.trim().is_empty() {
                    if let Some(id) = self.edit_world_id.clone() {
                        self.pending = Some(PendingAction::RenameWorld {
                            id,
                            name: self.edit_world_name.clone(),
                        });
                    }
                }
            }
            (AppScreen::EditWorld, "back") => {
                self.edit_world_id = None;
                self.set_screen(AppScreen::SelectWorld);
            }
            // EditWorld present-but-disabled buttons.
            (
                AppScreen::EditWorld,
                "reset_icon"
                | "open_folder"
                | "make_backup"
                | "open_backups_folder"
                | "optimize_world",
            ) => {}
            (AppScreen::CreateWorld, "tab_game") => self.create_tab = CreateTab::Game,
            (AppScreen::CreateWorld, "tab_world") => self.create_tab = CreateTab::World,
            (AppScreen::CreateWorld, "tab_more") => self.create_tab = CreateTab::More,
            (AppScreen::CreateWorld, "edit_name") => {
                self.pending = Some(PendingAction::TextInput("name"))
            }
            (AppScreen::CreateWorld, "edit_seed") => {
                self.pending = Some(PendingAction::TextInput("seed"))
            }
            (AppScreen::CreateWorld, "game_mode") => {
                self.create_state.name = self.world_name.clone();
                self.create_state.seed = self.seed_text.clone();
                self.create_state.cycle_game_mode();
            }
            (AppScreen::CreateWorld, "difficulty") => {
                self.create_state.cycle_difficulty();
            }
            (AppScreen::CreateWorld, "allow_commands") => {
                let next = !self.effective_create_state().effective_allow_commands();
                self.create_state.allow_commands = Some(next);
            }
            // Present-but-disabled create controls.
            (
                AppScreen::CreateWorld,
                "world_type"
                | "customize_type"
                | "generate_structures"
                | "bonus_chest"
                | "game_rules"
                | "experiments"
                | "data_packs",
            ) => {}
            (AppScreen::CreateWorld, "create") => {
                let state = self.effective_create_state();
                let seed = self.resolved_seed(random_seed);
                self.pending = Some(PendingAction::CreateWorld {
                    // OG createLevelSettings trims the name.
                    name: state.name.trim().to_string(),
                    seed,
                    game_type: state.game_mode.game_type().get_id(),
                    difficulty: state
                        .effective_difficulty()
                        .get_serialized_name()
                        .to_string(),
                    allow_commands: state.effective_allow_commands(),
                    generate_structures: state.effective_generate_structures(),
                    bonus_chest: state.effective_bonus_chest(),
                });
                self.set_screen(AppScreen::Generating);
            }
            (AppScreen::CreateWorld, "back") => {
                let back = self.create_return;
                self.set_screen(back);
            }
            (AppScreen::Pause, "return_to_game") => self.set_screen(AppScreen::InGame),
            (AppScreen::Pause, "options") => {
                self.options_return = AppScreen::Pause;
                self.set_screen(AppScreen::Options);
            }
            (AppScreen::Pause, "quit_to_title") => {
                self.status = "saving world...".to_string();
                self.pending = Some(PendingAction::SaveAndQuit);
            }
            (AppScreen::Death, "death_respawn") => {
                if self.death_delay_ticker >= death_screen::BUTTON_DELAY_TICKS {
                    self.pending = Some(PendingAction::Respawn);
                }
            }
            (AppScreen::Death, "death_title") => {
                if self.death_delay_ticker >= death_screen::BUTTON_DELAY_TICKS {
                    // OG TitleConfirmScreen + setDelay(20).
                    self.death_delay_ticker = 0;
                    self.set_screen(AppScreen::ConfirmDeathTitle);
                }
            }
            (AppScreen::ConfirmDeathTitle, "confirm_yes") => {
                if self.death_delay_ticker >= death_screen::BUTTON_DELAY_TICKS {
                    self.status = "saving world...".to_string();
                    self.pending = Some(PendingAction::SaveAndQuit);
                }
            }
            (AppScreen::ConfirmDeathTitle, "confirm_no") => {
                if self.death_delay_ticker >= death_screen::BUTTON_DELAY_TICKS {
                    // OG callback false: respawn + setScreen(null).
                    self.pending = Some(PendingAction::Respawn);
                }
            }
            // Legacy entry-interact alias (double-click /
            // icon join): select saved_worlds[index], play.
            (AppScreen::SelectWorld, id) if id.starts_with("load_world_") => {
                if let Ok(index) = id["load_world_".len()..].parse::<usize>() {
                    if let Some(world) = self.saved_worlds.get(index).cloned() {
                        self.selected_world_id = Some(world.level_id);
                        self.play_selected();
                    }
                }
            }
            _ => {}
        }
    }

    /// Apply a slider fraction to its option (OG
    /// OptionInstanceSliderButton.applyValue; delayed
    /// 600 ms apply for render/simulation distance and
    /// biome blend is folded into apply-on-drag, stated).
    pub fn apply_slider(&mut self, id: &str, arg: &str, fraction: f64) {
        match id {
            "option" => self.options.set_slider_fraction(arg, fraction),
            "sound_volume" => {
                if let Some(i) = crate::net::minecraft::client::options::SOUND_SOURCES
                    .iter()
                    .position(|(name, _)| *name == arg)
                {
                    self.options.set_sound_volume(i, fraction);
                }
            }
            _ => {}
        }
    }

    /// Menu touch handling (Android MotionEvent actions:
    /// 0 down, 2 move, 1 up, 3 cancel; 5 pointer-down is a
    /// down). Buttons activate on release over the same
    /// widget (OG mouse click); world-list drags scroll,
    /// taps select / double-tap-or-icon joins. Coordinates
    /// are gui units. Returns true when consumed.
    #[allow(clippy::too_many_arguments)]
    pub fn on_menu_touch(
        &mut self,
        action: i32,
        gui_width: i32,
        gui_height: i32,
        x: f64,
        y: f64,
        now_ms: u64,
        random_seed: i64,
    ) -> bool {
        self.cursor = (x, y);
        if self.screen == AppScreen::Inventory {
            return self.on_inventory_touch(action, gui_width, gui_height, x, y, now_ms);
        }
        if self.screen == AppScreen::CreativeInventory {
            return self.on_creative_touch(action, gui_width, gui_height, x, y, now_ms);
        }
        match action {
            0 | 5 => {
                let hit = self
                    .buttons(gui_width, gui_height)
                    .into_iter()
                    .find(|b| b.contains(x, y));
                // G12 AbstractWidget.mouseClicked:
                // playDownSound on press when active.
                if hit.as_ref().map(|b| b.widget.active).unwrap_or(false) {
                    self.ui_clicks += 1;
                }
                let hit_id = hit.as_ref().map(|b| b.id);
                let hit_arg = hit.as_ref().map(|b| b.action_arg).unwrap_or("");
                self.pressed_button = hit_id.map(|id| (id, hit_arg));
                let slider = hit.as_ref().and_then(|b| {
                    if b.is_slider() {
                        Some((b.id, b.action_arg, b.widget.x, b.widget.width))
                    } else {
                        None
                    }
                });
                if let Some((id, arg, bx, bw)) = slider {
                    // OG AbstractSliderButton.onClick sets
                    // the value from the mouse immediately.
                    let fraction = abstract_slider_button::value_from_mouse(x, bx, bw);
                    self.apply_slider(id, arg, fraction);
                }
                let in_options_list = self.screen.is_options_screen()
                    && self.options_scroll_bounds(gui_height).is_some()
                    && y >= 33.0
                    && y < (gui_height - 33) as f64;
                let (row_position, in_list, on_scrollbar) = if self.screen == AppScreen::SelectWorld
                {
                    let count = self.filtered_world_indices().len();
                    let row = world_selection_list::entry_at(
                        gui_width,
                        gui_height,
                        self.list_scroll,
                        count,
                        x,
                        y,
                    );
                    let (_, list_y, _, list_height) =
                        world_selection_list::list_rect(gui_width, gui_height);
                    let in_list = y >= list_y as f64 && y < (list_y + list_height) as f64;
                    let bar_x = crate::net::minecraft::client::gui::components::abstract_selection_list::scroll_bar_x(
                            world_selection_list::row_left(gui_width)
                                + world_selection_list::ROW_WIDTH,
                        );
                    let on_scrollbar = in_list && x >= bar_x as f64 && x <= (bar_x + 6) as f64;
                    (row, in_list, on_scrollbar)
                } else {
                    (None, false, false)
                };
                self.touch = Some(TouchState {
                    start_x: x,
                    start_y: y,
                    last_y: y,
                    hit_id,
                    hit_arg,
                    slider,
                    in_options_list,
                    row_position,
                    in_list,
                    on_scrollbar,
                    dragged: false,
                });
                true
            }
            2 => {
                // Slider drag (OG onDrag).
                let slider = self.touch.as_ref().and_then(|t| t.slider);
                if let Some((id, arg, bx, bw)) = slider {
                    let fraction = abstract_slider_button::value_from_mouse(x, bx, bw);
                    self.apply_slider(id, arg, fraction);
                    if let Some(touch) = self.touch.as_mut() {
                        touch.last_y = y;
                        touch.dragged = true;
                    }
                    return true;
                }
                // Options list drag-scroll (content follows
                // the finger; platform adaptation).
                let in_options = self
                    .touch
                    .as_ref()
                    .map(|t| t.in_options_list)
                    .unwrap_or(false);
                if in_options {
                    if let Some(touch) = self.touch.as_mut() {
                        let dy = y - touch.last_y;
                        if (y - touch.start_y).abs() > DRAG_THRESHOLD {
                            touch.dragged = true;
                        }
                        touch.last_y = y;
                        if touch.dragged {
                            if let Some((content, list_h)) = self.options_scroll_bounds(gui_height)
                            {
                                let max = (content - list_h).max(0) as f64;
                                self.options_scroll = (self.options_scroll - dy).clamp(0.0, max);
                            }
                        }
                    }
                    return true;
                }
                let Some(touch) = self.touch.as_mut() else {
                    return false;
                };
                if touch.in_list && self.screen == AppScreen::SelectWorld {
                    let dy = y - touch.last_y;
                    if (y - touch.start_y).abs() > DRAG_THRESHOLD
                        || (x - touch.start_x).abs() > DRAG_THRESHOLD
                    {
                        touch.dragged = true;
                    }
                    if touch.dragged {
                        if touch.on_scrollbar {
                            // Scrollbar drag: map finger travel
                            // over the list height to scroll.
                            let (_, _, _, list_height) =
                                world_selection_list::list_rect(gui_width, gui_height);
                            let count = self.filtered_world_indices().len();
                            let max = world_selection_list::max_scroll(count, gui_height);
                            if list_height > 0 && max > 0 {
                                self.list_scroll = world_selection_list::clamp_scroll(
                                    self.list_scroll + dy * max as f64 / list_height as f64,
                                    count,
                                    gui_height,
                                );
                            }
                        } else {
                            // Content follows the finger.
                            self.scroll_world_list(-dy, gui_height);
                        }
                    }
                }
                if let Some(touch) = self.touch.as_mut() {
                    touch.last_y = y;
                }
                true
            }
            1 => {
                self.pressed_button = None;
                let Some(touch) = self.touch.take() else {
                    return false;
                };
                if touch.slider.is_some() {
                    // OG onRelease + removed() save.
                    self.pending = Some(PendingAction::SaveOptions);
                    return true;
                }
                if touch.dragged {
                    return true;
                }
                if let Some(id) = touch.hit_id {
                    let still = self
                        .buttons(gui_width, gui_height)
                        .into_iter()
                        .any(|b| b.id == id && b.action_arg == touch.hit_arg && b.contains(x, y));
                    if still {
                        self.on_button_arg(id, touch.hit_arg, random_seed);
                    }
                    return true;
                }
                if let Some(position) = touch.row_position {
                    self.on_world_row_tap(position, gui_width, gui_height, x, y, now_ms);
                    return true;
                }
                true
            }
            3 => {
                self.touch = None;
                self.pressed_button = None;
                true
            }
            _ => false,
        }
    }

    pub fn on_world_ready(&mut self) {
        if self.screen == AppScreen::Generating {
            self.set_screen(AppScreen::InGame);
        }
    }
    pub fn on_world_failed(&mut self, error: String) {
        self.status = error;
        self.set_screen(AppScreen::CreateWorld);
    }
    pub fn on_load_failed(&mut self, error: String) {
        self.status = error;
        self.set_screen(AppScreen::SelectWorld);
    }
    pub fn on_save_and_quit(&mut self) {
        self.status = "world saved".to_string();
        self.set_screen(AppScreen::Title);
    }
    pub fn on_save_failed(&mut self, error: String) {
        self.status = format!("save failed: {error}");
        if self.screen != AppScreen::InGame {
            self.set_screen(AppScreen::Pause);
        }
    }
    /// Platform deleted the confirmed world and refreshed
    /// the list (set_saved_worlds may already have opened
    /// CreateWorld for the OG empty-list case).
    pub fn on_world_deleted(&mut self) {
        let name = self
            .delete_world
            .take()
            .map(|w| w.level_name)
            .unwrap_or_default();
        self.selected_world_id = None;
        self.status = format!("deleted {name}");
        if self.screen == AppScreen::ConfirmDelete {
            self.set_screen(AppScreen::SelectWorld);
            if self.saved_worlds_loaded && self.saved_worlds.is_empty() {
                self.open_create(AppScreen::Title);
            }
        }
    }
    pub fn on_world_delete_failed(&mut self, error: String) {
        self.status = format!("delete failed: {error}");
        self.delete_world = None;
        self.set_screen(AppScreen::SelectWorld);
    }
    pub fn on_world_renamed(&mut self) {
        self.status = "world renamed".to_string();
        self.edit_world_id = None;
        self.set_screen(AppScreen::SelectWorld);
    }
    pub fn on_world_rename_failed(&mut self, error: String) {
        // Stay in EditWorld with the typed name intact.
        self.status = format!("rename failed: {error}");
    }
    /// G3: player died; open DeathScreen with the OG
    /// constructor snapshot (cause, hardcore false, score).
    pub fn on_player_death(&mut self, score: i32, cause_key: Option<&'static str>) {
        self.death_score = score;
        self.death_cause_key = cause_key;
        self.death_delay_ticker = 0;
        self.set_screen(AppScreen::Death);
    }
    /// G3 DeathScreen.tick: delayTicker++, buttons active
    /// at 20. Confirm delay shares the ticker (setDelay).
    pub fn tick_death(&mut self) {
        if matches!(self.screen, AppScreen::Death | AppScreen::ConfirmDeathTitle) {
            self.death_delay_ticker += 1;
        }
    }
    pub fn on_respawned(&mut self) {
        self.death_cause_key = None;
        self.death_delay_ticker = 0;
        self.set_screen(AppScreen::InGame);
    }
    pub fn on_autosaved(&mut self) {
        self.last_autosave_tick = self.game_ticks;
    }
    pub fn maybe_queue_autosave(&mut self) -> bool {
        if self.screen == AppScreen::InGame
            && self.pending.is_none()
            && self.game_ticks.saturating_sub(self.last_autosave_tick) >= AUTOSAVE_INTERVAL_TICKS
        {
            self.pending = Some(PendingAction::Autosave);
            true
        } else {
            false
        }
    }

    pub fn on_text_input(&mut self, kind: &str, text: String) {
        match kind {
            "name" => {
                // OG EditBox accepts blank; folder/name
                // fallbacks apply at create.
                self.world_name = text.clone();
                self.create_state.name = text;
            }
            "seed" => {
                self.seed_text = text.clone();
                self.create_state.seed = text;
            }
            "search" => {
                self.search_text = text;
                // OG fillLevels preserves selection by id
                // when still visible, else clears it.
                if let Some(id) = self.selected_world_id.clone() {
                    let visible = self
                        .filtered_world_indices()
                        .iter()
                        .any(|&i| self.saved_worlds[i].level_id == id);
                    if !visible {
                        self.selected_world_id = None;
                    }
                }
                self.list_scroll = self.list_scroll.max(0.0);
            }
            "edit_name" => self.edit_world_name = text,
            "language_search" => {
                self.language_search = text;
                self.options_scroll = 0.0;
            }
            "pack_search" => {
                self.pack_search = text;
                self.options_scroll = 0.0;
            }
            "creative_search" => {
                // OG EditBox maxLength 50; responder
                // refreshes search results + scroll 0.
                self.creative_search = text.chars().take(50).collect();
                self.creative_scroll = 0.0;
            }
            _ => {}
        }
    }

    /// Android Back / Esc. ConfirmScreen Escape = cancel
    /// (callback false); EditWorld close returns to select;
    /// CreateWorld cancel returns to its opener (title for
    /// the OG empty-list case, select otherwise).
    pub fn on_back(&mut self) -> bool {
        match self.screen {
            AppScreen::InGame => {
                self.set_screen(AppScreen::Pause);
                true
            }
            AppScreen::Pause => {
                self.set_screen(AppScreen::InGame);
                true
            }
            AppScreen::Inventory | AppScreen::CreativeInventory => {
                self.close_inventory();
                true
            }
            AppScreen::Options
            | AppScreen::SkinCustomization
            | AppScreen::SoundOptions
            | AppScreen::VideoSettings
            | AppScreen::Controls
            | AppScreen::KeyBinds
            | AppScreen::MouseSettings
            | AppScreen::LanguageSelect
            | AppScreen::FontOptions
            | AppScreen::ChatOptions
            | AppScreen::AccessibilityOptions
            | AppScreen::OnlineOptions
            | AppScreen::ResourcePacks
            | AppScreen::Telemetry
            | AppScreen::Credits
            | AppScreen::WorldOptions => {
                if self.screen == AppScreen::WorldOptions {
                    self.world_options_wanted = self.world_options_initial;
                }
                self.close_options_screen();
                true
            }
            AppScreen::CreateWorld => {
                let back = self.create_return;
                self.set_screen(back);
                true
            }
            AppScreen::EditWorld => {
                self.edit_world_id = None;
                self.set_screen(AppScreen::SelectWorld);
                true
            }
            AppScreen::ConfirmDelete => {
                self.delete_world = None;
                self.set_screen(AppScreen::SelectWorld);
                true
            }
            AppScreen::SelectWorld => {
                self.set_screen(AppScreen::Title);
                true
            }
            // DeathScreen.shouldCloseOnEsc false: Back does
            // nothing. Confirm escape = callback false =
            // respawn (OG ConfirmScreen).
            AppScreen::Death => true,
            AppScreen::ConfirmDeathTitle => {
                self.pending = Some(PendingAction::Respawn);
                true
            }
            AppScreen::Generating => true,
            AppScreen::Loading | AppScreen::Title => false,
        }
    }

    /// G4/G5: open inventory (INV touch / E key). OG:
    /// hasInfiniteMaterials (creative) opens
    /// CreativeModeInventoryScreen, else InventoryScreen.
    pub fn open_inventory(&mut self) {
        if self.screen == AppScreen::InGame {
            self.inventory_hover_slot = None;
            self.inventory_tooltip_slot = None;
            self.inventory_quick_move_armed = false;
            self.creative_hover = None;
            self.creative_tooltip = None;
            self.creative_tab_tooltip = None;
            if self.player_game_type.is_creative() {
                self.set_screen(AppScreen::CreativeInventory);
            } else {
                self.set_screen(AppScreen::Inventory);
            }
        }
    }

    /// G4: close inventory; platform runs removed()
    /// place-back-or-drop (inventory_close_pending).
    pub fn close_inventory(&mut self) {
        if matches!(
            self.screen,
            AppScreen::Inventory | AppScreen::CreativeInventory
        ) {
            self.inventory_close_pending = true;
            self.inv_touch = None;
            self.creative_touch = None;
            self.set_screen(AppScreen::InGame);
        }
    }

    /// G5 select creative tab (OG showTab: search box
    /// cleared + hidden unless SEARCH, scroll reset).
    pub fn select_creative_tab(&mut self, tab_index: usize) {
        if tab_index < creative_mode_tabs::TABS.len() {
            self.creative_tab = tab_index;
            self.creative_search.clear();
            self.creative_scroll = 0.0;
            self.creative_hover = None;
            self.creative_tooltip = None;
        }
    }

    pub fn take_creative_clicks(&mut self) -> Vec<CreativeClick> {
        std::mem::take(&mut self.creative_clicks)
    }

    fn queue_creative_click(
        &mut self,
        slot: Option<CreativeSlot>,
        button: i32,
        input: ContainerInput,
        outside: bool,
    ) {
        self.creative_clicks.push(CreativeClick {
            slot,
            button,
            input,
            outside,
        });
    }

    /// Current picker menu (items for tab + search).
    pub fn creative_picker(&self) -> ItemPickerMenu {
        ItemPickerMenu {
            items: creative_mode_inventory_screen::items_for_tab(
                self.creative_tab,
                &self.creative_search,
            ),
        }
    }

    fn creative_tab_at(&self, gui_width: i32, gui_height: i32, x: f64, y: f64) -> Option<usize> {
        let layout = creative_mode_inventory_screen::layout(gui_width, gui_height);
        (0..creative_mode_tabs::TABS.len()).find(|i| {
            let (tx, ty, tw, th) = creative_mode_inventory_screen::tab_rect(&layout, *i);
            x >= tx as f64 && x < (tx + tw) as f64 && y >= ty as f64 && y < (ty + th) as f64
        })
    }

    fn creative_slot_at(
        &self,
        gui_width: i32,
        gui_height: i32,
        x: f64,
        y: f64,
    ) -> Option<CreativeSlot> {
        let layout = creative_mode_inventory_screen::layout(gui_width, gui_height);
        creative_mode_inventory_screen::slots_for_tab(self.creative_tab)
            .into_iter()
            .find(|slot| {
                let (sx, sy) = creative_mode_inventory_screen::slot_pos(*slot);
                layout.is_hovering(sx, sy, 16, 16, x, y)
            })
    }

    /// G5 creative touch (platform adaptation of OG
    /// mouse, same gestures as G4): tap tab = select
    /// (long-press = tab tooltip), tap search box =
    /// keyboard dialog, scrollbar drag = scroll, tap
    /// slot = primary, long-press = secondary + tooltip,
    /// drag slot->slot = pickup then place, double-tap
    /// = pickup-all, MOVE + tap = quick-move, DROP =
    /// throw one / destroy carried, tap outside panel
    /// and tabs = drop carried all (long-press one).
    pub fn on_creative_touch(
        &mut self,
        action: i32,
        gui_width: i32,
        gui_height: i32,
        x: f64,
        y: f64,
        now_ms: u64,
    ) -> bool {
        let layout = creative_mode_inventory_screen::layout(gui_width, gui_height);
        match action {
            0 | 5 => {
                let button_id = inventory_touch_buttons(gui_width, gui_height)
                    .into_iter()
                    .find(|b| b.contains(x, y))
                    .map(|b| b.id);
                let tab = self.creative_tab_at(gui_width, gui_height, x, y);
                let slot = if tab.is_none() {
                    self.creative_slot_at(gui_width, gui_height, x, y)
                } else {
                    None
                };
                self.creative_hover = slot;
                if slot.is_some() {
                    self.creative_tooltip = slot;
                    self.creative_tab_tooltip = None;
                }
                if tab.is_some() {
                    self.creative_tab_tooltip = tab;
                    // G12 creative tab widget click sound.
                    self.ui_clicks += 1;
                }
                if button_id.is_some() {
                    self.ui_clicks += 1;
                }
                let (sx, sy, sw, sh) = creative_mode_inventory_screen::search_box_rect(&layout);
                let on_search_box = creative_mode_tabs::TABS[self.creative_tab].tab_type
                    == CreativeTabType::Search
                    && x >= sx as f64
                    && x < (sx + sw) as f64
                    && y >= sy as f64
                    && y < (sy + sh + 4) as f64;
                let on_scrollbar = creative_mode_tabs::TABS[self.creative_tab].can_scroll()
                    && creative_mode_inventory_screen::inside_scrollbar(&layout, x, y);
                self.creative_touch = Some(CreativeTouch {
                    start_x: x,
                    start_y: y,
                    start_ms: now_ms,
                    slot,
                    tab,
                    button_id,
                    on_search_box,
                    on_scrollbar,
                    dragged: false,
                });
                true
            }
            2 => {
                let slot = self.creative_slot_at(gui_width, gui_height, x, y);
                self.creative_hover = slot;
                if slot.is_some() {
                    self.creative_tooltip = slot;
                }
                let mut scroll_to = None;
                if let Some(touch) = self.creative_touch.as_mut() {
                    if (x - touch.start_x).abs() > DRAG_THRESHOLD
                        || (y - touch.start_y).abs() > DRAG_THRESHOLD
                    {
                        touch.dragged = true;
                    }
                    if touch.on_scrollbar && self.creative_picker().can_scroll() {
                        scroll_to = Some(creative_mode_inventory_screen::scroll_offs_from_drag(
                            &layout, y,
                        ));
                    }
                }
                if let Some(scroll) = scroll_to {
                    self.creative_scroll = scroll;
                }
                true
            }
            1 => {
                let Some(touch) = self.creative_touch.take() else {
                    return true;
                };
                let long_press = now_ms.saturating_sub(touch.start_ms) >= LONG_PRESS_MS;
                if let Some(id) = touch.button_id {
                    let still = inventory_touch_buttons(gui_width, gui_height)
                        .into_iter()
                        .any(|b| b.id == id && b.contains(x, y));
                    if still {
                        match id {
                            "inv_quick_move" => {
                                self.inventory_quick_move_armed = !self.inventory_quick_move_armed;
                            }
                            "inv_drop" => {
                                if !self.inventory_menu.get_carried().is_empty() {
                                    self.queue_creative_click(
                                        None,
                                        1,
                                        ContainerInput::Pickup,
                                        true,
                                    );
                                } else if let Some(slot) = self.creative_tooltip {
                                    self.queue_creative_click(
                                        Some(slot),
                                        0,
                                        ContainerInput::Throw,
                                        false,
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                    return true;
                }
                if touch.on_scrollbar {
                    if self.creative_picker().can_scroll() {
                        self.creative_scroll =
                            creative_mode_inventory_screen::scroll_offs_from_drag(&layout, y);
                    }
                    return true;
                }
                if let Some(tab) = touch.tab {
                    if self.creative_tab_at(gui_width, gui_height, x, y) == Some(tab) && !long_press
                    {
                        self.select_creative_tab(tab);
                        self.creative_tab_tooltip = Some(tab);
                    }
                    return true;
                }
                if touch.on_search_box && !touch.dragged {
                    self.pending = Some(PendingAction::TextInput("creative_search"));
                    return true;
                }
                let end_slot = self.creative_slot_at(gui_width, gui_height, x, y);
                if touch.slot.is_none() && end_slot.is_none() {
                    let outside = layout.has_clicked_outside(x, y)
                        && self.creative_tab_at(gui_width, gui_height, x, y).is_none();
                    if outside && !self.inventory_menu.get_carried().is_empty() {
                        self.queue_creative_click(
                            None,
                            if long_press { 1 } else { 0 },
                            ContainerInput::Pickup,
                            true,
                        );
                    }
                    return true;
                }
                if touch.dragged {
                    if let (Some(from), Some(to)) = (touch.slot, end_slot) {
                        if from != to {
                            if self.inventory_menu.get_carried().is_empty() {
                                self.queue_creative_click(
                                    Some(from),
                                    0,
                                    ContainerInput::Pickup,
                                    false,
                                );
                            }
                            self.queue_creative_click(Some(to), 0, ContainerInput::Pickup, false);
                            self.creative_tooltip = Some(to);
                        }
                    }
                    return true;
                }
                let Some(slot) = end_slot.or(touch.slot) else {
                    return true;
                };
                self.creative_tooltip = Some(slot);
                if self.inventory_quick_move_armed {
                    self.inventory_quick_move_armed = false;
                    self.queue_creative_click(Some(slot), 0, ContainerInput::QuickMove, false);
                    return true;
                }
                let double = matches!(
                    self.last_creative_tap,
                    Some((s, at)) if s == slot && now_ms.saturating_sub(at) <= DOUBLE_TAP_MS
                );
                self.last_creative_tap = Some((slot, now_ms));
                if double && !self.inventory_menu.get_carried().is_empty() && !long_press {
                    self.queue_creative_click(Some(slot), 0, ContainerInput::PickupAll, false);
                } else {
                    self.queue_creative_click(
                        Some(slot),
                        if long_press { 1 } else { 0 },
                        ContainerInput::Pickup,
                        false,
                    );
                }
                true
            }
            3 => {
                self.creative_touch = None;
                true
            }
            _ => false,
        }
    }

    pub fn take_inventory_clicks(&mut self) -> Vec<(i32, i32, ContainerInput)> {
        std::mem::take(&mut self.inventory_clicks)
    }

    fn queue_click(&mut self, slot: i32, button: i32, input: ContainerInput) {
        self.inventory_clicks.push((slot, button, input));
    }

    /// Menu slot under a gui-unit point, if any.
    pub fn inventory_slot_at(
        &self,
        gui_width: i32,
        gui_height: i32,
        x: f64,
        y: f64,
    ) -> Option<usize> {
        let layout = inventory_screen::layout(gui_width, gui_height);
        self.inventory_menu
            .slots
            .iter()
            .find(|s| s.is_mouse_over(layout.left_pos, layout.top_pos, x, y))
            .map(|s| s.index)
    }

    /// G4 inventory touch design (platform adaptation
    /// of OG mouse semantics, stated): tap = primary
    /// PICKUP (pick/place/swap/merge); long-press =
    /// secondary (split half / place one) + tooltip;
    /// drag slot->slot = pickup then place/swap;
    /// double-tap same slot = PICKUP_ALL gather;
    /// MOVE toggle + tap = QUICK_MOVE; DROP = THROW
    /// one from last slot (or carried one outside);
    /// tap outside panel = drop carried all,
    /// long-press outside = drop carried one.
    pub fn on_inventory_touch(
        &mut self,
        action: i32,
        gui_width: i32,
        gui_height: i32,
        x: f64,
        y: f64,
        now_ms: u64,
    ) -> bool {
        match action {
            0 | 5 => {
                let button_id = inventory_touch_buttons(gui_width, gui_height)
                    .into_iter()
                    .find(|b| b.contains(x, y))
                    .map(|b| b.id);
                if button_id.is_some() {
                    self.ui_clicks += 1;
                }
                let slot = self.inventory_slot_at(gui_width, gui_height, x, y);
                self.inventory_hover_slot = slot;
                if slot.is_some() {
                    self.inventory_tooltip_slot = slot;
                }
                self.inv_touch = Some(InvTouch {
                    start_x: x,
                    start_y: y,
                    start_ms: now_ms,
                    slot,
                    button_id,
                    dragged: false,
                });
                true
            }
            2 => {
                let slot = self.inventory_slot_at(gui_width, gui_height, x, y);
                self.inventory_hover_slot = slot;
                if slot.is_some() {
                    self.inventory_tooltip_slot = slot;
                }
                if let Some(touch) = self.inv_touch.as_mut() {
                    if (x - touch.start_x).abs() > DRAG_THRESHOLD
                        || (y - touch.start_y).abs() > DRAG_THRESHOLD
                    {
                        touch.dragged = true;
                    }
                }
                true
            }
            1 => {
                let Some(touch) = self.inv_touch.take() else {
                    return true;
                };
                let long_press = now_ms.saturating_sub(touch.start_ms) >= LONG_PRESS_MS;
                if let Some(id) = touch.button_id {
                    let still = inventory_touch_buttons(gui_width, gui_height)
                        .into_iter()
                        .any(|b| b.id == id && b.contains(x, y));
                    if still {
                        match id {
                            "inv_quick_move" => {
                                self.inventory_quick_move_armed = !self.inventory_quick_move_armed;
                            }
                            "inv_drop" => {
                                if !self.inventory_menu.get_carried().is_empty() {
                                    self.queue_click(OUTSIDE_SLOT, 1, ContainerInput::Pickup);
                                } else if let Some(slot) = self.inventory_tooltip_slot {
                                    self.queue_click(slot as i32, 0, ContainerInput::Throw);
                                }
                            }
                            _ => {}
                        }
                    }
                    return true;
                }
                let end_slot = self.inventory_slot_at(gui_width, gui_height, x, y);
                let layout = inventory_screen::layout(gui_width, gui_height);
                if touch.slot.is_none() && end_slot.is_none() {
                    if layout.has_clicked_outside(x, y)
                        && !self.inventory_menu.get_carried().is_empty()
                    {
                        self.queue_click(
                            OUTSIDE_SLOT,
                            if long_press { 1 } else { 0 },
                            ContainerInput::Pickup,
                        );
                    }
                    return true;
                }
                if touch.dragged {
                    if let (Some(from), Some(to)) = (touch.slot, end_slot) {
                        if from != to {
                            if self.inventory_menu.get_carried().is_empty() {
                                self.queue_click(from as i32, 0, ContainerInput::Pickup);
                            }
                            self.queue_click(to as i32, 0, ContainerInput::Pickup);
                            self.inventory_tooltip_slot = Some(to);
                        }
                    }
                    return true;
                }
                let Some(slot) = end_slot.or(touch.slot) else {
                    return true;
                };
                self.inventory_tooltip_slot = Some(slot);
                if self.inventory_quick_move_armed {
                    self.inventory_quick_move_armed = false;
                    self.queue_click(slot as i32, 0, ContainerInput::QuickMove);
                    return true;
                }
                let double = matches!(
                    self.last_slot_tap,
                    Some((s, at)) if s == slot && now_ms.saturating_sub(at) <= DOUBLE_TAP_MS
                );
                self.last_slot_tap = Some((slot, now_ms));
                if double && !self.inventory_menu.get_carried().is_empty() && !long_press {
                    self.queue_click(slot as i32, 0, ContainerInput::PickupAll);
                } else {
                    self.queue_click(
                        slot as i32,
                        if long_press { 1 } else { 0 },
                        ContainerInput::Pickup,
                    );
                }
                true
            }
            3 => {
                self.inv_touch = None;
                true
            }
            _ => false,
        }
    }

    /// G4 hardware keys (Android keycodes forwarded by
    /// the Activity): E=33 inventory toggle, Q=45 drop,
    /// F=34 swap offhand, 1-9=8..16 hotbar select /
    /// inventory SWAP, Esc=111 back. Returns true when
    /// consumed. `ctrl` for Ctrl+Q drop-all.
    pub fn on_key(&mut self, keycode: i32, ctrl: bool) -> bool {
        match (self.screen, keycode) {
            (AppScreen::InGame, 33) => {
                self.open_inventory();
                true
            }
            (AppScreen::Inventory, 33) => {
                self.close_inventory();
                true
            }
            (AppScreen::CreativeInventory, 33) => {
                self.close_inventory();
                true
            }
            // T (chat key) on a non-search creative tab
            // jumps to Search (OG keyPressed); on Search
            // it opens the keyboard dialog (platform).
            (AppScreen::CreativeInventory, 48) => {
                if creative_mode_tabs::TABS[self.creative_tab].tab_type != CreativeTabType::Search {
                    self.select_creative_tab(creative_mode_tabs::SEARCH);
                }
                self.pending = Some(PendingAction::TextInput("creative_search"));
                true
            }
            (AppScreen::CreativeInventory, 45) => {
                if let Some(slot) = self.creative_tooltip {
                    self.queue_creative_click(
                        Some(slot),
                        if ctrl { 1 } else { 0 },
                        ContainerInput::Throw,
                        false,
                    );
                }
                true
            }
            (AppScreen::CreativeInventory, 34) => {
                if let Some(slot) = self.creative_tooltip {
                    self.queue_creative_click(Some(slot), 40, ContainerInput::Swap, false);
                }
                true
            }
            (AppScreen::CreativeInventory, 8..=16) => {
                if let Some(slot) = self.creative_tooltip {
                    self.queue_creative_click(Some(slot), keycode - 8, ContainerInput::Swap, false);
                }
                true
            }
            (AppScreen::InGame, 45) => {
                self.pending = Some(PendingAction::DropSelected { all: ctrl });
                true
            }
            (AppScreen::Inventory, 45) => {
                if let Some(slot) = self.inventory_tooltip_slot {
                    self.queue_click(slot as i32, if ctrl { 1 } else { 0 }, ContainerInput::Throw);
                }
                true
            }
            (AppScreen::InGame, 34) => {
                self.pending = Some(PendingAction::SwapOffhand);
                true
            }
            // G7 F5 (Android KEYCODE_F5=135): OG
            // Minecraft.handleKeybinds cycles camera type.
            (AppScreen::InGame, 135) => {
                self.options.cycle_camera_type();
                true
            }
            (AppScreen::Inventory, 34) => {
                if let Some(slot) = self.inventory_tooltip_slot {
                    self.queue_click(slot as i32, 40, ContainerInput::Swap);
                }
                true
            }
            (AppScreen::Inventory, 8..=16) => {
                if let Some(slot) = self.inventory_tooltip_slot {
                    self.queue_click(slot as i32, keycode - 8, ContainerInput::Swap);
                }
                true
            }
            (_, 111) => self.on_back(),
            _ => false,
        }
    }

    pub fn take_ui_clicks(&mut self) -> u32 {
        let clicks = self.ui_clicks;
        self.ui_clicks = 0;
        clicks
    }

    pub fn take_pending(&mut self) -> Option<PendingAction> {
        self.pending.take()
    }
}

/// G4 touch-only inventory buttons (platform
/// adaptation, outside the OG panel): MOVE arms
/// quick-move for the next slot tap, DROP throws one.
pub fn inventory_touch_buttons(gui_width: i32, gui_height: i32) -> Vec<Button> {
    vec![
        Button::literal(
            "inv_drop",
            gui_width - 108,
            gui_height - 24,
            48,
            20,
            "DROP".to_string(),
        ),
        Button::literal(
            "inv_quick_move",
            gui_width - 56,
            gui_height - 24,
            48,
            20,
            "MOVE".to_string(),
        ),
    ]
}

/// GUI scale factor (pixels per gui unit). Platform
/// adaptation of OG guiScale: auto fits ~480x270 gui units,
/// explicit 1..=4 multiplies. All G1 layout is computed in
/// gui units from pixel_size/scale, so OG coordinates are
/// scale-invariant. Documented deviation.
pub fn gui_scale_factor(pixel_w: i32, pixel_h: i32, option: i32) -> f32 {
    let auto = ((pixel_w as f32 / 480.0).min(pixel_h as f32 / 270.0))
        .floor()
        .clamp(1.0, 4.0);
    if option <= 0 {
        auto
    } else {
        (option as f32).clamp(1.0, 4.0)
    }
}
