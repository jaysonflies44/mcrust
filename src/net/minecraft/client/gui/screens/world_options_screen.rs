//! Port of `...screens.WorldOptionsScreen` (G2 subset) —
//! TESTED_PARTIAL. HeaderAndFooterLayout 33/33, title
//! options.worldOptions.title, scrollable content
//! (vertical spacing 8, padding 8), General grid
//! (columnSpacing 8, rowSpacing 4): category header,
//! default game mode cycle 308, personal game mode 308,
//! allow commands 150 + difficulty cycle 130 with
//! LockIconButton 20, game rules + restrictions;
//! Multiplayer grid: LAN cycle + port EditBox, guest
//! command access + force game mode (present-but-
//! disabled: no LAN/multiplayer). Footer Apply Changes
//! (active only when wanted != initial) + Cancel.
//! Difficulty lock confirm popup deferred: toggling the
//! lock marks wanted state, Apply persists it (stated).

use crate::net::minecraft::client::gui::components::button::{Button, ButtonKind};
use crate::net::minecraft::client::options::OptLabel;
use crate::net::minecraft::world::difficulty::Difficulty;
use crate::net::minecraft::world::level::game_type::GameType;

pub const TITLE_KEY: &str = "options.worldOptions.title";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldOptionsState {
    pub game_type: GameType,
    pub personal_game_type: GameType,
    pub allow_commands: bool,
    pub difficulty: Difficulty,
    pub difficulty_locked: bool,
}

impl Default for WorldOptionsState {
    fn default() -> Self {
        Self {
            game_type: GameType::Survival,
            personal_game_type: GameType::Survival,
            allow_commands: false,
            difficulty: Difficulty::Normal,
            difficulty_locked: false,
        }
    }
}

pub fn game_mode_value_key(mode: GameType) -> &'static str {
    match mode {
        GameType::Survival => "gameMode.survival",
        GameType::Creative => "gameMode.creative",
        GameType::Adventure => "gameMode.adventure",
        GameType::Spectator => "gameMode.spectator",
    }
}

pub struct WorldOptionsLayout {
    pub buttons: Vec<Button>,
    pub headers: Vec<(&'static str, i32)>,
    pub content_height: i32,
    pub list_y: i32,
    pub list_height: i32,
}

pub fn layout(
    width: i32,
    height: i32,
    scroll: f64,
    wanted: &WorldOptionsState,
    initial: &WorldOptionsState,
) -> WorldOptionsLayout {
    let list_y = 33;
    let list_height = height - 66;
    // Rows: header, default, personal, allow+diff,
    // rules+restrictions, header, lan+port, guest+force.
    let content_height = 8 + 9 + 4 + 20 + 4 + 20 + 4 + 20 + 4 + 20 + 8 + 9 + 4 + 20 + 4 + 20 + 8;
    let scroll = scroll.clamp(0.0, (content_height - list_height).max(0) as f64);
    let left = width / 2 - 154;
    let right = width / 2 + 4;
    let mut y = list_y + 8 - scroll as i32;
    let mut buttons = Vec::new();
    let mut headers = Vec::new();
    headers.push(("options.worldOptions.general.title", y));
    y += 9 + 4;
    buttons.push(
        Button::new(
            "world_default_gamemode",
            left,
            y,
            308,
            20,
            "options.worldOptions.game_mode",
        )
        .with_opt_label(OptLabel::GenericKey(game_mode_value_key(wanted.game_type))),
    );
    y += 24;
    buttons.push(
        Button::new(
            "world_personal_gamemode",
            left,
            y,
            308,
            20,
            "options.worldOptions.personal_game_mode",
        )
        .with_opt_label(OptLabel::GenericKey(game_mode_value_key(
            wanted.personal_game_type,
        ))),
    );
    y += 24;
    buttons.push(
        Button::new(
            "world_allow_commands",
            left,
            y,
            150,
            20,
            "selectWorld.allowCommands",
        )
        .with_opt_label(OptLabel::GenericKey(if wanted.allow_commands {
            "options.on"
        } else {
            "options.off"
        })),
    );
    let difficulty_button =
        Button::new("world_difficulty", right, y, 130, 20, "options.difficulty")
            .with_opt_label(OptLabel::GenericKey(wanted.difficulty.display_name_key()));
    buttons.push(if wanted.difficulty_locked {
        difficulty_button.disabled()
    } else {
        difficulty_button
    });
    let mut lock = Button::new("world_difficulty_lock", right + 130, y, 20, 20, "");
    lock.kind = ButtonKind::IconOnly;
    lock.icon = Some(if wanted.difficulty_locked {
        "widget/locked_button"
    } else {
        "widget/unlocked_button"
    });
    lock.icon_size = 20;
    buttons.push(lock);
    y += 24;
    buttons.push(
        Button::new(
            "world_gamerules",
            left,
            y,
            150,
            20,
            "editGamerule.inGame.button",
        )
        .disabled(),
    );
    buttons.push(
        Button::new(
            "world_restrictions",
            right,
            y,
            150,
            20,
            "restrictions_screen.button",
        )
        .disabled(),
    );
    y += 20 + 8;
    headers.push(("options.worldOptions.multiplayer.title", y));
    y += 9 + 4;
    buttons.push(
        Button::new("world_lan", left, y, 150, 20, "menu.multiplayerOptions.lan")
            .with_opt_label(OptLabel::GenericKey("options.off"))
            .disabled(),
    );
    let mut port = Button::literal("world_port", right, y, 150, 20, String::new());
    port.kind = ButtonKind::TextField;
    port.hint_key = Some("lanServer.port");
    buttons.push(port.disabled());
    y += 24;
    buttons.push(
        Button::new(
            "world_guest_commands",
            left,
            y,
            150,
            20,
            "options.worldOptions.guest.command_access",
        )
        .with_opt_label(OptLabel::GenericKey("options.off"))
        .disabled(),
    );
    buttons.push(
        Button::new(
            "world_force_gamemode",
            right,
            y,
            150,
            20,
            "options.worldOptions.guest.force_game_mode",
        )
        .with_opt_label(OptLabel::GenericKey("options.off"))
        .disabled(),
    );
    // Footer Apply Changes + Cancel (150 spacing 8).
    let fy = height - 33 + 6;
    let apply = Button::new(
        "world_apply",
        width / 2 - 154,
        fy,
        150,
        20,
        "menu.multiplayerOptions.applyChanges",
    );
    buttons.push(if wanted != initial {
        apply
    } else {
        apply.disabled()
    });
    buttons.push(Button::new(
        "done",
        width / 2 + 4,
        fy,
        150,
        20,
        "gui.cancel",
    ));
    WorldOptionsLayout {
        buttons,
        headers,
        content_height,
        list_y,
        list_height,
    }
}
