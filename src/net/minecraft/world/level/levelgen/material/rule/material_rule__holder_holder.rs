//! Port of
//! `net/minecraft/world/level/levelgen/material/rule/MaterialRule$HolderHolder`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30. Holder<MaterialRule>
//! realised as identifier + resolved rule.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::rule::material_rule::MaterialRule;
use crate::net::minecraft::world::level::levelgen::material::rule::rule_evaluator::RuleEvaluator;

pub struct HolderHolder {
    pub id: Identifier,
    pub holder: Rc<dyn MaterialRule>,
}

impl HolderHolder {
    pub fn new(id: Identifier, holder: Rc<dyn MaterialRule>) -> HolderHolder {
        HolderHolder { id, holder }
    }
}

impl MaterialRule for HolderHolder {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn RuleEvaluator> {
        self.holder.compile(context)
    }
}
