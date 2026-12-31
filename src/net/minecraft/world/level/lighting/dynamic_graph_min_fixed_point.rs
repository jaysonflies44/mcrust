//! Port of `net/minecraft/world/level/lighting/DynamicGraphMinFixedPoint`
//! — C4, TESTED_PARTIAL.
//!
//! Decompiled individually + bytecode-checked 2026-12-30.
//! SOURCE=Long.MAX_VALUE, NO_COMPUTED_LEVEL=255, levelCount < 254
//! or IllegalArgumentException("Level count must be < 254.").
//! Min-fixed-point propagation over a LeveledPriorityQueue with
//! computedLevels map (default -1 = 255 unsigned). In 26.4.1 the
//! light engines no longer extend this (queue-based LightEngine);
//! in-JAR callers are server ChunkTracker/SectionTracker. Ported
//! for package completeness; hooks are a trait (OG abstract
//! methods), checkNeighbor's exact branch structure preserved.

use std::collections::HashMap;

use super::leveled_priority_queue::LeveledPriorityQueue;

pub const SOURCE: i64 = i64::MAX;
const NO_COMPUTED_LEVEL: i32 = 255;

pub trait DynamicGraphHooks {
    fn get_computed_level(
        &mut self,
        node: i64,
        known_parent: i64,
        known_level_from_parent: i32,
    ) -> i32;
    fn check_neighbors_after_update(
        &mut self,
        graph: &mut DynamicGraphMinFixedPoint,
        node: i64,
        level: i32,
        only_decrease: bool,
    );
    fn get_level(&mut self, node: i64) -> i32;
    fn set_level(&mut self, node: i64, level: i32);
    fn compute_level_from_neighbor(&mut self, from: i64, to: i64, from_level: i32) -> i32;
    fn is_source(&mut self, node: i64) -> bool {
        node == SOURCE
    }
}

#[derive(Clone, Debug)]
pub struct DynamicGraphMinFixedPoint {
    pub level_count: i32,
    priority_queue: LeveledPriorityQueue,
    computed_levels: HashMap<i64, i8>,
    has_work: bool,
}

impl DynamicGraphMinFixedPoint {
    pub fn new(level_count: i32, min_queue_size: i32, _min_map_size: i32) -> Self {
        if level_count >= 254 {
            panic!("IllegalArgumentException: Level count must be < 254.");
        }
        Self {
            level_count,
            priority_queue: LeveledPriorityQueue::new(level_count, min_queue_size),
            computed_levels: HashMap::new(),
            has_work: false,
        }
    }

    fn computed_level_of(&self, node: i64) -> i32 {
        self.computed_levels.get(&node).copied().unwrap_or(-1) as i32 & 255
    }

    pub fn remove_from_queue(&mut self, hooks: &mut dyn DynamicGraphHooks, node: i64) {
        let computed_level = self.computed_levels.remove(&node).unwrap_or(-1) as i32 & 255;
        if computed_level != NO_COMPUTED_LEVEL {
            let level = hooks.get_level(node);
            let priority = self.calculate_priority(level, computed_level);
            self.priority_queue
                .dequeue(node, priority, self.level_count);
            self.has_work = !self.priority_queue.is_empty();
        }
    }

    pub fn remove_if(&mut self, hooks: &mut dyn DynamicGraphHooks, pred: &dyn Fn(i64) -> bool) {
        let nodes: Vec<i64> = self
            .computed_levels
            .keys()
            .copied()
            .filter(|node| pred(*node))
            .collect();
        for node in nodes {
            self.remove_from_queue(hooks, node);
        }
    }

    fn calculate_priority(&self, level: i32, computed_level: i32) -> i32 {
        level.min(computed_level).min(self.level_count - 1)
    }

    pub fn check_node(&mut self, hooks: &mut dyn DynamicGraphHooks, node: i64) {
        self.check_edge(hooks, node, node, self.level_count - 1, false);
    }

    pub fn check_edge(
        &mut self,
        hooks: &mut dyn DynamicGraphHooks,
        from: i64,
        to: i64,
        new_level_from: i32,
        only_decreased: bool,
    ) {
        let level_to = hooks.get_level(to);
        let old_computed = self.computed_level_of(to);
        self.check_edge_inner(
            hooks,
            from,
            to,
            new_level_from,
            level_to,
            old_computed,
            only_decreased,
        );
        self.has_work = !self.priority_queue.is_empty();
    }

