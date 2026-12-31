//! Port of `net.minecraft.client.gui.screens.LevelLoadingScreen`
//! (26.4.1, decompiled individually + JAR-checked, H GUI fix).
//!
//! OG extractRenderState: centred chunk-status grid of 2x2
//! squares (size 2, margin 0, diameter = radius*2+1, centred
//! on width/2,height/2), title `multiplayer.downloadingTerrain`
//! ("Loading terrain...") centred at
//! textTop = height/2 - radius*2 - 27 (or height/2 - 50 with
//! no status view), then, when progress exists, a 200x2 bar at
//! (width/2-100, textTop+12): black (-16777216) track, green
//! (-16711936 = 0xFF00FF00) fill of round(progress*200).
//! Background (Reason OTHER): panorama + blur + menu_background
//! tiled 32 (Screen.extractMenuBackgroundTexture); McRust draws
//! its dirt-under-menu_background substitute when no panorama
//! faces are cached (stated, gui.rs). No terminal log: that is
//! McRust's download screen only.
//!
//! McRust has no server ChunkLoadStatusView; the grid is fed
//! the real generator stage counts (terrain/decorating chunk
//! N/total in generation order, lighting, done) parsed from
//! the progress status, mapped to the OG ChunkStatus colours.
//! That mapping is stated glue, not claimed OG server state.

/// OG DOWNLOADING_TERRAIN_TEXT lang key.
pub const TITLE_KEY: &str = "multiplayer.downloadingTerrain";
/// OG PROGRESS_BAR_WIDTH.
pub const PROGRESS_BAR_WIDTH: i32 = 200;
pub const PROGRESS_BAR_HEIGHT: i32 = 2;
/// OG extractChunksForRendering cell size / margin.
pub const CELL_SIZE: i32 = 2;
pub const CELL_MARGIN: i32 = 0;
/// OG bar colours (ARGB ints).
pub const BAR_TRACK_ARGB: i32 = -16777216;
pub const BAR_FILL_ARGB: i32 = -16711936;

/// OG COLORS map (ChunkStatus -> RGB int), exact values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkStatus {
    Empty,
    StructureStarts,
    StructureReferences,
    NoiseBiomes,
    Biomes,
    Terrain,
    Features,
    InitializeLight,
    Light,
    Spawn,
    Full,
}

impl ChunkStatus {
    pub fn color_rgb(self) -> u32 {
        match self {
            ChunkStatus::Empty => 5526612,
            ChunkStatus::StructureStarts => 10066329,
            ChunkStatus::StructureReferences => 6250897,
            ChunkStatus::NoiseBiomes => 8434258,
            ChunkStatus::Biomes => 2254370,
            ChunkStatus::Terrain => 3159410,
            ChunkStatus::Features => 2213376,
            ChunkStatus::InitializeLight => 13421772,
            ChunkStatus::Light => 16769184,
            ChunkStatus::Spawn => 15884384,
            ChunkStatus::Full => 16777215,
        }
    }
}

/// Real generator stage parsed from the McRust progress
/// status strings produced by platform::world (chunk counts
/// are the generator's own, in row-major generation order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenStage {
    /// No chunk counts yet (loading data / unknown).
    Preparing,
    Terrain {
        done: i32,
        total: i32,
    },
    Decorating {
        done: i32,
        total: i32,
    },
    Lighting {
        total: i32,
    },
    Done,
}

pub fn parse_gen_stage(status: &str) -> GenStage {
    let count = |s: &str| -> Option<(i32, i32)> {
        let (a, b) = s.rsplit_once(' ')?.1.split_once('/')?;
        Some((a.parse().ok()?, b.parse().ok()?))
    };
    if status.starts_with("generating terrain chunk") {
        if let Some((done, total)) = count(status) {
            return GenStage::Terrain { done, total };
        }
    }
    if status.starts_with("decorating chunk") {
        if let Some((done, total)) = count(status) {
            return GenStage::Decorating { done, total };
        }
    }
    if let Some(rest) = status.strip_prefix("lighting ") {
        if let Some(total) = rest
            .strip_suffix(" chunks")
            .and_then(|n| n.parse::<i32>().ok())
        {
            return GenStage::Lighting { total };
        }
    }
    if status == "done" || status.starts_with("saving") {
        return GenStage::Done;
    }
    GenStage::Preparing
}

