//! Traces `net/minecraft/client/gui/Gui`.
//! TESTED_PARTIAL (C8 subset; parity NOT_STARTED).
//! C8 subset port of `net.minecraft.client.gui.Gui` screen
//! ownership: current screen + isPausing (screen.isPauseScreen
//! or pausing overlay; overlay deferred). Minecraft.pause
//! additionally requires a singleplayer server not published
//! (DECISIONS.md C8 in-process adaptation).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenKind {
    Title,
    SelectWorld,
    CreateWorld,
    EditWorld,
    ConfirmDelete,
    Options,
    Pause,
    Inventory,
    CreativeInventory,
    Generating,
    Death,
}

impl ScreenKind {
    pub fn is_pause_screen(&self) -> bool {
        // TitleScreen and DeathScreen override to false;
        // Screen default true.
        !matches!(self, ScreenKind::Title | ScreenKind::Death)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Gui {
    pub screen: Option<ScreenKind>,
}

impl Gui {
    pub fn new() -> Self {
        Self { screen: None }
    }
    pub fn set_screen(&mut self, screen: Option<ScreenKind>) {
        self.screen = screen;
    }
    pub fn screen(&self) -> Option<ScreenKind> {
        self.screen
    }
    pub fn is_pausing(&self) -> bool {
        self.screen.map(|s| s.is_pause_screen()).unwrap_or(false)
    }
}
