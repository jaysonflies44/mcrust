//! Port of `net/minecraft/client/Options` (G2 subset) —
//! TESTED_PARTIAL, parity NOT_STARTED. Every option shown
//! by the G2 options tree is in the descriptor table with
//! OG caption key, value set, default and options.txt
//! storage key, traced from decompiled 26.4.1 Options /
//! OptionInstance (tools/evidence_g2.py). `enabled` is the
//! present-but-disabled rule: wired/stored options are
//! enabled; options whose system does not exist yet are
//! present, greyed, non-activating, never faked. Stored
//! options persist with OG keys/encoding even when their
//! consumer is absent (stated in KNOWN_DIFFERENCES.md).
//! Wired live: fov, sensitivity + invert X/Y, guiScale,
//! gamma (lightmap brightness), renderDistance (G7:
//! real chunk streaming, effective radius capped at 3
//! chunks as a stated Helio G96 perf guard), ambient
//! occlusion + entity shadows (G7 wired), cameraType
//! session state (G7 F5; OG has no options.txt entry),
//! bobView (stored, G11 consumes), sound
//! volumes (stored, no audio yet). Legacy fov/sensitivity/
//! gui_scale fields mirror table values for C8/C9 callers.

use std::collections::BTreeMap;

use super::camera_type::CameraType;
use super::key_mapping::KEY_MAPPINGS;

#[derive(Clone, Debug, PartialEq)]
pub enum OptValue {
    Bool(bool),
    Int(i32),
    Double(f64),
    Str(String),
}