    #[allow(clippy::too_many_arguments)]
    fn check_edge_inner(
        &mut self,
        hooks: &mut dyn DynamicGraphHooks,
        from: i64,
        to: i64,
        new_level_from: i32,
        level_to: i32,
        old_computed_level: i32,
        only_decreased: bool,
    ) {
        if !hooks.is_source(to) {
            let new_level_from = new_level_from.clamp(0, self.level_count - 1);
            let level_to = level_to.clamp(0, self.level_count - 1);
            let was_consistent = old_computed_level == NO_COMPUTED_LEVEL;
            let old_computed_level = if was_consistent {
                level_to
            } else {
                old_computed_level
            };
            let new_computed_level = if only_decreased {
                old_computed_level.min(new_level_from)
            } else {
                hooks
                    .get_computed_level(to, from, new_level_from)
                    .clamp(0, self.level_count - 1)
            };
            let old_priority = self.calculate_priority(level_to, old_computed_level);
            if level_to != new_computed_level {
                let new_priority = self.calculate_priority(level_to, new_computed_level);
                if old_priority != new_priority && !was_consistent {
                    self.priority_queue.dequeue(to, old_priority, new_priority);
                }
                self.priority_queue.enqueue(to, new_priority);
                self.computed_levels.insert(to, new_computed_level as i8);
            } else if !was_consistent {
                self.priority_queue
                    .dequeue(to, old_priority, self.level_count);
                self.computed_levels.remove(&to);
            }
        }
    }

    pub fn check_neighbor(
        &mut self,
        hooks: &mut dyn DynamicGraphHooks,
        from: i64,
        to: i64,
        level: i32,
        only_decreased: bool,
    ) {
        let stored_old_computed_level = self.computed_level_of(to);
        let level_from = hooks
            .compute_level_from_neighbor(from, to, level)
            .clamp(0, self.level_count - 1);
        if only_decreased {
            let level_to = hooks.get_level(to);
            self.check_edge_inner(
                hooks,
                from,
                to,
                level_from,
                level_to,
                stored_old_computed_level,
                only_decreased,
            );
        } else {
            let was_consistent = stored_old_computed_level == NO_COMPUTED_LEVEL;
            let old_computed_level = if was_consistent {
                hooks.get_level(to).clamp(0, self.level_count - 1)
            } else {
                stored_old_computed_level
            };
            if level_from == old_computed_level {
                let level_to = if was_consistent {
                    old_computed_level
                } else {
                    hooks.get_level(to)
                };
                self.check_edge_inner(
                    hooks,
                    from,
                    to,
                    self.level_count - 1,
                    level_to,
                    stored_old_computed_level,
                    only_decreased,
                );
            }
        }
    }

    pub fn has_work(&self) -> bool {
        self.has_work
    }

    pub fn run_updates(&mut self, hooks: &mut dyn DynamicGraphHooks, mut count: i32) -> i32 {
        if self.priority_queue.is_empty() {
            return count;
        }
        while !self.priority_queue.is_empty() && count > 0 {
            count -= 1;
            let node = self.priority_queue.remove_first_long();
            let level = hooks.get_level(node).clamp(0, self.level_count - 1);
            let computed_level = self.computed_levels.remove(&node).unwrap_or(-1) as i32 & 255;
            if computed_level < level {
                hooks.set_level(node, computed_level);
                // checkNeighborsAfterUpdate may call back into the
                // graph; hooks receive &mut graph (adaptation).
                let mut graph =
                    std::mem::replace(self, DynamicGraphMinFixedPoint::new(self.level_count, 1, 1));
                hooks.check_neighbors_after_update(&mut graph, node, computed_level, true);
                *self = graph;
            } else if computed_level > level {
                hooks.set_level(node, self.level_count - 1);
                if computed_level != self.level_count - 1 {
                    let priority = self.calculate_priority(self.level_count - 1, computed_level);
                    self.priority_queue.enqueue(node, priority);
                    self.computed_levels.insert(node, computed_level as i8);
                }
                let mut graph =
                    std::mem::replace(self, DynamicGraphMinFixedPoint::new(self.level_count, 1, 1));
                hooks.check_neighbors_after_update(&mut graph, node, level, false);
                *self = graph;
            }
        }
        self.has_work = !self.priority_queue.is_empty();
        count
    }

    pub fn get_queue_size(&self) -> i32 {
        self.computed_levels.len() as i32
    }
}
