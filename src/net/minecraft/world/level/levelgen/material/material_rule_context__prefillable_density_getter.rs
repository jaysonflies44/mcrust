//! Port of
//! `.../material/MaterialRuleContext$PrefillableDensityGetter` —
//! C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.

use std::cell::RefCell;

use crate::net::minecraft::world::level::levelgen::densityfunction::density_buffer::DensityBuffer;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler__bound::Bound;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_volume::DensityVolume;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::material_rules__density_getter::DensityGetter;

pub struct PrefillableDensityGetter {
    sampler: Bound,
    is_2d: bool,
    prefill_volume: DensityVolume,
    prefill_buffer: RefCell<Option<DensityBuffer>>,
    last_update: RefCell<i64>,
    last_value: RefCell<f32>,
}

impl PrefillableDensityGetter {
    pub fn new(
        sampler: Bound,
        is_2d: bool,
        prefill_volume: DensityVolume,
        context: &MaterialRuleContext,
    ) -> PrefillableDensityGetter {
        let last_update = if is_2d {
            context.last_update_xz()
        } else {
            context.last_update_y()
        };
        PrefillableDensityGetter {
            sampler,
            is_2d,
            prefill_volume,
            prefill_buffer: RefCell::new(None),
            last_update: RefCell::new(last_update),
            last_value: RefCell::new(0.0),
        }
    }

    pub fn prefill_if_needed(&self) {
        let mut buffer = self.prefill_buffer.borrow_mut();
        if buffer.is_none() {
            let mut created = DensityBuffer::create_unpooled(self.prefill_volume.size());
            self.sampler
                .sample_volume(&mut created, &self.prefill_volume);
            *buffer = Some(created);
        }
    }
}

impl DensityGetter for PrefillableDensityGetter {
    fn get(&self, context: &MaterialRuleContext) -> f32 {
        if let Some(buffer) = self.prefill_buffer.borrow().as_ref() {
            let block_y = if self.is_2d { 0 } else { context.block_y() };
            let index =
                self.prefill_volume
                    .index_of_block(context.block_x(), block_y, context.block_z());
            if index != -1 {
                return buffer.get(index as usize);
            }
        }
        let new_update = if self.is_2d {
            context.last_update_xz()
        } else {
            context.last_update_y()
        };
        if new_update != *self.last_update.borrow() {
            *self.last_update.borrow_mut() = new_update;
            *self.last_value.borrow_mut() =
                self.sampler
                    .sample_value(context.block_x(), context.block_y(), context.block_z());
        }
        *self.last_value.borrow()
    }
}
