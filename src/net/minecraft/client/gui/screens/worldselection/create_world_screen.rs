//! Port of `...worldselection.CreateWorldScreen` (C8+G1
//! subset) — TESTED_PARTIAL. Exact OG 26.4.1 structure
//! (tools/evidence_g1.py): MenuTabBar (24 high) with tabs
//! Game / World / More (createWorld.tab.*.title), footer
//! Create New World + Cancel (default 150x20, spacing 8,
//! footer height 33, centred).
//! Game tab (grid 210 wide, rowSpacing 8, align 0.5/1/6):
//!   World Name label + EditBox 208x20,
//!   Game Mode cycle 210x20 (Survival/Hardcore/Creative
//!     order; Hardcore present-but-disabled, skipped),
//!   Difficulty cycle 210x20 (Peaceful/Easy/Normal/Hard),
//!   Allow Cheats on/off cycle 210x20.
//!   (Experiments button only on non-stable versions in
//!   GameTab; 26.4.1 stable, so it lives in More — OG.)
//! World tab (grid 310 wide, columnSpacing 10 rowSpacing 8):
//!   World Type cycle 150x20 (Default) + Customize button
//!   (default width 150) — both present-but-disabled (only
//!   the default preset exists; no preset editor),
//!   Seed label + EditBox 308x20, hint selectWorld.seedInfo,
//!   SwitchGrid 310: Generate Structures ON/OFF,
//!   Bonus Chest ON/OFF — present-but-disabled (structures
//!   and bonus chest systems absent; values still stored
//!   in world_gen_settings, never claimed to generate).
//! More tab (grid 210, rowSpacing 8): Game Rules,
//!   Experiments, Data Packs 210x20 — present-but-disabled.
//! Allow Cheats is stored (level.dat allowCommands) but no
//! command system exists yet (stated). Difficulty is stored
//! (difficulty_settings) but no mob/hunger systems consume
//! it yet (stated). Creative is selectable+stored (G5
//! wires abilities/inventory; survival rules meanwhile).

use crate::net::minecraft::client::gui::components::button::Button;
use crate::net::minecraft::client::gui::components::tabs::{grid_layout_tab, menu_tab_bar};
use crate::net::minecraft::client::gui::components::{cycle_button, edit_box};
use crate::net::minecraft::client::gui::layouts::header_and_footer_layout;

use super::switch_grid;
use super::world_creation_ui_state::WorldCreationUiState;

pub const TITLE_KEY: &str = "selectWorld.create";
pub const NAME_LABEL_KEY: &str = "selectWorld.enterName";
pub const GAME_MODE_LABEL_KEY: &str = "selectWorld.gameMode";
pub const DIFFICULTY_LABEL_KEY: &str = "options.difficulty";
pub const ALLOW_COMMANDS_KEY: &str = "selectWorld.allowCommands";
pub const SEED_LABEL_KEY: &str = "selectWorld.enterSeed";
pub const SEED_INFO_KEY: &str = "selectWorld.seedInfo";
pub const DEFAULT_NAME_KEY: &str = "selectWorld.newWorld";
pub const TAB_COLUMN_WIDTH: i32 = 210;
pub const WORLD_TAB_WIDTH: i32 = 310;
pub const ROW_SPACING: i32 = 8;
pub const LABEL_SPACING: i32 = 4;
pub const LABEL_HEIGHT: i32 = 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreateTab {
    Game,
    World,
    More,
}

impl CreateTab {
    pub const VALUES: [CreateTab; 3] = [CreateTab::Game, CreateTab::World, CreateTab::More];
    pub fn title_key(&self) -> &'static str {
        match self {
            CreateTab::Game => "createWorld.tab.game.title",
            CreateTab::World => "createWorld.tab.world.title",
            CreateTab::More => "createWorld.tab.more.title",
        }
    }
    pub fn id(&self) -> &'static str {
        match self {
            CreateTab::Game => "tab_game",
            CreateTab::World => "tab_world",
            CreateTab::More => "tab_more",
        }
    }
}

