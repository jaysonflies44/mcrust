//! Port of `net/minecraft/world/level/material/Fluid`
//! (and `Fluid$Properties`, `FogType`) — G9, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower) + JAR-checked
//! 2026-12-31 (tools/evidence_g9.py). The OG abstract class
//! and Properties builder collapse to this enum with the exact
//! per-fluid property values from `Fluids.java`; behaviour
//! dispatch lives in `fluid_state.rs` / `flowing_fluid.rs` /
//! `water_fluid.rs` / `empty_fluid.rs` / `lava_fluid.rs`
//! (G10: lava physics/rendering/bucket/worldgen real).
//! Deferred: drip particle/sound playback (no audio/particle
//! system), intrusive holder, FLUID_STATE_REGISTRY global
//! ids (state identity is by value here).

/// OG `net/minecraft/world/level/material/FogType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FogType {
    None,
    Water,
    Lava,
}

/// OG `Fluid.Properties` values for one registered fluid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Properties {
    /// Bucket item registry id (ItemIds); air (0) for empty.
    pub bucket_item_id: i32,
    pub explosion_resistance: f32,
    pub random_ticking: bool,
    pub drag: f32,
    pub fog_type: FogType,
    pub use_camera_position_for_fog_detection: bool,
    pub fall_distance_multiplier: f32,
    pub dripstone_transfer_probability: Option<f64>,
    pub pathfindable: bool,
}

impl Properties {
    /// OG `Fluid.Properties.of()` defaults.
    pub const fn of() -> Self {
        Properties {
            bucket_item_id: 0,
            explosion_resistance: 0.0,
            random_ticking: false,
            drag: 1.0,
            fog_type: FogType::None,
            use_camera_position_for_fog_detection: false,
            fall_distance_multiplier: 0.0,
            dripstone_transfer_probability: None,
            pathfindable: false,
        }
    }
}

/// One registered fluid (OG `Fluid` subclass instance).
/// Registry order is `Fluids.java` field order:
/// EMPTY 0, WATER 1, LAVA 2 (FluidIds empty/water/lava).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fluid {
    Empty,
    Water,
    Lava,
}

impl Fluid {
    pub const VALUES: [Fluid; 3] = [Fluid::Empty, Fluid::Water, Fluid::Lava];

    pub fn registry_id(self) -> i32 {
        self as i32
    }

    pub fn name(self) -> &'static str {
        match self {
            Fluid::Empty => "empty",
            Fluid::Water => "water",
            Fluid::Lava => "lava",
        }
    }

    pub fn by_name(name: &str) -> Option<Fluid> {
        Fluid::VALUES.into_iter().find(|f| f.name() == name)
    }

    /// Exact `Fluids.java` property chains. Bucket item ids
    /// are the OG item registry ids (bucket 1151,
    /// water_bucket 1152, lava_bucket 1153; items.rs).
    pub fn properties(self) -> Properties {
        match self {
            // new EmptyFluid(Fluid.Properties.of())
            Fluid::Empty => Properties::of(),
            Fluid::Water => Properties {
                bucket_item_id: 1152,
                explosion_resistance: 100.0,
                random_ticking: false,
                drag: 0.8,
                fog_type: FogType::Water,
                use_camera_position_for_fog_detection: true,
                fall_distance_multiplier: 0.0,
                dripstone_transfer_probability: Some(0.17578125),
                pathfindable: true,
            },
            Fluid::Lava => Properties {
                bucket_item_id: 1153,
                explosion_resistance: 100.0,
                random_ticking: true,
                drag: 0.5,
                fog_type: FogType::Lava,
                use_camera_position_for_fog_detection: false,
                fall_distance_multiplier: 0.5,
                dripstone_transfer_probability: Some(0.05859375),
                pathfindable: false,
            },
        }
    }

    pub fn is_empty(self) -> bool {
        self == Fluid::Empty
    }

    pub fn is_randomly_ticking(self) -> bool {
        self.properties().random_ticking
    }

    pub fn get_drag(self) -> f32 {
        self.properties().drag
    }

    pub fn get_fog_type(self) -> FogType {
        self.properties().fog_type
    }

    pub fn get_fall_distance_multiplier(self) -> f32 {
        self.properties().fall_distance_multiplier
    }

    pub fn get_explosion_resistance(self) -> f32 {
        self.properties().explosion_resistance
    }

    pub fn is_pathfindable(self) -> bool {
        self.properties().pathfindable
    }

    /// OG `getTickDelay`: WaterFluid 5; LavaFluid 30 in
    /// the overworld (fast_lava=false, lava_fluid.rs);
    /// EmptyFluid 0.
    pub fn get_tick_delay(self) -> i32 {
        match self {
            Fluid::Water => super::water_fluid::TICK_DELAY,
            Fluid::Lava => super::lava_fluid::TICK_DELAY,
            Fluid::Empty => 0,
        }
    }

    /// OG `getFlowScale`: WaterFluid 0.014; LavaFluid
    /// overworld slow scale 0.0023333333333333335; base 0.
    pub fn get_flow_scale(self) -> f64 {
        match self {
            Fluid::Water => super::water_fluid::FLOW_SCALE,
            Fluid::Lava => super::lava_fluid::FLOW_SCALE,
            Fluid::Empty => 0.0,
        }
    }
}
