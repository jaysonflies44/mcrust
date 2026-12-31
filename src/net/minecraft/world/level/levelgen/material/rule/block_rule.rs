//! Port of `net/minecraft/world/level/levelgen/material/rule/BlockRule`
//! — C3b, TESTED_PARTIAL. Decompiled individually (Vineflower
//! 1.12.0) + bytecode-checked 2026-12-30.
//!
//! Record (resultState BlockState); the state is carried as a
//! `MaterialBlockState` (block identifier + property pairs) because
//! most OG surface blocks are outside the starter set and have no
//! block definition yet (BASE_GAME_SCOPE). Placement maps starter
//! identifiers to real default states and records substitutions
//! for the rest (ChunkTerrainBuilder report) — never silently.

use std::rc::Rc;

use crate::net::minecraft::resources::identifier::Identifier;
use crate::net::minecraft::world::level::levelgen::material::material_rule_context::MaterialRuleContext;
use crate::net::minecraft::world::level::levelgen::material::rule::material_rule::MaterialRule;
use crate::net::minecraft::world::level::levelgen::material::rule::rule_evaluator::RuleEvaluator;
use crate::platform::json::Value;
use std::cell::RefCell;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MaterialBlockState {
    pub block: Identifier,
    pub properties: Vec<(String, String)>,
}

impl MaterialBlockState {
    pub fn new(block: Identifier) -> MaterialBlockState {
        MaterialBlockState {
            block,
            properties: Vec::new(),
        }
    }

    /// BlockState codec shape: `"minecraft:stone"` or
    /// `{"Name": "minecraft:stone", "Properties": {"k": "v"}}`.
    pub fn from_json(value: &Value) -> Result<MaterialBlockState, String> {
        match value {
            Value::String(name) => Ok(MaterialBlockState::new(Identifier::parse(name))),
            Value::Object(_) => {
                let name = value
                    .get("Name")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "block state: missing 'Name'".to_string())?;
                let mut properties = Vec::new();
                if let Some(props) = value.get("Properties") {
                    let members = props
                        .as_object()
                        .ok_or_else(|| "block state Properties: expected an object".to_string())?;
                    for (key, prop_value) in members {
                        let prop_value = prop_value.as_str().ok_or_else(|| {
                            format!("block state property '{key}': expected a string")
                        })?;
                        properties.push((key.clone(), prop_value.to_string()));
                    }
                }
                Ok(MaterialBlockState {
                    block: Identifier::parse(name),
                    properties,
                })
            }
            _ => Err("block state: expected a string or object".to_string()),
        }
    }
}

pub struct BlockRule {
    pub result_state: Rc<MaterialBlockState>,
}

impl BlockRule {
    pub fn new(result_state: MaterialBlockState) -> BlockRule {
        BlockRule {
            result_state: Rc::new(result_state),
        }
    }
}

impl MaterialRule for BlockRule {
    fn compile(&self, _context: &Rc<RefCell<MaterialRuleContext>>) -> Rc<dyn RuleEvaluator> {
        Rc::new(BlockRuleEvaluator {
            result_state: self.result_state.clone(),
        })
    }
}

struct BlockRuleEvaluator {
    result_state: Rc<MaterialBlockState>,
}

impl RuleEvaluator for BlockRuleEvaluator {
    fn try_apply(
        &self,
        _block_x: i32,
        _block_y: i32,
        _block_z: i32,
    ) -> Option<Rc<MaterialBlockState>> {
        Some(self.result_state.clone())
    }
}
