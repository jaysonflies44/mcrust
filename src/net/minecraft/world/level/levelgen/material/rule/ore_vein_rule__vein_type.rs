//! Port of `net/minecraft/world/level/levelgen/material/rule/OreVeinRule$VeinType`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::material::rule::block_rule::MaterialBlockState;
use crate::net::minecraft::world::level::levelgen::material::rule::ore_vein_rule::OreVeinRule;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VeinType {
    Copper,
    Iron,
}

impl VeinType {
    pub fn ore_block(&self) -> MaterialBlockState {
        MaterialBlockState::new(Identifier::with_default_namespace(match self {
            VeinType::Copper => "copper_ore",
            VeinType::Iron => "deepslate_iron_ore",
        }))
    }

    pub fn raw_ore_block(&self) -> MaterialBlockState {
        MaterialBlockState::new(Identifier::with_default_namespace(match self {
            VeinType::Copper => "raw_copper_block",
            VeinType::Iron => "raw_iron_block",
        }))
    }

    pub fn filler_block(&self) -> MaterialBlockState {
        MaterialBlockState::new(Identifier::with_default_namespace(match self {
            VeinType::Copper => "granite",
            VeinType::Iron => "tuff",
        }))
    }

    pub fn min_y(&self) -> i32 {
        match self {
            VeinType::Copper => 0,
            VeinType::Iron => -60,
        }
    }

    pub fn max_y(&self) -> i32 {
        match self {
            VeinType::Copper => 50,
            VeinType::Iron => -8,
        }
    }

    pub fn create(
        &self,
        density: Rc<dyn DensityFunction>,
        richness: Rc<dyn DensityFunction>,
        filler_gap: Rc<dyn DensityFunction>,
    ) -> OreVeinRule {
        OreVeinRule::new(
            self.ore_block(),
            self.raw_ore_block(),
            self.filler_block(),
            0.02,
            density,
            richness,
            filler_gap,
        )
    }
}
