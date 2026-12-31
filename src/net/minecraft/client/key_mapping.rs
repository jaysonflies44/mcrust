//! Port of `net/minecraft/client/KeyMapping` (G2 subset) —
//! TESTED_PARTIAL. Default bindings/categories/order traced
//! from decompiled Options key fields + keyMappings array
//! (tools/evidence_g2.py); display/save names are the OG
//! InputConstants key names (key.keyboard.* / key.mouse.*).
//! Category SORT_ORDER: movement, misc, multiplayer,
//! gameplay, inventory, creative, spectator, debug;
//! compareTo = category order, then order, then translated
//! name (KeyBindsList sorts a clone). Rebind capture is
//! present-but-disabled in G2 (no hardware-keyboard/mouse
//! forwarding on Android; touch controls are the platform
//! input), so stored key_<name> values load/save verbatim
//! but cannot be changed in-app yet. isDown/clickCount
//! runtime input state deferred with Phase 14.13/14.14.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Movement,
    Misc,
    Multiplayer,
    Gameplay,
    Inventory,
    Creative,
    Spectator,
    Debug,
}

impl Category {
    pub const SORT_ORDER: [Category; 8] = [
        Category::Movement,
        Category::Misc,
        Category::Multiplayer,
        Category::Gameplay,
        Category::Inventory,
        Category::Creative,
        Category::Spectator,
        Category::Debug,
    ];
    /// Category.label: key.category.minecraft.<id>.
    pub fn label_key(&self) -> &'static str {
        match self {
            Category::Movement => "key.category.minecraft.movement",
            Category::Misc => "key.category.minecraft.misc",
            Category::Multiplayer => "key.category.minecraft.multiplayer",
            Category::Gameplay => "key.category.minecraft.gameplay",
            Category::Inventory => "key.category.minecraft.inventory",
            Category::Creative => "key.category.minecraft.creative",
            Category::Spectator => "key.category.minecraft.spectator",
            Category::Debug => "key.category.minecraft.debug",
        }
    }
    pub fn sort_index(&self) -> usize {
        Self::SORT_ORDER.iter().position(|c| c == self).unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyMapping {
    pub name: &'static str,
    pub category: Category,
    pub order: i32,
    /// InputConstants.Key.getName() of the default binding;
    /// also its display-name lang key.
    pub default_key: &'static str,
}

impl KeyMapping {
    pub fn is_default(&self, current: &str) -> bool {
        current == self.default_key
    }
    pub fn is_unbound(current: &str) -> bool {
        current == "key.keyboard.unknown"
    }
}

/// Options.keyMappings in OG array order (debug environment
/// attribute key excluded: SharedConstants.DEBUG_ENABLED /
/// IDE only in OG).
pub const KEY_MAPPINGS: &[KeyMapping] = &[
    KeyMapping {
        name: "key.attack",
        category: Category::Gameplay,
        order: 0,
        default_key: "key.mouse.left",
    },
    KeyMapping {
        name: "key.use",
        category: Category::Gameplay,
        order: 0,
        default_key: "key.mouse.right",
    },
    KeyMapping {
        name: "key.forward",
        category: Category::Movement,
        order: 0,
        default_key: "key.keyboard.w",
    },
    KeyMapping {
        name: "key.left",
        category: Category::Movement,
        order: 0,
        default_key: "key.keyboard.a",
    },
    KeyMapping {
        name: "key.back",
        category: Category::Movement,
        order: 0,
        default_key: "key.keyboard.s",
    },
    KeyMapping {
        name: "key.right",
        category: Category::Movement,
        order: 0,
        default_key: "key.keyboard.d",
    },
    KeyMapping {
        name: "key.jump",
        category: Category::Movement,
        order: 0,
        default_key: "key.keyboard.space",
    },
    KeyMapping {
        name: "key.sneak",
        category: Category::Movement,
        order: 0,
        default_key: "key.keyboard.left.shift",
    },
    KeyMapping {
        name: "key.sprint",
        category: Category::Movement,
        order: 0,
        default_key: "key.keyboard.left.control",
    },
    KeyMapping {
        name: "key.drop",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.q",
    },
    KeyMapping {
        name: "key.inventory",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.e",
    },
    KeyMapping {
        name: "key.chat",
        category: Category::Multiplayer,
        order: 0,
        default_key: "key.keyboard.t",
    },
    KeyMapping {
        name: "key.playerlist",
        category: Category::Multiplayer,
        order: 0,
        default_key: "key.keyboard.tab",
    },
    KeyMapping {
        name: "key.pickItem",
        category: Category::Gameplay,
        order: 0,
        default_key: "key.mouse.middle",
    },
    KeyMapping {
        name: "key.command",
        category: Category::Multiplayer,
        order: 0,
        default_key: "key.keyboard.slash",
    },
    KeyMapping {
        name: "key.friends",
        category: Category::Multiplayer,
        order: 0,
        default_key: "key.keyboard.o",
    },
    KeyMapping {
        name: "key.otherPlayers",
        category: Category::Multiplayer,
        order: 0,
        default_key: "key.keyboard.p",
    },
    KeyMapping {
        name: "key.toggleGui",
        category: Category::Misc,
        order: 0,
        default_key: "key.keyboard.f1",
    },
    KeyMapping {
        name: "key.toggleSpectatorShaderEffects",
        category: Category::Misc,
        order: 0,
        default_key: "key.keyboard.f4",
    },
    KeyMapping {
        name: "key.screenshot",
        category: Category::Misc,
        order: 0,
        default_key: "key.keyboard.f2",
    },
    KeyMapping {
        name: "key.togglePerspective",
        category: Category::Misc,
        order: 0,
        default_key: "key.keyboard.f5",
    },
    KeyMapping {
        name: "key.smoothCamera",
        category: Category::Misc,
        order: 0,
        default_key: "key.keyboard.unknown",
    },
    KeyMapping {
        name: "key.fullscreen",
        category: Category::Misc,
        order: 0,
        default_key: "key.keyboard.f11",
    },
    KeyMapping {
        name: "key.spectatorOutlines",
        category: Category::Spectator,
        order: 0,
        default_key: "key.keyboard.unknown",
    },
    KeyMapping {
        name: "key.spectatorHotbar",
        category: Category::Spectator,
        order: 0,
        default_key: "key.mouse.middle",
    },
    KeyMapping {
        name: "key.swapOffhand",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.f",
    },
    KeyMapping {
        name: "key.repeatRecipeOrTrade",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.r",
    },
    KeyMapping {
        name: "key.saveToolbarActivator",
        category: Category::Creative,
        order: 0,
        default_key: "key.keyboard.c",
    },
    KeyMapping {
        name: "key.loadToolbarActivator",
        category: Category::Creative,
        order: 0,
        default_key: "key.keyboard.x",
    },
    KeyMapping {
        name: "key.advancements",
        category: Category::Misc,
        order: 0,
        default_key: "key.keyboard.l",
    },
    KeyMapping {
        name: "key.quickActions",
        category: Category::Misc,
        order: 0,
        default_key: "key.keyboard.g",
    },
    KeyMapping {
        name: "key.debug.overlay",
        category: Category::Debug,
        order: -2,
        default_key: "key.keyboard.f3",
    },
    KeyMapping {
        name: "key.debug.modifier",
        category: Category::Debug,
        order: -1,
        default_key: "key.keyboard.f3",
    },
    KeyMapping {
        name: "key.hotbar.1",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.1",
    },
    KeyMapping {
        name: "key.hotbar.2",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.2",
    },
    KeyMapping {
        name: "key.hotbar.3",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.3",
    },
    KeyMapping {
        name: "key.hotbar.4",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.4",
    },
    KeyMapping {
        name: "key.hotbar.5",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.5",
    },
    KeyMapping {
        name: "key.hotbar.6",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.6",
    },
    KeyMapping {
        name: "key.hotbar.7",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.7",
    },
    KeyMapping {
        name: "key.hotbar.8",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.8",
    },
    KeyMapping {
        name: "key.hotbar.9",
        category: Category::Inventory,
        order: 0,
        default_key: "key.keyboard.9",
    },
    KeyMapping {
        name: "key.debug.reloadChunk",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.a",
    },
    KeyMapping {
        name: "key.debug.showHitboxes",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.b",
    },
    KeyMapping {
        name: "key.debug.clearChat",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.d",
    },
    KeyMapping {
        name: "key.debug.crash",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.c",
    },
    KeyMapping {
        name: "key.debug.showChunkBorders",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.g",
    },
    KeyMapping {
        name: "key.debug.showAdvancedTooltips",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.h",
    },
    KeyMapping {
        name: "key.debug.copyRecreateCommand",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.i",
    },
    KeyMapping {
        name: "key.debug.spectate",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.n",
    },
    KeyMapping {
        name: "key.debug.switchGameMode",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.f4",
    },
    KeyMapping {
        name: "key.debug.debugOptions",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.f6",
    },
    KeyMapping {
        name: "key.debug.focusPause",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.p",
    },
    KeyMapping {
        name: "key.debug.dumpDynamicTextures",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.s",
    },
    KeyMapping {
        name: "key.debug.reloadResourcePacks",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.t",
    },
    KeyMapping {
        name: "key.debug.profiling",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.l",
    },
    KeyMapping {
        name: "key.debug.copyLocation",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.c",
    },
    KeyMapping {
        name: "key.debug.dumpVersion",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.v",
    },
    KeyMapping {
        name: "key.debug.profilingChart",
        category: Category::Debug,
        order: 1,
        default_key: "key.keyboard.1",
    },
    KeyMapping {
        name: "key.debug.fpsCharts",
        category: Category::Debug,
        order: 2,
        default_key: "key.keyboard.2",
    },
    KeyMapping {
        name: "key.debug.networkCharts",
        category: Category::Debug,
        order: 3,
        default_key: "key.keyboard.3",
    },
    KeyMapping {
        name: "key.debug.lightmapTexture",
        category: Category::Debug,
        order: 4,
        default_key: "key.keyboard.4",
    },
    KeyMapping {
        name: "key.debug.improvedTransparency",
        category: Category::Debug,
        order: 0,
        default_key: "key.keyboard.x",
    },
];

/// KeyBindsList order: sorted clone by compareTo. Translated
/// name comparison needs lang values, so callers pass a
/// resolver; without one the lang key itself is compared
/// (stated subset — host tests pass en_us names).
pub fn sorted_key_mappings<'a>(translated: &dyn Fn(&str) -> String) -> Vec<&'a KeyMapping> {
    let mut list: Vec<&KeyMapping> = KEY_MAPPINGS.iter().collect();
    list.sort_by(|a, b| {
        a.category
            .sort_index()
            .cmp(&b.category.sort_index())
            .then(a.order.cmp(&b.order))
            .then(translated(a.name).cmp(&translated(b.name)))
    });
    list
}

/// InputConstants.Type display names: keyboard keys show
/// the SDL system key name (W, Space, Left Shift),
/// unknown is translatable key.keyboard.unknown, mouse
/// buttons are translatable key.mouse.*. Returns
/// (text, is_lang_key). SDL names approximated by
/// title-casing the suffix (stated subset).
pub fn key_display_name(bound: &str) -> (String, bool) {
    if bound == "key.keyboard.unknown" {
        return (bound.to_string(), true);
    }
    if bound.starts_with("key.mouse.") {
        return (bound.to_string(), true);
    }
    if let Some(suffix) = bound.strip_prefix("key.keyboard.") {
        if suffix.len() == 1 {
            return (suffix.to_uppercase(), false);
        }
        let name = suffix
            .split('.')
            .map(|part| {
                let mut chars = part.chars();
                match chars.next() {
                    Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        return (name, false);
    }
    (bound.to_string(), false)
}