/// Tab area: below the 24-high tab bar, above the footer.
pub fn tab_area(width: i32, height: i32) -> (i32, i32, i32, i32) {
    let footer = header_and_footer_layout::DEFAULT_HEADER_AND_FOOTER_HEIGHT;
    (
        0,
        menu_tab_bar::HEIGHT,
        width,
        height - footer - menu_tab_bar::HEIGHT,
    )
}

/// Footer Create/Cancel rects: LinearLayout horizontal
/// spacing 8 of two default 150x20 buttons, centred in the
/// 33-high footer.
pub fn footer_buttons(width: i32, height: i32) -> Vec<Button> {
    let footer = header_and_footer_layout::DEFAULT_HEADER_AND_FOOTER_HEIGHT;
    let total = 150 * 2 + 8;
    let x = width / 2 - total / 2;
    let y = height - footer + header_and_footer_layout::centered_offset(footer, 20);
    vec![
        Button::new("create", x, y, 150, 20, "selectWorld.create"),
        Button::new("back", x + 158, y, 150, 20, "gui.cancel"),
    ]
}

pub fn tab_buttons(width: i32, selected: CreateTab) -> Vec<Button> {
    CreateTab::VALUES
        .iter()
        .enumerate()
        .map(|(index, tab)| {
            menu_tab_bar::tab_button(tab.id(), width, 3, index, tab.title_key(), *tab == selected)
        })
        .collect()
}

/// Game tab grid height: labeled name (9+4+20) + 3 cycles,
/// rowSpacing 8 between 4 rows.
pub fn game_grid_height() -> i32 {
    (LABEL_HEIGHT + LABEL_SPACING + 20) + 3 * 20 + 3 * ROW_SPACING
}
/// World tab grid height: type row 20 + labeled seed
/// (9+4+20) + switch grid (20+4+20), rowSpacing 8.
pub fn world_grid_height() -> i32 {
    20 + (LABEL_HEIGHT + LABEL_SPACING + 20)
        + (20 + switch_grid::ROW_SPACING + 20)
        + 2 * ROW_SPACING
}
/// More tab grid height: 3 buttons, rowSpacing 8.
pub fn more_grid_height() -> i32 {
    3 * 20 + 2 * ROW_SPACING
}

