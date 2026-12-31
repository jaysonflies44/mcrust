//! Port of
//! `.../material/condition/MaterialCondition$HolderHolder` — C3b,
//! TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30. Holder realised as identifier +
//! resolved condition.

use std::cell::RefCell;
use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::material::condition::condition_evaluator::ConditionEvaluator;
use crate::net::minecraft::world::level::levelgen::material::condition::material_condition::MaterialCondition;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;

pub struct HolderHolder {
    pub id: Identifier,
    pub holder: Rc<dyn MaterialCondition>,
}

impl HolderHolder {
    pub fn new(id: Identifier, holder: Rc<dyn MaterialCondition>) -> HolderHolder {
        HolderHolder { id, holder }
    }
}

impl MaterialCondition for HolderHolder {
    fn compile(&self, context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn ConditionEvaluator> {
        self.holder.compile(context)
    }
}
