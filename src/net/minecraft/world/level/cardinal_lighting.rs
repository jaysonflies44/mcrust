//! Port of `net/minecraft/world/level/CardinalLighting` — C5
//! (workstream B), TESTED_PARTIAL (see tests/c5_meshing.rs).
//!
//! Decompiled individually 2026-12-30
//! (research/decompiled/primary/net/minecraft/world/level/
//! CardinalLighting.java): a record of six per-face brightness
//! factors with `DEFAULT = (0.5, 1.0, 0.8, 0.8, 0.6, 0.6)` and
//! `NETHER = (0.9, 0.9, 0.8, 0.8, 0.6, 0.6)`, plus a nested
//! `Type` enum (StringRepresentable + Codec) selecting between
//! them. The `Type` enum and its codec are deferred (dimension
//! types / serialization land with their owning tasks); the
//! record fields, both constants and `byFace` are ported here.

use crate::net::minecraft::core::direction::Direction;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardinalLighting {
    pub down: f32,
    pub up: f32,
    pub north: f32,
    pub south: f32,
    pub west: f32,
    pub east: f32,
}

impl CardinalLighting {
    /// `CardinalLighting.DEFAULT` (overworld).
    pub const DEFAULT: CardinalLighting = CardinalLighting {
        down: 0.5,
        up: 1.0,
        north: 0.8,
        south: 0.8,
        west: 0.6,
        east: 0.6,
    };

    /// `CardinalLighting.NETHER`.
    pub const NETHER: CardinalLighting = CardinalLighting {
        down: 0.9,
        up: 0.9,
        north: 0.8,
        south: 0.8,
        west: 0.6,
        east: 0.6,
    };

    /// `byFace(direction)`.
    pub fn by_face(&self, direction: Direction) -> f32 {
        match direction {
            Direction::Down => self.down,
            Direction::Up => self.up,
            Direction::North => self.north,
            Direction::South => self.south,
            Direction::West => self.west,
            Direction::East => self.east,
        }
    }
}