/// All widgets for the screen: tabs + active tab content +
/// footer. Label texts are drawn by the platform renderer
/// from `labels()`.
pub fn buttons(
    width: i32,
    height: i32,
    tab: CreateTab,
    state: &WorldCreationUiState,
) -> Vec<Button> {
    let mut out = tab_buttons(width, tab);
    let (ax, ay, aw, ah) = tab_area(width, height);
    match tab {
        CreateTab::Game => {
            let (gx, gy) =
                grid_layout_tab::grid_origin(ax, ay, aw, ah, TAB_COLUMN_WIDTH, game_grid_height());
            // Name EditBox 208 wide, centred in the column
            // (labeledElement alignHorizontallyCenter).
            let name_y = gy + LABEL_HEIGHT + LABEL_SPACING;
            out.push(edit_box::edit_box(
                "edit_name",
                gx + (TAB_COLUMN_WIDTH - 208) / 2,
                name_y,
                208,
                state.name.clone(),
                None,
            ));
            let mut y = name_y + 20 + ROW_SPACING;
            out.push(cycle_button::cycle_button(
                "game_mode",
                gx,
                y,
                TAB_COLUMN_WIDTH,
                GAME_MODE_LABEL_KEY,
                state.game_mode.display_name_key(),
            ));
            y += 20 + ROW_SPACING;
            out.push(cycle_button::cycle_button(
                "difficulty",
                gx,
                y,
                TAB_COLUMN_WIDTH,
                DIFFICULTY_LABEL_KEY,
                state.effective_difficulty().display_name_key(),
            ));
            y += 20 + ROW_SPACING;
            out.push(cycle_button::cycle_button(
                "allow_commands",
                gx,
                y,
                TAB_COLUMN_WIDTH,
                ALLOW_COMMANDS_KEY,
                if state.effective_allow_commands() {
                    cycle_button::OPTION_ON_KEY
                } else {
                    cycle_button::OPTION_OFF_KEY
                },
            ));
        }
        CreateTab::World => {
            let (gx, gy) =
                grid_layout_tab::grid_origin(ax, ay, aw, ah, WORLD_TAB_WIDTH, world_grid_height());
            out.push(
                cycle_button::cycle_button(
                    "world_type",
                    gx,
                    gy,
                    150,
                    "selectWorld.mapType",
                    "generator.minecraft.normal",
                )
                .disabled(),
            );
            out.push(
                Button::new(
                    "customize_type",
                    gx + 160,
                    gy,
                    150,
                    20,
                    "selectWorld.customizeType",
                )
                .disabled(),
            );
            let seed_label_y = gy + 20 + ROW_SPACING;
            let seed_y = seed_label_y + LABEL_HEIGHT + LABEL_SPACING;
            out.push(edit_box::edit_box(
                "edit_seed",
                gx + (WORLD_TAB_WIDTH - 308) / 2,
                seed_y,
                308,
                state.seed.clone(),
                Some(SEED_INFO_KEY),
            ));
            let switch_y = seed_y + 20 + ROW_SPACING;
            let (_, structures) = switch_grid::switch_row(
                "generate_structures",
                gx,
                WORLD_TAB_WIDTH,
                switch_y,
                state.effective_generate_structures(),
                false,
            );
            out.push(structures);
            let (_, bonus) = switch_grid::switch_row(
                "bonus_chest",
                gx,
                WORLD_TAB_WIDTH,
                switch_y + 20 + switch_grid::ROW_SPACING,
                state.effective_bonus_chest(),
                false,
            );
            out.push(bonus);
        }
        CreateTab::More => {
            let (gx, gy) =
                grid_layout_tab::grid_origin(ax, ay, aw, ah, TAB_COLUMN_WIDTH, more_grid_height());
            for (index, (id, key)) in [
                ("game_rules", "selectWorld.gameRules"),
                ("experiments", "selectWorld.experiments"),
                ("data_packs", "selectWorld.dataPacks"),
            ]
            .iter()
            .enumerate()
            {
                out.push(
                    Button::new(id, gx, gy + index as i32 * (20 + ROW_SPACING), 210, 20, key)
                        .disabled(),
                );
            }
        }
    }
    out.extend(footer_buttons(width, height));
    out
}

/// (lang key, x, y) label texts for the active tab, drawn
/// by the platform renderer (StringWidget, height 9).
pub fn labels(width: i32, height: i32, tab: CreateTab) -> Vec<(&'static str, i32, i32)> {
    let (ax, ay, aw, ah) = tab_area(width, height);
    match tab {
        CreateTab::Game => {
            let (gx, gy) =
                grid_layout_tab::grid_origin(ax, ay, aw, ah, TAB_COLUMN_WIDTH, game_grid_height());
            vec![(NAME_LABEL_KEY, gx + 1, gy)]
        }
        CreateTab::World => {
            let (gx, gy) =
                grid_layout_tab::grid_origin(ax, ay, aw, ah, WORLD_TAB_WIDTH, world_grid_height());
            let seed_label_y = gy + 20 + ROW_SPACING;
            let switch_y = seed_label_y + LABEL_HEIGHT + LABEL_SPACING + 20 + ROW_SPACING;
            vec![
                (SEED_LABEL_KEY, gx + 1, seed_label_y),
                ("selectWorld.mapFeatures", gx, switch_y + 6),
                (
                    "selectWorld.bonusItems",
                    gx,
                    switch_y + 20 + switch_grid::ROW_SPACING + 6,
                ),
            ]
        }
        CreateTab::More => Vec::new(),
    }
}
