//! Port of `net/minecraft/world/level/material/MapColor` — C1,
//! TESTED_PARTIAL. Decompiled individually and bytecode-checked
//! 2026-12-30 (constant-pool ints verified for starter colors).
//! All 62 constants (id 0..=61) with exact OG `col` values.
//! Deferred: DYE_TO_DEFAULT_COLOR / DYE_TO_TERRACOTTA_COLOR
//! ColorCollections, calculateARGBColor (ARGB scaling; Brightness
//! modifiers not yet traced), getColorFromPackedId.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MapColor {
    pub id: i32,
    pub col: i32,
}

const fn mc(id: i32, col: i32) -> MapColor {
    MapColor { id, col }
}

pub const NONE: MapColor = mc(0, 0);
pub const GRASS: MapColor = mc(1, 8368696);
pub const SAND: MapColor = mc(2, 16247203);
pub const WOOL: MapColor = mc(3, 13092807);
pub const FIRE: MapColor = mc(4, 16711680);
pub const ICE: MapColor = mc(5, 10526975);
pub const METAL: MapColor = mc(6, 10987431);
pub const PLANT: MapColor = mc(7, 31744);
pub const SNOW: MapColor = mc(8, 16777215);
pub const CLAY: MapColor = mc(9, 10791096);
pub const DIRT: MapColor = mc(10, 9923917);
pub const STONE: MapColor = mc(11, 7368816);
pub const WATER: MapColor = mc(12, 4210943);
pub const WOOD: MapColor = mc(13, 9402184);
pub const QUARTZ: MapColor = mc(14, 16776437);
pub const COLOR_ORANGE: MapColor = mc(15, 14188339);
pub const COLOR_MAGENTA: MapColor = mc(16, 11685080);
pub const COLOR_LIGHT_BLUE: MapColor = mc(17, 6724056);
pub const COLOR_YELLOW: MapColor = mc(18, 15066419);
pub const COLOR_LIGHT_GREEN: MapColor = mc(19, 8375321);
pub const COLOR_PINK: MapColor = mc(20, 15892389);
pub const COLOR_GRAY: MapColor = mc(21, 5000268);
pub const COLOR_LIGHT_GRAY: MapColor = mc(22, 10066329);
pub const COLOR_CYAN: MapColor = mc(23, 5013401);
pub const COLOR_PURPLE: MapColor = mc(24, 8339378);
pub const COLOR_BLUE: MapColor = mc(25, 3361970);
pub const COLOR_BROWN: MapColor = mc(26, 6704179);
pub const COLOR_GREEN: MapColor = mc(27, 6717235);
pub const COLOR_RED: MapColor = mc(28, 10040115);
pub const COLOR_BLACK: MapColor = mc(29, 1644825);
pub const GOLD: MapColor = mc(30, 16445005);
pub const DIAMOND: MapColor = mc(31, 6085589);
pub const LAPIS: MapColor = mc(32, 4882687);
pub const EMERALD: MapColor = mc(33, 55610);
pub const PODZOL: MapColor = mc(34, 8476209);
pub const NETHER: MapColor = mc(35, 7340544);
pub const TERRACOTTA_WHITE: MapColor = mc(36, 13742497);
pub const TERRACOTTA_ORANGE: MapColor = mc(37, 10441252);
pub const TERRACOTTA_MAGENTA: MapColor = mc(38, 9787244);
pub const TERRACOTTA_LIGHT_BLUE: MapColor = mc(39, 7367818);
pub const TERRACOTTA_YELLOW: MapColor = mc(40, 12223780);
pub const TERRACOTTA_LIGHT_GREEN: MapColor = mc(41, 6780213);
pub const TERRACOTTA_PINK: MapColor = mc(42, 10505550);
pub const TERRACOTTA_GRAY: MapColor = mc(43, 3746083);
pub const TERRACOTTA_LIGHT_GRAY: MapColor = mc(44, 8874850);
pub const TERRACOTTA_CYAN: MapColor = mc(45, 5725276);
pub const TERRACOTTA_PURPLE: MapColor = mc(46, 8014168);
pub const TERRACOTTA_BLUE: MapColor = mc(47, 4996700);
pub const TERRACOTTA_BROWN: MapColor = mc(48, 4993571);
pub const TERRACOTTA_GREEN: MapColor = mc(49, 5001770);
pub const TERRACOTTA_RED: MapColor = mc(50, 9321518);
pub const TERRACOTTA_BLACK: MapColor = mc(51, 2430480);
pub const CRIMSON_NYLIUM: MapColor = mc(52, 12398641);
pub const CRIMSON_STEM: MapColor = mc(53, 9715553);
pub const CRIMSON_HYPHAE: MapColor = mc(54, 6035741);
pub const WARPED_NYLIUM: MapColor = mc(55, 1474182);
pub const WARPED_STEM: MapColor = mc(56, 3837580);
pub const WARPED_HYPHAE: MapColor = mc(57, 5647422);
pub const WARPED_WART_BLOCK: MapColor = mc(58, 1356933);
pub const DEEPSLATE: MapColor = mc(59, 6579300);
pub const RAW_IRON: MapColor = mc(60, 14200723);
pub const GLOW_LICHEN: MapColor = mc(61, 8365974);

