//! Port of
//! `net/minecraft/world/level/levelgen/densityfunction/op/BinaryFunction`
//! — C3a, TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0)
//! and bytecode-checked 2026-12-30.
//!
//! Compile dispatch (traced from BinaryFunction + BinaryFunction$Type):
//! constant specialisations per type; mul/div with a constant side
//! compile to ConstMul (div by constant = mul by `1.0F / value`);
//! min/max return one side directly when the ranges do not overlap
//! (OG logs a warning there; value-identical given exact ranges);
//! otherwise the general sampler, with Min/Max carrying the right
//! range bound for their shortcut. Children compile through
//! `CompileContext::compile` (sharing adaptation, see CompileContext
//! docs). CODEC / rewriteChildren deferred.

use std::rc::Rc;

use crate::net::minecraft::util::interval::Interval;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function::{
    Axes, DensityFunction,
};
use crate::net::minecraft::world::level::levelgen::densityfunction::density_function__compile_context::CompileContext;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler::DensitySampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__add_sampler::AddSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__const_add_sampler::ConstAddSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__const_div_sampler::ConstDivSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__const_max_sampler::ConstMaxSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__const_min_sampler::ConstMinSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__const_mul_sampler::ConstMulSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__const_sub_sampler::ConstSubSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__div_sampler::DivSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__max_sampler::MaxSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__min_sampler::MinSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__mul_sampler::MulSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__sub_sampler::SubSampler;
use crate::net::minecraft::world::level::levelgen::densityfunction::op::binary_function__type_::Type;

pub struct BinaryFunction {
    pub function_type: Type,
    pub left: Rc<dyn DensityFunction>,
    pub right: Rc<dyn DensityFunction>,
}

impl BinaryFunction {
    pub fn new(
        function_type: Type,
        left: Rc<dyn DensityFunction>,
        right: Rc<dyn DensityFunction>,
    ) -> BinaryFunction {
        BinaryFunction {
            function_type,
            left,
            right,
        }
    }

    fn compile_add(
        &self,
        left: Rc<dyn DensitySampler>,
        right: Rc<dyn DensitySampler>,
    ) -> Rc<dyn DensitySampler> {
        if let Some(right_value) = self.right.as_constant() {
            Rc::new(ConstAddSampler::new(left, right_value))
        } else if let Some(left_value) = self.left.as_constant() {
            Rc::new(ConstAddSampler::new(right, left_value))
        } else {
            Rc::new(AddSampler::new(left, right))
        }
    }

    fn compile_sub(
        &self,
        left: Rc<dyn DensitySampler>,
        right: Rc<dyn DensitySampler>,
    ) -> Rc<dyn DensitySampler> {
        if let Some(right_value) = self.right.as_constant() {
            Rc::new(ConstAddSampler::new(left, -right_value))
        } else if let Some(left_value) = self.left.as_constant() {
            Rc::new(ConstSubSampler::new(left_value, right))
        } else {
            Rc::new(SubSampler::new(left, right))
        }
    }

    fn compile_mul(
        &self,
        left: Rc<dyn DensitySampler>,
        right: Rc<dyn DensitySampler>,
    ) -> Rc<dyn DensitySampler> {
        if let Some(right_value) = self.right.as_constant() {
            Rc::new(ConstMulSampler::new(left, right_value))
        } else if let Some(left_value) = self.left.as_constant() {
            Rc::new(ConstMulSampler::new(right, left_value))
        } else {
            Rc::new(MulSampler::new(left, right))
        }
    }

    fn compile_div(
        &self,
        left: Rc<dyn DensitySampler>,
        right: Rc<dyn DensitySampler>,
    ) -> Rc<dyn DensitySampler> {
        if let Some(right_value) = self.right.as_constant() {
            Rc::new(ConstMulSampler::new(left, 1.0 / right_value))
        } else if let Some(left_value) = self.left.as_constant() {
            Rc::new(ConstDivSampler::new(left_value, right))
        } else {
            Rc::new(DivSampler::new(left, right))
        }
    }

    fn compile_min(
        &self,
        left: Rc<dyn DensitySampler>,
        right: Rc<dyn DensitySampler>,
    ) -> Rc<dyn DensitySampler> {
        if let Some(right_value) = self.right.as_constant() {
            Rc::new(ConstMinSampler::new(left, right_value))
        } else if let Some(left_value) = self.left.as_constant() {
            Rc::new(ConstMinSampler::new(right, left_value))
        } else if self.left.range().max() <= self.right.range().min() {
            left
        } else if self.right.range().max() <= self.left.range().min() {
            right
        } else {
            Rc::new(MinSampler::new(left, right, self.right.range().min()))
        }
    }

    fn compile_max(
        &self,
        left: Rc<dyn DensitySampler>,
        right: Rc<dyn DensitySampler>,
    ) -> Rc<dyn DensitySampler> {
        if let Some(right_value) = self.right.as_constant() {
            Rc::new(ConstMaxSampler::new(left, right_value))
        } else if let Some(left_value) = self.left.as_constant() {
            Rc::new(ConstMaxSampler::new(right, left_value))
        } else if self.left.range().min() >= self.right.range().max() {
            left
        } else if self.right.range().min() >= self.left.range().max() {
            right
        } else {
            Rc::new(MaxSampler::new(left, right, self.right.range().max()))
        }
    }
}

impl DensityFunction for BinaryFunction {
    fn compile_sampler(&self, context: &dyn CompileContext) -> Rc<dyn DensitySampler> {
        let left = context.compile(&self.left);
        let right = context.compile(&self.right);
        match self.function_type {
            Type::Add => self.compile_add(left, right),
            Type::Sub => self.compile_sub(left, right),
            Type::Mul => self.compile_mul(left, right),
            Type::Div => self.compile_div(left, right),
            Type::Min => self.compile_min(left, right),
            Type::Max => self.compile_max(left, right),
        }
    }

    fn range(&self) -> Interval {
        let left_range = self.left.range();
        let right_range = self.right.range();
        match self.function_type {
            Type::Add => Interval::add(left_range, right_range),
            Type::Sub => Interval::sub(left_range, right_range),
            Type::Mul => Interval::mul(left_range, right_range),
            Type::Div => Interval::div(left_range, right_range),
            Type::Min => Interval::min_interval(left_range, right_range),
            Type::Max => Interval::max_interval(left_range, right_range),
        }
    }

    fn domain_axes(&self) -> Axes {
        self.left.domain_axes() | self.right.domain_axes()
    }

    fn debug_name(&self) -> String {
        self.function_type.id().to_string()
    }
}