/// Radius implied by a square chunk total (2r+1)^2, if exact.
pub fn radius_for_total(total: i32) -> Option<i32> {
    let diameter = (total as f64).sqrt() as i32;
    if diameter > 0 && diameter * diameter == total && diameter % 2 == 1 {
        Some((diameter - 1) / 2)
    } else {
        None
    }
}

/// Per-cell status in row-major (z rows, x columns) order,
/// the generator's own completion order: finished terrain
/// cells are TERRAIN, decorated cells FEATURES, lighting
/// turns the whole grid LIGHT, done is FULL, the rest EMPTY.
pub fn cell_statuses(stage: GenStage) -> Vec<ChunkStatus> {
    match stage {
        GenStage::Preparing => Vec::new(),
        GenStage::Terrain { done, total } => (0..total)
            .map(|i| {
                if i < done {
                    ChunkStatus::Terrain
                } else {
                    ChunkStatus::Empty
                }
            })
            .collect(),
        GenStage::Decorating { done, total } => (0..total)
            .map(|i| {
                if i < done {
                    ChunkStatus::Features
                } else {
                    ChunkStatus::Terrain
                }
            })
            .collect(),
        GenStage::Lighting { total } => vec![ChunkStatus::Light; total.max(0) as usize],
        GenStage::Done => Vec::new(),
    }
}

/// One drawn grid cell (gui x, y, status).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellDraw {
    pub x: i32,
    pub y: i32,
    pub status: ChunkStatus,
}

/// OG layout result for one frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub text_top: i32,
    /// (x, y, width, height, fill_width) when progress exists.
    pub bar: Option<(i32, i32, i32, i32, i32)>,
    pub cells: Vec<CellDraw>,
}

/// OG extractRenderState geometry. `progress` is the real
/// fraction (None = no bar, OG hasProgress false); the grid
/// is present only when real chunk counts are known.
pub fn layout(width: i32, height: i32, stage: GenStage, progress: Option<f32>) -> Layout {
    let x_center = width / 2;
    let y_center = height / 2;
    let statuses = cell_statuses(stage);
    let radius = match stage {
        GenStage::Terrain { total, .. }
        | GenStage::Decorating { total, .. }
        | GenStage::Lighting { total } => radius_for_total(total),
        _ => None,
    };
    let (text_top, cells) = match radius {
        Some(radius) if !statuses.is_empty() => {
            // extractChunksForRendering(size 2, margin 0).
            let cell = CELL_SIZE + CELL_MARGIN;
            let diameter = radius * 2 + 1;
            let total_width = diameter * cell - CELL_MARGIN;
            let x_start = x_center - total_width / 2;
            let y_start = y_center - total_width / 2;
            let mut cells = Vec::with_capacity(statuses.len());
            for x in 0..diameter {
                for z in 0..diameter {
                    // Generator order is row-major (z outer);
                    // OG iterates x outer over its status view.
                    let index = (z * diameter + x) as usize;
                    if let Some(&status) = statuses.get(index) {
                        cells.push(CellDraw {
                            x: x_start + x * cell,
                            y: y_start + z * cell,
                            status,
                        });
                    }
                }
            }
            (y_center - radius * 2 - 9 * 3, cells)
        }
        _ => (y_center - 50, Vec::new()),
    };
    let bar = progress.map(|p| {
        (
            x_center - PROGRESS_BAR_WIDTH / 2,
            text_top + 9 + 3,
            PROGRESS_BAR_WIDTH,
            PROGRESS_BAR_HEIGHT,
            (p.clamp(0.0, 1.0) * PROGRESS_BAR_WIDTH as f32).round() as i32,
        )
    });
    Layout {
        text_top,
        bar,
        cells,
    }
}
