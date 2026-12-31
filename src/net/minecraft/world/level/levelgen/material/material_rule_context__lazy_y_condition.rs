//! Port of
//! `.../material/MaterialRuleContext$LazyYCondition` — C3b,
//! TESTED_PARTIAL. Decompiled individually (Vineflower 1.12.0) +
//! bytecode-checked 2026-12-30. Abstract compute() is the closure
//! passed to `test_with`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;

pub struct LazyYCondition {
    pub context: Rc<RefCell<MaterialRuleContext>>,
    last_update: Cell<i64>,
    result: Cell<Option<bool>>,
}

impl LazyYCondition {
    pub fn new(context: Rc<RefCell<MaterialRuleContext>>) -> LazyYCondition {
        let last_update = context.borrow().last_update_y() - 1;
        LazyYCondition {
            context,
            last_update: Cell::new(last_update),
            result: Cell::new(None),
        }
    }

    pub fn test_with<F: FnOnce() -> bool>(&self, compute: F) -> bool {
        let last_context_update = self.context.borrow().last_update_y();
        if last_context_update == self.last_update.get() {
            self.result
                .get()
                .expect("Update triggered but the result is null")
        } else {
            self.last_update.set(last_context_update);
            let result = compute();
            self.result.set(Some(result));
            result
        }
    }
}
