//! Port of `net/minecraft/world/level/lighting/LeveledPriorityQueue`
//! — C4, TESTED_PARTIAL. Decompiled + bytecode-checked 2026-12-30.
//! Per-level insertion-ordered long sets (fastutil
//! LongLinkedOpenHashSet in OG; VecDeque + HashSet here, same
//! observable order), firstQueuedLevel tracking with
//! checkFirstQueuedLevel(upperBound) scans. The anonymous rehash
//! guard ($1: never shrink below minSize) is a capacity detail.

use std::collections::{HashSet, VecDeque};

#[derive(Clone, Debug)]
pub struct LeveledPriorityQueue {
    level_count: i32,
    queues: Vec<VecDeque<i64>>,
    queued: Vec<HashSet<i64>>,
    first_queued_level: i32,
}

impl LeveledPriorityQueue {
    pub fn new(level_count: i32, _min_size: i32) -> Self {
        Self {
            level_count,
            queues: vec![VecDeque::new(); level_count as usize],
            queued: vec![HashSet::new(); level_count as usize],
            first_queued_level: level_count,
        }
    }

    pub fn remove_first_long(&mut self) -> i64 {
        let queue = &mut self.queues[self.first_queued_level as usize];
        let result = queue
            .pop_front()
            .expect("removeFirstLong on empty queue (OG NoSuchElementException)");
        self.queued[self.first_queued_level as usize].remove(&result);
        if self.queues[self.first_queued_level as usize].is_empty() {
            self.check_first_queued_level(self.level_count);
        }
        result
    }

    pub fn is_empty(&self) -> bool {
        self.first_queued_level >= self.level_count
    }

    pub fn dequeue(&mut self, node: i64, key: i32, upper_bound: i32) {
        if self.queued[key as usize].remove(&node) {
            self.queues[key as usize].retain(|n| *n != node);
        }
        if self.queues[key as usize].is_empty() && self.first_queued_level == key {
            self.check_first_queued_level(upper_bound);
        }
    }

    pub fn enqueue(&mut self, node: i64, key: i32) {
        if self.queued[key as usize].insert(node) {
            self.queues[key as usize].push_back(node);
        }
        if self.first_queued_level > key {
            self.first_queued_level = key;
        }
    }

    fn check_first_queued_level(&mut self, upper_bound: i32) {
        let old_level = self.first_queued_level;
        self.first_queued_level = upper_bound;
        for i in (old_level + 1)..upper_bound {
            if !self.queues[i as usize].is_empty() {
                self.first_queued_level = i;
                break;
            }
        }
    }
}