impl OptValue {
    pub fn as_bool(&self) -> bool {
        matches!(self, OptValue::Bool(true))
    }
    pub fn as_int(&self) -> i32 {
        match self {
            OptValue::Int(v) => *v,
            OptValue::Double(v) => *v as i32,
            _ => 0,
        }
    }
    pub fn as_double(&self) -> f64 {
        match self {
            OptValue::Double(v) => *v,
            OptValue::Int(v) => *v as f64,
            _ => 0.0,
        }
    }
    pub fn as_str(&self) -> &str {
        match self {
            OptValue::Str(s) => s,
            _ => "",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OptKind {
    Bool,
    BoolToggle,
    BoolTextBackground,
    IntSlider {
        min: i32,
        max: i32,
    },
    DoubleSlider,
    SquaredDoubleSlider,
    ScaledDoubleSlider {
        min: f64,
        max: f64,
        steps: i32,
    },
    LogDoubleSlider,
    Enum {
        values: &'static [(&'static str, &'static str)],
        int_codec: bool,
    },
    SliderEnum {
        values: &'static [(&'static str, &'static str)],
    },
    CycleInt {
        min: i32,
        max: i32,
    },
    FixedStr,
}

impl OptKind {
    pub fn is_slider(&self) -> bool {
        matches!(
            self,
            OptKind::IntSlider { .. }
                | OptKind::DoubleSlider
                | OptKind::SquaredDoubleSlider
                | OptKind::ScaledDoubleSlider { .. }
                | OptKind::LogDoubleSlider
                | OptKind::SliderEnum { .. }
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub enum DefVal {
    B(bool),
    I(i32),
    D(f64),
    S(&'static str),
}

impl DefVal {
    pub fn value(&self) -> OptValue {
        match self {
            DefVal::B(v) => OptValue::Bool(*v),
            DefVal::I(v) => OptValue::Int(*v),
            DefVal::D(v) => OptValue::Double(*v),
            DefVal::S(v) => OptValue::Str(v.to_string()),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OptDef {
    pub id: &'static str,
    pub caption: &'static str,
    pub storage: &'static str,
    pub kind: OptKind,
    pub default: DefVal,
    pub enabled: bool,
}

const fn def(
    id: &'static str,
    caption: &'static str,
    storage: &'static str,
    kind: OptKind,
    default: DefVal,
    enabled: bool,
) -> OptDef {
    OptDef {
        id,
        caption,
        storage,
        kind,
        default,
        enabled,
    }
}

use DefVal::{B, D, I, S};
use OptKind as K;

const CHAT_VISIBILITY: &[(&str, &str)] = &[
    ("full", "options.chat.visibility.full"),
    ("system", "options.chat.visibility.system"),
    ("hidden", "options.chat.visibility.hidden"),
];
const NARRATOR: &[(&str, &str)] = &[
    ("off", "options.narrator.off"),
    ("all", "options.narrator.all"),
    ("chat", "options.narrator.chat"),
    ("system", "options.narrator.system"),
];
const MAIN_HAND: &[(&str, &str)] = &[
    ("left", "options.mainHand.left"),
    ("right", "options.mainHand.right"),
];
const GRAPHICS_PRESET: &[(&str, &str)] = &[
    ("fast", "options.graphics.fast"),
    ("fancy", "options.graphics.fancy"),
    ("fabulous", "options.graphics.fabulous"),
    ("custom", "options.graphics.custom"),
];
const CLOUD_STATUS: &[(&str, &str)] = &[
    ("false", "options.off"),
    ("fast", "options.clouds.fast"),
    ("true", "options.clouds.fancy"),
];
const PARTICLES: &[(&str, &str)] = &[
    ("all", "options.particles.all"),
    ("decreased", "options.particles.decreased"),
    ("minimal", "options.particles.minimal"),
];
const ATTACK_INDICATOR: &[(&str, &str)] = &[
    ("off", "options.off"),
    ("crosshair", "options.attack.crosshair"),
    ("hotbar", "options.attack.hotbar"),
];
const PRIORITIZE: &[(&str, &str)] = &[
    ("none", "options.prioritizeChunkUpdates.none"),
    ("player_affected", "options.prioritizeChunkUpdates.byPlayer"),
    ("nearby", "options.prioritizeChunkUpdates.nearby"),
];
const TEXTURE_FILTERING: &[(&str, &str)] = &[
    ("none", "options.textureFiltering.none"),
    ("rgss", "options.textureFiltering.rgss"),
    ("anisotropic", "options.textureFiltering.anisotropic"),
];
const INACTIVITY_FPS: &[(&str, &str)] = &[
    ("minimized", "options.inactivityFpsLimit.minimized"),
    ("afk", "options.inactivityFpsLimit.afk"),
];
const GRAPHICS_API: &[(&str, &str)] = &[
    ("default", "options.graphicsApi.default"),
    ("opengl", "options.graphicsApi.opengl"),
    ("vulkan", "options.graphicsApi.vulkanNonExperimental"),
];
const MUSIC_FREQUENCY: &[(&str, &str)] = &[
    ("DEFAULT", "options.music_frequency.default"),
    ("FREQUENT", "options.music_frequency.frequent"),
    ("CONSTANT", "options.music_frequency.constant"),
];
const MUSIC_TOAST: &[(&str, &str)] = &[
    ("never", "options.musicToast.never"),
    ("pause", "options.musicToast.pauseMenu"),
    ("pause_and_toast", "options.musicToast.pauseMenuAndToast"),
];

pub static OPTION_DEFS: &[OptDef] = &[
    def(
        "fov",
        "options.fov",
        "fov",
        K::IntSlider { min: 30, max: 110 },
        I(70),
        true,
    ),
    def(
        "sensitivity",
        "options.sensitivity",
        "mouseSensitivity",
        K::DoubleSlider,
        D(0.5),
        true,
    ),
    def(
        "mouseWheelSensitivity",
        "options.mouseWheelSensitivity",
        "mouseWheelSensitivity",
        K::LogDoubleSlider,
        D(1.0),
        true,
    ),
    def(
        "discreteMouseScroll",
        "options.discrete_mouse_scroll",
        "discrete_mouse_scroll",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "invertMouseX",
        "options.invertMouseX",
        "invertXMouse",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "invertMouseY",
        "options.invertMouseY",
        "invertYMouse",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "allowCursorChanges",
        "options.allowCursorChanges",
        "allowCursorChanges",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "renderDistance",
        "options.renderDistance",
        "renderDistance",
        K::IntSlider { min: 2, max: 32 },
        I(12),
        true,
    ),
    def(
        "simulationDistance",
        "options.simulationDistance",
        "simulationDistance",
        K::IntSlider { min: 5, max: 32 },
        I(12),
        false,
    ),
    def(
        "guiScale",
        "options.guiScale",
        "guiScale",
        K::CycleInt { min: 0, max: 4 },
        I(0),
        true,
    ),
    def(
        "gamma",
        "options.gamma",
        "gamma",
        K::DoubleSlider,
        D(0.5),
        true,
    ),
    def(
        "framerateLimit",
        "options.framerateLimit",
        "maxFps",
        K::ScaledDoubleSlider {
            min: 10.0,
            max: 260.0,
            steps: 26,
        },
        D(120.0),
        false,
    ),
    def(
        "enableVsync",
        "options.vsync",
        "enableVsync",
        K::Bool,
        B(true),
        false,
    ),
    def(
        "inactivityFpsLimit",
        "options.inactivityFpsLimit",
        "inactivityFpsLimit",
        K::Enum {
            values: INACTIVITY_FPS,
            int_codec: false,
        },
        S("afk"),
        false,
    ),
    def(
        "fullscreen",
        "options.fullscreen",
        "fullscreen",
        K::Bool,
        B(false),
        false,
    ),
    def(
        "exclusiveFullscreen",
        "options.exclusiveFullscreen",
        "exclusiveFullscreen",
        K::Bool,
        B(false),
        false,
    ),
    def(
        "preferredGraphicsBackend",
        "options.graphicsApi",
        "preferredGraphicsBackend",
        K::Enum {
            values: GRAPHICS_API,
            int_codec: false,
        },
        S("default"),
        false,
    ),
    def(
        "graphicsPreset",
        "options.graphics.preset",
        "graphicsPreset",
        K::SliderEnum {
            values: GRAPHICS_PRESET,
        },
        S("fancy"),
        false,
    ),
    def(
        "biomeBlendRadius",
        "options.biomeBlendRadius",
        "biomeBlendRadius",
        K::IntSlider { min: 0, max: 7 },
        I(2),
        false,
    ),
    def(
        "prioritizeChunkUpdates",
        "options.prioritizeChunkUpdates",
        "prioritizeChunkUpdates",
        K::Enum {
            values: PRIORITIZE,
            int_codec: true,
        },
        S("none"),
        false,
    ),
    def(
        "ambientOcclusion",
        "options.ao",
        "ao",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "cloudStatus",
        "options.renderClouds",
        "renderClouds",
        K::Enum {
            values: CLOUD_STATUS,
            int_codec: false,
        },
        S("true"),
        false,
    ),
    def(
        "particles",
        "options.particles",
        "particles",
        K::Enum {
            values: PARTICLES,
            int_codec: true,
        },
        S("all"),
        false,
    ),
    def(
        "mipmapLevels",
        "options.mipmapLevels",
        "mipmapLevels",
        K::IntSlider { min: 0, max: 4 },
        I(4),
        false,
    ),
    def(
        "entityShadows",
        "options.entityShadows",
        "entityShadows",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "entityDistanceScaling",
        "options.entityDistanceScaling",
        "entityDistanceScaling",
        K::ScaledDoubleSlider {
            min: 0.5,
            max: 5.0,
            steps: 19,
        },
        D(1.0),
        false,
    ),
    def(
        "menuBackgroundBlurriness",
        "options.accessibility.menu_background_blurriness",
        "menuBackgroundBlurriness",
        K::IntSlider { min: 0, max: 10 },
        I(5),
        false,
    ),
    def(
        "cloudRange",
        "options.renderCloudsDistance",
        "cloudRange",
        K::IntSlider { min: 2, max: 128 },
        I(128),
        false,
    ),
    def(
        "cutoutLeaves",
        "options.cutoutLeaves",
        "cutoutLeaves",
        K::Bool,
        B(true),
        false,
    ),
    def(
        "weatherRadius",
        "options.weatherRadius",
        "weatherRadius",
        K::IntSlider { min: 3, max: 10 },
        I(10),
        false,
    ),
    def(
        "textureFiltering",
        "options.textureFiltering",
        "textureFiltering",
        K::Enum {
            values: TEXTURE_FILTERING,
            int_codec: true,
        },
        S("none"),
        false,
    ),
    def(
        "maxAnisotropyBit",
        "options.maxAnisotropy",
        "maxAnisotropyBit",
        K::IntSlider { min: 1, max: 3 },
        I(2),
        false,
    ),
    def(
        "improvedFog",
        "options.improvedFog",
        "improvedFog",
        K::Bool,
        B(true),
        false,
    ),
    def(
        "improvedTransparency",
        "options.improvedTransparency",
        "improvedTransparency",
        K::Bool,
        B(false),
        false,
    ),
    def(
        "showAutosaveIndicator",
        "options.autosaveIndicator",
        "showAutosaveIndicator",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "vignette",
        "options.vignette",
        "vignette",
        K::Bool,
        B(true),
        false,
    ),
    def(
        "attackIndicator",
        "options.attackIndicator",
        "attackIndicator",
        K::Enum {
            values: ATTACK_INDICATOR,
            int_codec: true,
        },
        S("crosshair"),
        true,
    ),
    def(
        "chunkSectionFadeInTime",
        "options.chunkFade",
        "chunkSectionFadeInTime",
        K::ScaledDoubleSlider {
            min: 0.0,
            max: 2.0,
            steps: 41,
        },
        D(0.75),
        false,
    ),
    def(
        "mainHand",
        "options.mainHand",
        "mainHand",
        K::Enum {
            values: MAIN_HAND,
            int_codec: false,
        },
        S("right"),
        true,
    ),
    def(
        "soundDevice",
        "options.audioDevice",
        "soundDevice",
        K::FixedStr,
        S(""),
        false,
    ),
    def(
        "showSubtitles",
        "options.showSubtitles",
        "showSubtitles",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "directionalAudio",
        "options.directionalAudio",
        "directionalAudio",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "musicFrequency",
        "options.music_frequency",
        "musicFrequency",
        K::Enum {
            values: MUSIC_FREQUENCY,
            int_codec: false,
        },
        S("DEFAULT"),
        true,
    ),
    def(
        "musicToast",
        "options.musicToast",
        "musicToast",
        K::Enum {
            values: MUSIC_TOAST,
            int_codec: false,
        },
        S("never"),
        true,
    ),
    def(
        "chatVisibility",
        "options.chat.visibility",
        "chatVisibility",
        K::Enum {
            values: CHAT_VISIBILITY,
            int_codec: true,
        },
        S("full"),
        true,
    ),
    def(
        "chatColors",
        "options.chat.color",
        "chatColors",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "chatLinks",
        "options.chat.links",
        "chatLinks",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "chatLinksPrompt",
        "options.chat.links.prompt",
        "chatLinksPrompt",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "chatOpacity",
        "options.chat.opacity",
        "chatOpacity",
        K::DoubleSlider,
        D(1.0),
        true,
    ),
    def(
        "textBackgroundOpacity",
        "options.accessibility.text_background_opacity",
        "textBackgroundOpacity",
        K::DoubleSlider,
        D(0.5),
        true,
    ),
    def(
        "chatScale",
        "options.chat.scale",
        "chatScale",
        K::DoubleSlider,
        D(1.0),
        true,
    ),
    def(
        "chatLineSpacing",
        "options.chat.line_spacing",
        "chatLineSpacing",
        K::DoubleSlider,
        D(0.0),
        true,
    ),
    def(
        "chatDelay",
        "options.chat.delay_instant",
        "chatDelay",
        K::ScaledDoubleSlider {
            min: 0.0,
            max: 6.0,
            steps: 61,
        },
        D(0.0),
        true,
    ),
    def(
        "chatWidth",
        "options.chat.width",
        "chatWidth",
        K::DoubleSlider,
        D(1.0),
        true,
    ),
    def(
        "chatHeightFocused",
        "options.chat.height.focused",
        "chatHeightFocused",
        K::DoubleSlider,
        D(1.0),
        true,
    ),
    def(
        "chatHeightUnfocused",
        "options.chat.height.unfocused",
        "chatHeightUnfocused",
        K::DoubleSlider,
        D(70.0 / 160.0),
        true,
    ),
    def(
        "narrator",
        "options.narrator",
        "narrator",
        K::Enum {
            values: NARRATOR,
            int_codec: true,
        },
        S("off"),
        false,
    ),
    def(
        "autoSuggestions",
        "options.autoSuggestCommands",
        "autoSuggestions",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "hideMatchedNames",
        "options.hideMatchedNames",
        "hideMatchedNames",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "reducedDebugInfo",
        "options.reducedDebugInfo",
        "reducedDebugInfo",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "onlyShowSecureChat",
        "options.onlyShowSecureChat",
        "onlyShowSecureChat",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "saveChatDrafts",
        "options.chat.drafts",
        "saveChatDrafts",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "highContrast",
        "options.accessibility.high_contrast",
        "highContrast",
        K::Bool,
        B(false),
        false,
    ),
    def(
        "backgroundForChatOnly",
        "options.accessibility.text_background",
        "backgroundForChatOnly",
        K::BoolTextBackground,
        B(true),
        true,
    ),
    def(
        "notificationDisplayTime",
        "options.notifications.display_time",
        "notificationDisplayTime",
        K::ScaledDoubleSlider {
            min: 0.5,
            max: 10.0,
            steps: 96,
        },
        D(1.0),
        true,
    ),
    def(
        "bobView",
        "options.viewBobbing",
        "bobView",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "screenEffectScale",
        "options.screenEffectScale",
        "screenEffectScale",
        K::DoubleSlider,
        D(1.0),
        true,
    ),
    def(
        "fovEffectScale",
        "options.fovEffectScale",
        "fovEffectScale",
        K::SquaredDoubleSlider,
        D(1.0),
        true,
    ),
    def(
        "darknessEffectScale",
        "options.darknessEffectScale",
        "darknessEffectScale",
        K::SquaredDoubleSlider,
        D(1.0),
        true,
    ),
    def(
        "damageTiltStrength",
        "options.damageTiltStrength",
        "damageTiltStrength",
        K::DoubleSlider,
        D(1.0),
        true,
    ),
    def(
        "glintSpeed",
        "options.glintSpeed",
        "glintSpeed",
        K::DoubleSlider,
        D(0.5),
        true,
    ),
    def(
        "glintStrength",
        "options.glintStrength",
        "glintStrength",
        K::DoubleSlider,
        D(0.75),
        true,
    ),
    def(
        "hideLightningFlash",
        "options.hideLightningFlashes",
        "hideLightningFlashes",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "darkMojangStudiosBackground",
        "options.darkMojangStudiosBackgroundColor",
        "darkMojangStudiosBackground",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "panoramaSpeed",
        "options.accessibility.panorama_speed",
        "panoramaScrollSpeed",
        K::DoubleSlider,
        D(1.0),
        true,
    ),
    def(
        "hideSplashTexts",
        "options.hideSplashTexts",
        "hideSplashTexts",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "narratorHotkey",
        "options.accessibility.narrator_hotkey",
        "narratorHotkey",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "rotateWithMinecart",
        "options.rotateWithMinecart",
        "rotateWithMinecart",
        K::Bool,
        B(false),
        false,
    ),
    def(
        "highContrastBlockOutline",
        "options.accessibility.high_contrast_block_outline",
        "highContrastBlockOutline",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "toggleCrouch",
        "key.sneak",
        "toggleCrouch",
        K::BoolToggle,
        B(false),
        true,
    ),
    def(
        "toggleSprint",
        "key.sprint",
        "toggleSprint",
        K::BoolToggle,
        B(false),
        true,
    ),
    def(
        "toggleAttack",
        "key.attack",
        "toggleAttack",
        K::BoolToggle,
        B(false),
        true,
    ),
    def(
        "toggleUse",
        "key.use",
        "toggleUse",
        K::BoolToggle,
        B(false),
        true,
    ),
    def(
        "autoJump",
        "options.autoJump",
        "autoJump",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "sprintWindow",
        "options.sprintWindow",
        "sprintWindow",
        K::IntSlider { min: 0, max: 10 },
        I(7),
        true,
    ),
    def(
        "quitShortcuts",
        "options.quitShortcuts",
        "quitShortcuts",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "operatorItemsTab",
        "options.operatorItemsTab",
        "operatorItemsTab",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "inGameNotification",
        "options.inGameNotification",
        "inGameNotification",
        K::Bool,
        B(false),
        true,
    ),
    def(
        "allowServerListing",
        "options.allowServerListing",
        "allowServerListing",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "realmsNotifications",
        "options.realmsNotifications.button",
        "realmsNotifications",
        K::Bool,
        B(true),
        true,
    ),
    def(
        "forceUnicodeFont",
        "options.forceUnicodeFont",
        "forceUnicodeFont",
        K::Bool,
        B(false),
        false,
    ),
    def(
        "japaneseGlyphVariants",
        "options.japaneseGlyphVariants",
        "japaneseGlyphVariants",
        K::Bool,
        B(false),
        false,
    ),
    def(
        "telemetryOptInExtra",
        "options.telemetry.button",
        "telemetryOptInExtra",
        K::Bool,
        B(false),
        false,
    ),
];

pub fn option_def(id: &str) -> Option<&'static OptDef> {
    OPTION_DEFS.iter().find(|d| d.id == id)
}

/// SoundSource OG enum order: (name, caption key).
/// Storage soundCategory_<name>.
pub const SOUND_SOURCES: &[(&str, &str)] = &[
    ("master", "soundCategory.master"),
    ("music", "soundCategory.music"),
    ("record", "soundCategory.record"),
    ("weather", "soundCategory.weather"),
    ("block", "soundCategory.block"),
    ("hostile", "soundCategory.hostile"),
    ("neutral", "soundCategory.neutral"),
    ("player", "soundCategory.player"),
    ("ambient", "soundCategory.ambient"),
    ("voice", "soundCategory.voice"),
    ("ui", "soundCategory.ui"),
];

/// PlayerModelPart OG order: (id, caption key).
pub const MODEL_PARTS: &[(&str, &str)] = &[
    ("cape", "options.modelPart.cape"),
    ("jacket", "options.modelPart.jacket"),
    ("left_sleeve", "options.modelPart.left_sleeve"),
    ("right_sleeve", "options.modelPart.right_sleeve"),
    ("left_pants_leg", "options.modelPart.left_pants_leg"),
    ("right_pants_leg", "options.modelPart.right_pants_leg"),
    ("hat", "options.modelPart.hat"),
];

/// I2: OG Options.renderDistance is
/// IntRange(2, largeDistances ? 32 : 16), default 12,
/// and getEffectiveRenderDistance() is the option value
/// (min with serverRenderDistance when set; no server
/// distance in singleplayer). The G7 cap of 3 made
/// Jayson's 12-chunk setting stream/fog at 3 chunks
/// (fog end 48 blocks, grey horizon wall, water beyond
/// 3 chunks never meshed) — removed. Streaming is
/// near->far prioritized and ms-budgeted per frame
/// (platform/world.rs + android mesh drain); device
/// performance at 12+ remains Jayson's Helio G96 test.
pub const RENDER_DISTANCE_CAP: i32 = 32;

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub fov: i32,
    pub sensitivity: f64,
    pub gui_scale: i32,
    values: BTreeMap<&'static str, OptValue>,
    pub sound_volumes: [f64; 11],
    pub model_parts: [bool; 7],
    /// OG Options.cameraType session state (F5); not
    /// persisted to options.txt.
    pub camera_type: CameraType,
    pub language_code: String,
    pub resource_packs: Vec<String>,
    pub key_bindings: BTreeMap<String, String>,
}

impl Default for Options {
    fn default() -> Self {
        let mut values = BTreeMap::new();
        for d in OPTION_DEFS {
            values.insert(d.id, d.default.value());
        }
        Self {
            fov: 70,
            sensitivity: 0.5,
            gui_scale: 0,
            values,
            sound_volumes: [1.0; 11],
            model_parts: [true; 7],
            camera_type: CameraType::FirstPerson,
            language_code: "en_us".to_string(),
            resource_packs: Vec::new(),
            key_bindings: KEY_MAPPINGS
                .iter()
                .map(|k| (k.name.to_string(), k.default_key.to_string()))
                .collect(),
        }
    }
}

/// OptionInstance button message (fix batch I, OG
/// OptionInstance/CycleButton/OptionInstanceSliderButton
/// traced): cycle buttons use DisplayState.NAME_AND_VALUE
/// = CommonComponents.optionNameValue(caption, toString)
/// ("options.generic_value" "%s: %s"), so enum/bool/
/// toggle values ALWAYS carry the caption ("Clouds:
/// Fancy", "Chunk Builder: Threaded", "Particles: All",
/// "GUI Scale: Auto"). Sliders show toString(caption,
/// value) directly, whose generic/percent/pixel forms
/// already embed the caption. CaptionKey/CaptionLiteral
/// (value only, no caption prefix) is therefore correct
/// ONLY for the two sliders whose lang strings embed the
/// name themselves: chatDelay ("Chat Delay: %s
/// second(s)") and chunkSectionFadeInTime ("Chunk Fade:
/// %s second(s)").
#[derive(Clone, Debug, PartialEq)]
pub enum OptLabel {
    GenericKey(&'static str),
    /// Literal, or "\u{1}<lang-key>\u{2}<arg>" template.
    GenericLiteral(String),
    Percent(i32),
    Pixel(i32),
    CaptionKey(&'static str),
    CaptionLiteral(String),
}

impl Options {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn get(&self, id: &str) -> OptValue {
        // Legacy fields win (platform/tests may write them).
        match id {
            "fov" => return OptValue::Int(self.fov),
            "sensitivity" => return OptValue::Double(self.sensitivity),
            "guiScale" => return OptValue::Int(self.gui_scale),
            _ => {}
        }
        if let Some(v) = self.values.get(id) {
            return v.clone();
        }
        option_def(id)
            .map(|d| d.default.value())
            .unwrap_or(OptValue::Bool(false))
    }
    pub fn get_bool(&self, id: &str) -> bool {
        self.get(id).as_bool()
    }
    pub fn get_int(&self, id: &str) -> i32 {
        self.get(id).as_int()
    }
    pub fn get_double(&self, id: &str) -> f64 {
        self.get(id).as_double()
    }
    pub fn bob_view(&self) -> bool {
        self.get_bool("bobView")
    }
    pub fn render_distance(&self) -> i32 {
        self.get_int("renderDistance")
    }
    /// OG getEffectiveRenderDistance (singleplayer:
    /// the option value, IntRange-clamped 2..=32).
    pub fn effective_render_distance(&self) -> i32 {
        self.render_distance().clamp(2, RENDER_DISTANCE_CAP)
    }
    pub fn ambient_occlusion(&self) -> bool {
        self.get_bool("ambientOcclusion")
    }
    pub fn entity_shadows(&self) -> bool {
        self.get_bool("entityShadows")
    }
    /// OG Options.biomeBlendRadius: IntRange(0, 7),
    /// default 2 (video settings slider, persisted in
    /// options.txt storage order).
    pub fn biome_blend_radius(&self) -> i32 {
        self.get_int("biomeBlendRadius").clamp(0, 7)
    }
    pub fn get_camera_type(&self) -> CameraType {
        self.camera_type
    }
    pub fn set_camera_type(&mut self, camera_type: CameraType) {
        self.camera_type = camera_type;
    }
    pub fn cycle_camera_type(&mut self) -> CameraType {
        self.camera_type = self.camera_type.cycle();
        self.camera_type
    }
    pub fn gamma(&self) -> f64 {
        self.get_double("gamma")
    }
    pub fn set(&mut self, id: &str, value: OptValue) {
        let Some(d) = option_def(id) else { return };
        let value = validate(d, value);
        match id {
            "fov" => self.fov = value.as_int(),
            "sensitivity" => self.sensitivity = value.as_double(),
            "guiScale" => self.gui_scale = value.as_int(),
            _ => {}
        }
        self.values.insert(d.id, value);
    }
    pub fn cycle(&mut self, id: &str) {
        let Some(d) = option_def(id) else { return };
        if !d.enabled {
            return;
        }
        let next = match d.kind {
            K::Bool | K::BoolToggle | K::BoolTextBackground => OptValue::Bool(!self.get_bool(id)),
            K::Enum { values, .. } => {
                let cur = self.get(id);
                let idx = values
                    .iter()
                    .position(|(s, _)| *s == cur.as_str())
                    .unwrap_or(0);
                OptValue::Str(values[(idx + 1) % values.len()].0.to_string())
            }
            K::CycleInt { min, max } => {
                let cur = self.get_int(id);
                OptValue::Int(if cur >= max { min } else { cur + 1 })
            }
            _ => return,
        };
        self.set(id, next);
    }
    pub fn slider_fraction(&self, id: &str) -> f64 {
        let Some(d) = option_def(id) else { return 0.0 };
        to_slider(d, &self.get(id))
    }
    pub fn set_slider_fraction(&mut self, id: &str, fraction: f64) {
        let Some(d) = option_def(id) else { return };
        if !d.enabled || !d.kind.is_slider() {
            return;
        }
        let value = from_slider(d, fraction.clamp(0.0, 1.0));
        self.set(id, value);
    }
    pub fn sound_volume(&self, index: usize) -> f64 {
        self.sound_volumes.get(index).copied().unwrap_or(1.0)
    }
    pub fn set_sound_volume(&mut self, index: usize, fraction: f64) {
        if let Some(v) = self.sound_volumes.get_mut(index) {
            *v = fraction.clamp(0.0, 1.0);
        }
    }
    pub fn toggle_model_part(&mut self, index: usize) {
        if let Some(v) = self.model_parts.get_mut(index) {
            *v = !*v;
        }
    }
    pub fn key_binding(&self, name: &str) -> String {
        self.key_bindings
            .get(name)
            .cloned()
            .unwrap_or_else(|| "key.keyboard.unknown".to_string())
    }
    pub fn label(&self, id: &str) -> (&'static str, OptLabel) {
        let Some(d) = option_def(id) else {
            return ("", OptLabel::CaptionLiteral(String::new()));
        };
        (d.caption, label_for(d, &self.get(id)))
    }
    pub fn sound_label(&self, index: usize) -> (&'static str, OptLabel) {
        let caption = SOUND_SOURCES
            .get(index)
            .map(|s| s.1)
            .unwrap_or("soundCategory.master");
        let v = self.sound_volume(index);
        let label = if v == 0.0 {
            OptLabel::GenericKey("options.off")
        } else {
            OptLabel::Percent((v * 100.0) as i32)
        };
        (caption, label)
    }
    pub fn cycle_fov(&mut self) {
        let next = if self.fov >= 110 { 30 } else { self.fov + 10 };
        self.set("fov", OptValue::Int(next));
    }
    pub fn cycle_sensitivity(&mut self) {
        let next = if self.sensitivity >= 0.99 {
            0.0
        } else {
            (self.sensitivity + 0.1).min(1.0)
        };
        self.set("sensitivity", OptValue::Double(next));
    }
    pub fn cycle_gui_scale(&mut self) {
        self.cycle("guiScale");
    }
    pub fn fov_label(&self) -> String {
        format!("FOV: {}", self.fov)
    }
    pub fn sensitivity_label(&self) -> String {
        format!(
            "Sensitivity: {}%",
            (2.0 * self.sensitivity * 100.0).round() as i32
        )
    }
    pub fn gui_scale_label(&self) -> String {
        if self.gui_scale == 0 {
            "GUI Scale: Auto".to_string()
        } else {
            format!("GUI Scale: {}", self.gui_scale)
        }
    }

    /// options.txt entries in OG processOptions order
    /// (G2 subset). String-enum codecs are JSON-quoted;
    /// fov is the (fov-70)/40 double.
    pub fn storage_entries(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        const ORDER: &[&str] = &[
            "ambientOcclusion",
            "biomeBlendRadius",
            "chunkSectionFadeInTime",
            "cutoutLeaves",
            "enableVsync",
            "entityDistanceScaling",
            "entityShadows",
            "forceUnicodeFont",
            "japaneseGlyphVariants",
            "fov",
            "fovEffectScale",
            "darknessEffectScale",
            "glintSpeed",
            "glintStrength",
            "preferredGraphicsBackend",
            "graphicsPreset",
            "prioritizeChunkUpdates",
            "fullscreen",
            "exclusiveFullscreen",
            "gamma",
            "guiScale",
            "maxAnisotropyBit",
            "textureFiltering",
            "framerateLimit",
            "improvedFog",
            "improvedTransparency",
            "inactivityFpsLimit",
            "mipmapLevels",
            "narrator",
            "particles",
            "reducedDebugInfo",
            "cloudStatus",
            "cloudRange",
            "renderDistance",
            "simulationDistance",
            "screenEffectScale",
            "soundDevice",
            "vignette",
            "weatherRadius",
            "autoJump",
            "rotateWithMinecart",
            "operatorItemsTab",
            "autoSuggestions",
            "chatColors",
            "chatLinks",
            "chatLinksPrompt",
            "discreteMouseScroll",
            "invertMouseX",
            "invertMouseY",
            "realmsNotifications",
            "showSubtitles",
            "directionalAudio",
            "bobView",
            "toggleCrouch",
            "toggleSprint",
            "toggleAttack",
            "toggleUse",
            "sprintWindow",
            "darkMojangStudiosBackground",
            "hideLightningFlash",
            "hideSplashTexts",
            "sensitivity",
            "damageTiltStrength",
            "highContrast",
            "highContrastBlockOutline",
            "narratorHotkey",
        ];
        for id in ORDER {
            if let Some(d) = option_def(id) {
                out.push((d.storage.to_string(), encode(d, &self.get(id))));
            }
        }
        out.push((
            "resourcePacks".to_string(),
            format!(
                "[{}]",
                self.resource_packs
                    .iter()
                    .map(|p| format!("\"{p}\""))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        ));
        out.push(("lang".to_string(), self.language_code.clone()));
        const REST: &[&str] = &[
            "chatVisibility",
            "chatOpacity",
            "chatLineSpacing",
            "textBackgroundOpacity",
            "backgroundForChatOnly",
            "chatHeightFocused",
            "chatDelay",
            "chatHeightUnfocused",
            "chatScale",
            "chatWidth",
            "notificationDisplayTime",
            "mainHand",
            "attackIndicator",
            "mouseWheelSensitivity",
            "allowCursorChanges",
            "quitShortcuts",
            "hideMatchedNames",
            "showAutosaveIndicator",
            "allowServerListing",
            "inGameNotification",
            "onlyShowSecureChat",
            "saveChatDrafts",
            "panoramaSpeed",
            "telemetryOptInExtra",
            "menuBackgroundBlurriness",
            "musicToast",
            "musicFrequency",
        ];
        for id in REST {
            if let Some(d) = option_def(id) {
                out.push((d.storage.to_string(), encode(d, &self.get(id))));
            }
        }
        for k in KEY_MAPPINGS {
            out.push((format!("key_{}", k.name), self.key_binding(k.name)));
        }
        for (i, (name, _)) in SOUND_SOURCES.iter().enumerate() {
            out.push((
                format!("soundCategory_{name}"),
                java_double(self.sound_volume(i)),
            ));
        }
        for (i, (part, _)) in MODEL_PARTS.iter().enumerate() {
            out.push((format!("modelPart_{part}"), self.model_parts[i].to_string()));
        }
        out
    }

    pub fn apply_storage(&mut self, key: &str, raw: &str) -> bool {
        if key == "lang" {
            self.language_code = raw.to_string();
            return true;
        }
        if key == "resourcePacks" {
            self.resource_packs = parse_string_list(raw);
            return true;
        }
        if let Some(name) = key.strip_prefix("key_") {
            if KEY_MAPPINGS.iter().any(|k| k.name == name) {
                self.key_bindings.insert(name.to_string(), raw.to_string());
                return true;
            }
            return false;
        }
        if let Some(name) = key.strip_prefix("soundCategory_") {
            if let Some(i) = SOUND_SOURCES.iter().position(|(n, _)| *n == name) {
                if let Ok(v) = raw.parse::<f64>() {
                    self.set_sound_volume(i, v);
                }
                return true;
            }
            return false;
        }
        if let Some(part) = key.strip_prefix("modelPart_") {
            if let Some(i) = MODEL_PARTS.iter().position(|(n, _)| *n == part) {
                self.model_parts[i] = raw == "true";
                return true;
            }
            return false;
        }
        let Some(d) = OPTION_DEFS.iter().find(|d| d.storage == key) else {
            return false;
        };
        if let Some(value) = decode(d, raw) {
            self.set(d.id, value);
        }
        true
    }
}

fn validate(d: &OptDef, value: OptValue) -> OptValue {
    match d.kind {
        K::Bool | K::BoolToggle | K::BoolTextBackground => OptValue::Bool(value.as_bool()),
        K::IntSlider { min, max } | K::CycleInt { min, max } => {
            OptValue::Int(value.as_int().clamp(min, max))
        }
        K::DoubleSlider | K::SquaredDoubleSlider => {
            OptValue::Double(value.as_double().clamp(0.0, 1.0))
        }
        K::ScaledDoubleSlider { min, max, .. } => {
            OptValue::Double(value.as_double().clamp(min, max))
        }
        K::LogDoubleSlider => OptValue::Double(value.as_double().clamp(0.01, 10.0)),
        K::Enum { values, .. } | K::SliderEnum { values } => {
            if values.iter().any(|(s, _)| *s == value.as_str()) {
                value
            } else {
                d.default.value()
            }
        }
        K::FixedStr => OptValue::Str(value.as_str().to_string()),
    }
}

fn int_range_to_slider(v: i32, min: i32, max: i32) -> f64 {
    if v == min {
        0.0
    } else if v == max {
        1.0
    } else {
        (v as f64 + 0.5 - min as f64) / (max as f64 + 1.0 - min as f64)
    }
}

fn int_range_from_slider(slider: f64, min: i32, max: i32) -> i32 {
    let slider = if slider >= 1.0 { 0.99999 } else { slider };
    (slider * (max as f64 + 1.0 - min as f64) + min as f64).floor() as i32
}

fn to_slider(d: &OptDef, value: &OptValue) -> f64 {
    match d.kind {
        K::IntSlider { min, max } => int_range_to_slider(value.as_int(), min, max),
        K::DoubleSlider => value.as_double(),
        K::SquaredDoubleSlider => value.as_double().sqrt(),
        K::ScaledDoubleSlider { min, max, steps } => {
            let idx = ((value.as_double() - min) / (max - min) * (steps - 1) as f64).round() as i32;
            int_range_to_slider(idx, 0, steps - 1)
        }
        K::LogDoubleSlider => {
            let idx = (value.as_double().log10() * 100.0).floor() as i32;
            int_range_to_slider(idx, -200, 100)
        }
        K::SliderEnum { values } => {
            let idx = values
                .iter()
                .position(|(s, _)| *s == value.as_str())
                .unwrap_or(0);
            if idx == 0 {
                0.0
            } else if idx == values.len() - 1 {
                1.0
            } else {
                idx as f64 / (values.len() - 1) as f64
            }
        }
        _ => 0.0,
    }
}

fn from_slider(d: &OptDef, slider: f64) -> OptValue {
    match d.kind {
        K::IntSlider { min, max } => OptValue::Int(int_range_from_slider(slider, min, max)),
        K::DoubleSlider => OptValue::Double(slider),
        K::SquaredDoubleSlider => OptValue::Double(slider * slider),
        K::ScaledDoubleSlider { min, max, steps } => {
            let idx = int_range_from_slider(slider, 0, steps - 1);
            OptValue::Double(min + (max - min) * idx as f64 / (steps - 1) as f64)
        }
        K::LogDoubleSlider => {
            let idx = int_range_from_slider(slider, -200, 100);
            OptValue::Double(10f64.powf(idx as f64 / 100.0))
        }
        K::SliderEnum { values } => {
            let slider = if slider >= 1.0 { 0.99999 } else { slider };
            let idx = (slider * values.len() as f64).floor() as usize;
            OptValue::Str(values[idx.min(values.len() - 1)].0.to_string())
        }
        _ => d.default.value(),
    }
}

fn percent(v: f64) -> OptLabel {
    OptLabel::Percent((v * 100.0) as i32)
}
fn percent_or_off(v: f64) -> OptLabel {
    if v == 0.0 {
        OptLabel::GenericKey("options.off")
    } else {
        percent(v)
    }
}
fn templ(key: &str, arg: String) -> String {
    format!("\u{1}{key}\u{2}{arg}")
}

fn label_for(d: &OptDef, value: &OptValue) -> OptLabel {
    match d.id {
        "fov" => match value.as_int() {
            70 => OptLabel::GenericKey("options.fov.min"),
            110 => OptLabel::GenericKey("options.fov.max"),
            v => OptLabel::GenericLiteral(v.to_string()),
        },
        "sensitivity" => {
            let v = value.as_double();
            if v == 0.0 {
                OptLabel::GenericKey("options.sensitivity.min")
            } else if v == 1.0 {
                OptLabel::GenericKey("options.sensitivity.max")
            } else {
                percent(2.0 * v)
            }
        }
        "gamma" => {
            let p = (value.as_double() * 100.0) as i32;
            match p {
                0 => OptLabel::GenericKey("options.gamma.min"),
                50 => OptLabel::GenericKey("options.gamma.default"),
                100 => OptLabel::GenericKey("options.gamma.max"),
                _ => OptLabel::GenericLiteral(p.to_string()),
            }
        }
        "guiScale" => {
            if value.as_int() == 0 {
                OptLabel::GenericKey("options.guiScale.auto")
            } else {
                OptLabel::GenericLiteral(value.as_int().to_string())
            }
        }
        "renderDistance" | "simulationDistance" | "cloudRange" => {
            OptLabel::GenericLiteral(templ("options.chunks", value.as_int().to_string()))
        }
        "weatherRadius" => {
            OptLabel::GenericLiteral(templ("options.blocks", value.as_int().to_string()))
        }
        "framerateLimit" => {
            let v = value.as_double() as i32;
            if v == 260 {
                OptLabel::GenericKey("options.framerateLimit.max")
            } else {
                OptLabel::GenericLiteral(templ("options.framerate", v.to_string()))
            }
        }
        "biomeBlendRadius" => {
            let key = match value.as_int() * 2 + 1 {
                1 => "options.biomeBlendRadius.1",
                3 => "options.biomeBlendRadius.3",
                5 => "options.biomeBlendRadius.5",
                7 => "options.biomeBlendRadius.7",
                9 => "options.biomeBlendRadius.9",
                11 => "options.biomeBlendRadius.11",
                13 => "options.biomeBlendRadius.13",
                _ => "options.biomeBlendRadius.15",
            };
            OptLabel::GenericKey(key)
        }
        "mipmapLevels" | "menuBackgroundBlurriness" => {
            if value.as_int() == 0 {
                OptLabel::GenericKey("options.off")
            } else {
                OptLabel::GenericLiteral(value.as_int().to_string())
            }
        }
        "maxAnisotropyBit" => OptLabel::GenericLiteral(templ(
            "options.multiplier",
            (1 << value.as_int()).to_string(),
        )),
        "sprintWindow" => {
            if value.as_int() == 0 {
                OptLabel::GenericKey("options.off")
            } else {
                OptLabel::GenericLiteral(templ("options.value", value.as_int().to_string()))
            }
        }
        "chatOpacity" => percent(value.as_double() * 0.9 + 0.1),
        "chatScale" => {
            if value.as_double() == 0.0 {
                OptLabel::GenericKey("options.off")
            } else {
                percent(value.as_double())
            }
        }
        "chatWidth" => OptLabel::Pixel((value.as_double() * 280.0 + 40.0).floor() as i32),
        "chatHeightFocused" | "chatHeightUnfocused" => {
            OptLabel::Pixel((value.as_double() * 160.0 + 20.0).floor() as i32)
        }
        "chatDelay" => {
            let v = value.as_double();
            if v <= 0.0 {
                OptLabel::CaptionKey("options.chat.delay_none")
            } else {
                OptLabel::CaptionLiteral(templ("options.chat.delay", format!("{v:.1}")))
            }
        }
        "notificationDisplayTime" => OptLabel::GenericLiteral(templ(
            "options.multiplier",
            format!("{}", value.as_double()),
        )),
        "chunkSectionFadeInTime" => {
            let v = value.as_double();
            if v <= 0.0 {
                OptLabel::CaptionKey("options.chunkFade.none")
            } else {
                OptLabel::CaptionLiteral(templ("options.chunkFade.seconds", format!("{v:.2}")))
            }
        }
        "mouseWheelSensitivity" => OptLabel::GenericLiteral(format!("{:.2}", value.as_double())),
        "entityDistanceScaling" => percent(value.as_double()),
        "screenEffectScale"
        | "fovEffectScale"
        | "darknessEffectScale"
        | "glintSpeed"
        | "glintStrength"
        | "damageTiltStrength" => percent_or_off(value.as_double()),
        "narrator" => OptLabel::GenericKey("options.narrator.notavailable"),
        "soundDevice" => {
            if value.as_str().is_empty() {
                OptLabel::GenericKey("options.audioDevice.default")
            } else {
                OptLabel::GenericLiteral(value.as_str().to_string())
            }
        }
        "telemetryOptInExtra" => OptLabel::GenericKey("options.telemetry.state.none"),
        _ => match d.kind {
            K::Bool => OptLabel::GenericKey(if value.as_bool() {
                "options.on"
            } else {
                "options.off"
            }),
            K::BoolToggle => OptLabel::GenericKey(if value.as_bool() {
                "options.key.toggle"
            } else {
                "options.key.hold"
            }),
            K::BoolTextBackground => OptLabel::GenericKey(if value.as_bool() {
                "options.accessibility.text_background.chat"
            } else {
                "options.accessibility.text_background.everywhere"
            }),
            K::Enum { values, .. } | K::SliderEnum { values } => {
                let caption = values
                    .iter()
                    .find(|(s, _)| *s == value.as_str())
                    .map(|(_, c)| *c)
                    .unwrap_or("options.off");
                // CycleButton NAME_AND_VALUE for every
                // enum (value.caption() is value-only in
                // OG; the button prepends the caption).
                // graphicsPreset is a SliderableEnum whose
                // toString is genericValueLabel — same
                // rendered form.
                OptLabel::GenericKey(caption)
            }
            K::IntSlider { .. } | K::CycleInt { .. } => {
                OptLabel::GenericLiteral(value.as_int().to_string())
            }
            K::DoubleSlider
            | K::SquaredDoubleSlider
            | K::ScaledDoubleSlider { .. }
            | K::LogDoubleSlider => percent(value.as_double()),
            K::FixedStr => OptLabel::GenericLiteral(value.as_str().to_string()),
        },
    }
}

pub fn java_double(v: f64) -> String {
    let s = format!("{v}");
    if s.contains('.') || s.contains('e') || s.contains("inf") || s.contains("NaN") {
        s
    } else {
        format!("{s}.0")
    }
}

fn encode(d: &OptDef, value: &OptValue) -> String {
    if d.id == "fov" {
        return java_double((value.as_int() as f64 - 70.0) / 40.0);
    }
    match d.kind {
        K::Bool | K::BoolToggle | K::BoolTextBackground => value.as_bool().to_string(),
        K::IntSlider { .. } | K::CycleInt { .. } => value.as_int().to_string(),
        K::DoubleSlider
        | K::SquaredDoubleSlider
        | K::ScaledDoubleSlider { .. }
        | K::LogDoubleSlider => java_double(value.as_double()),
        K::Enum { values, int_codec } => {
            if int_codec {
                values
                    .iter()
                    .position(|(s, _)| *s == value.as_str())
                    .unwrap_or(0)
                    .to_string()
            } else {
                format!("\"{}\"", value.as_str())
            }
        }
        K::SliderEnum { .. } | K::FixedStr => {
            format!("\"{}\"", value.as_str())
        }
    }
}

fn decode(d: &OptDef, raw: &str) -> Option<OptValue> {
    let raw = raw.trim();
    if d.id == "fov" {
        return raw
            .parse::<f64>()
            .ok()
            .map(|v| OptValue::Int((v * 40.0 + 70.0) as i32));
    }
    match d.kind {
        K::Bool | K::BoolToggle | K::BoolTextBackground => Some(OptValue::Bool(raw == "true")),
        K::IntSlider { .. } | K::CycleInt { .. } => raw.parse::<i32>().ok().map(OptValue::Int),
        K::DoubleSlider
        | K::SquaredDoubleSlider
        | K::ScaledDoubleSlider { .. }
        | K::LogDoubleSlider => {
            if raw == "true" {
                Some(OptValue::Double(1.0))
            } else if raw == "false" {
                Some(OptValue::Double(0.0))
            } else {
                raw.parse::<f64>().ok().map(OptValue::Double)
            }
        }
        K::Enum { values, int_codec } => {
            if int_codec {
                raw.parse::<usize>()
                    .ok()
                    .and_then(|i| values.get(i))
                    .map(|(s, _)| OptValue::Str(s.to_string()))
            } else {
                Some(OptValue::Str(raw.trim_matches('"').to_string()))
            }
        }
        K::SliderEnum { .. } | K::FixedStr => {
            Some(OptValue::Str(raw.trim_matches('"').to_string()))
        }
    }
}

fn parse_string_list(raw: &str) -> Vec<String> {
    let inner = raw.trim().trim_start_matches('[').trim_end_matches(']');
    if inner.trim().is_empty() {
        return Vec::new();
    }
    inner
        .split(',')
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
