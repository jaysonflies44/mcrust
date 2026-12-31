//! Port of `net/minecraft/world/level/levelgen/placement/CaveSurface`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use crate::net::minecraft::core::direction::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CaveSurface {
    Ceiling,
    Floor,
}

impl CaveSurface {
    pub fn values() -> [CaveSurface; 2] {
        [CaveSurface::Ceiling, CaveSurface::Floor]
    }

    pub fn get_direction(&self) -> Direction {
        match self {
            CaveSurface::Ceiling => Direction::Up,
            CaveSurface::Floor => Direction::Down,
        }
    }

    pub fn get_y(&self) -> i32 {
        match self {
            CaveSurface::Ceiling => 1,
            CaveSurface::Floor => -1,
        }
    }

    pub fn get_serialized_name(&self) -> &'static str {
        match self {
            CaveSurface::Ceiling => "ceiling",
            CaveSurface::Floor => "floor",
        }
    }

    pub fn by_serialized_name(name: &str) -> Option<CaveSurface> {
        CaveSurface::values()
            .into_iter()
            .find(|surface| surface.get_serialized_name() == name)
    }
}
