//! Port of `net/minecraft/world/level/levelgen/material/rule/OreVeinRule`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::rule::block_rule::MaterialBlockState;
use crate::net::minecraft::world::level::levelgen::material::rule::material_rule::MaterialRule;
use crate::net::minecraft::world::level::levelgen::material::rule::rule_evaluator::RuleEvaluator;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::DensityFunction;
use crate::net::minecraft::world::level::levelgen::material::material_rules__density_getter::DensityGetter;
use crate::net::minecraft::world::level::levelgen::positional_random_factory::PositionalRandomFactory;

pub const VEININESS_THRESHOLD: f32 = 0.4;
pub const EDGE_ROUNDOFF_BEGIN: i32 = 20;
pub const MAX_EDGE_ROUNDOFF: f32 = 0.2;
pub const VEIN_SOLIDNESS: f32 = 0.7;
pub const MIN_RICHNESS: f32 = 0.1;
pub const MAX_RICHNESS: f32 = 0.3;
pub const MAX_RICHNESS_THRESHOLD: f32 = 0.6;
pub const SKIP_ORE_IF_GAP_NOISE_IS_BELOW: f32 = -0.3;

pub struct OreVeinRule {
    pub ore_block: Rc<MaterialBlockState>,
    pub raw_ore_block: Rc<MaterialBlockState>,
    pub filler_block: Rc<MaterialBlockState>,
    pub raw_ore_chance: f32,
    pub density: Rc<dyn DensityFunction>,
    pub richness: Rc<dyn DensityFunction>,
    pub filler_gap: Rc<dyn DensityFunction>,
}

impl OreVeinRule {
    #[allow(clippy::too_many_arguments)] // record components
    pub fn new(
        ore_block: MaterialBlockState,
        raw_ore_block: MaterialBlockState,
        filler_block: MaterialBlockState,
        raw_ore_chance: f32,
        density: Rc<dyn DensityFunction>,
        richness: Rc<dyn DensityFunction>,
        filler_gap: Rc<dyn DensityFunction>,
    ) -> OreVeinRule {
        OreVeinRule {
            ore_block: Rc::new(ore_block),
            raw_ore_block: Rc::new(raw_ore_block),
            filler_block: Rc::new(filler_block),
            raw_ore_chance,
            density,
            richness,
            filler_gap,
        }
    }
}

impl MaterialRule for OreVeinRule {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn RuleEvaluator> {
        let (density_sampler, richness_sampler, filler_gap_sampler, random_factory) = {
            let mut context_ref = context.borrow_mut();
            (
                context_ref.get_densities_in_chunk(&self.density, true),
                context_ref.get_densities_in_chunk(&self.richness, true),
                context_ref.get_densities_in_chunk(&self.filler_gap, false),
                context_ref
                    .get_or_create_random_factory(&Identifier::with_default_namespace("ore")),
            )
        };
        Rc::new(Evaluator {
            context: context.clone(),
            density_sampler,
            richness_sampler,
            filler_gap_sampler,
            random_factory,
            ore_block: self.ore_block.clone(),
            raw_ore_block: self.raw_ore_block.clone(),
            filler_block: self.filler_block.clone(),
            raw_ore_chance: self.raw_ore_chance,
        })
    }
}

struct Evaluator {
    context: Rc<RefCell<MaterialRuleContext>>,
    density_sampler: Rc<dyn DensityGetter>,
    richness_sampler: Rc<dyn DensityGetter>,
    filler_gap_sampler: Rc<dyn DensityGetter>,
    random_factory: Rc<dyn PositionalRandomFactory>,
    ore_block: Rc<MaterialBlockState>,
    raw_ore_block: Rc<MaterialBlockState>,
    filler_block: Rc<MaterialBlockState>,
    raw_ore_chance: f32,
}

impl RuleEvaluator for Evaluator {
    fn try_apply(
        &self,
        block_x: i32,
        block_y: i32,
        block_z: i32,
    ) -> Option<Rc<MaterialBlockState>> {
        let context = self.context.borrow();
        let density = self.density_sampler.get(&context);
        if density <= 0.0 {
            return None;
        }
        let mut random = self.random_factory.at_xyz(block_x, block_y, block_z);
        if random.next_float() > density {
            return None;
        }
        let richness = self.richness_sampler.get(&context);
        if random.next_float() < richness && self.filler_gap_sampler.get(&context) < 0.0 {
            if random.next_float() < self.raw_ore_chance {
                Some(self.raw_ore_block.clone())
            } else {
                Some(self.ore_block.clone())
            }
        } else {
            Some(self.filler_block.clone())
        }
    }
}