const ALL: [MapColor; 62] = [
    NONE,
    GRASS,
    SAND,
    WOOL,
    FIRE,
    ICE,
    METAL,
    PLANT,
    SNOW,
    CLAY,
    DIRT,
    STONE,
    WATER,
    WOOD,
    QUARTZ,
    COLOR_ORANGE,
    COLOR_MAGENTA,
    COLOR_LIGHT_BLUE,
    COLOR_YELLOW,
    COLOR_LIGHT_GREEN,
    COLOR_PINK,
    COLOR_GRAY,
    COLOR_LIGHT_GRAY,
    COLOR_CYAN,
    COLOR_PURPLE,
    COLOR_BLUE,
    COLOR_BROWN,
    COLOR_GREEN,
    COLOR_RED,
    COLOR_BLACK,
    GOLD,
    DIAMOND,
    LAPIS,
    EMERALD,
    PODZOL,
    NETHER,
    TERRACOTTA_WHITE,
    TERRACOTTA_ORANGE,
    TERRACOTTA_MAGENTA,
    TERRACOTTA_LIGHT_BLUE,
    TERRACOTTA_YELLOW,
    TERRACOTTA_LIGHT_GREEN,
    TERRACOTTA_PINK,
    TERRACOTTA_GRAY,
    TERRACOTTA_LIGHT_GRAY,
    TERRACOTTA_CYAN,
    TERRACOTTA_PURPLE,
    TERRACOTTA_BLUE,
    TERRACOTTA_BROWN,
    TERRACOTTA_GREEN,
    TERRACOTTA_RED,
    TERRACOTTA_BLACK,
    CRIMSON_NYLIUM,
    CRIMSON_STEM,
    CRIMSON_HYPHAE,
    WARPED_NYLIUM,
    WARPED_STEM,
    WARPED_HYPHAE,
    WARPED_WART_BLOCK,
    DEEPSLATE,
    RAW_IRON,
    GLOW_LICHEN,
];

impl MapColor {
    /// `byId(id)`: MATERIAL_COLORS has length 64; ids 62/63 are null in
    /// Java and byIdUnsafe falls back to NONE.
    pub fn by_id(id: i32) -> MapColor {
        if !(0..64).contains(&id) {
            panic!("material id ({id}) must be less than size (64)");
        }
        ALL.get(id as usize).copied().unwrap_or(NONE)
    }

    /// `getPackedId(brightness)`: `(byte)(id << 2 | brightness.id & 3)`.
    pub fn get_packed_id(self, brightness_id: i32) -> i8 {
        (self.id << 2 | brightness_id & 3) as i8
    }
}
