//! Port of `net/minecraft/world/level/biome/Climate` — C3b
//! quantisation + G8 full parameter search, TESTED_PARTIAL.
//! Decompiled individually (Vineflower 1.12.0) 2026-12-30/31.
//!
//! Ported: quantize/unquantize, target/parameters factories,
//! ParameterPoint fitness, ParameterList (values + R-tree index
//! with 19 children/node, last-result candidate), RTree build
//! (dimension sort/bucketize/cost) and search, Sampler over
//! density bounds, TargetPoint. Deferred: codecs (parameter
//! lists come from OverworldBiomeBuilder code preset; the JAR
//! overworld parameter-list JSON is only {"preset": ...}).

use std::cell::RefCell;
use std::cmp::Ordering;

use super::climate__parameter::Parameter;
use crate::net::minecraft::core::quart_pos::QuartPos;
use crate::net::minecraft::world::level::levelgen::densityfunction::density_sampler__bound::Bound;

pub const PARAMETER_COUNT: usize = 7;

pub struct Climate;

impl Climate {
    pub fn quantize_coord(coord: f32) -> i64 {
        // Java (long)(coord * 10000.0F): truncating conversion,
        // saturating on overflow/NaN->0 as in Rust `as`.
        (coord * 10000.0) as i64
    }

    pub fn unquantize_coord(coord: i64) -> f32 {
        coord as f32 / 10000.0
    }

    pub fn target(
        temperature: f32,
        humidity: f32,
        continentalness: f32,
        erosion: f32,
        depth: f32,
        weirdness: f32,
    ) -> TargetPoint {
        TargetPoint {
            temperature: Climate::quantize_coord(temperature),
            humidity: Climate::quantize_coord(humidity),
            continentalness: Climate::quantize_coord(continentalness),
            erosion: Climate::quantize_coord(erosion),
            depth: Climate::quantize_coord(depth),
            weirdness: Climate::quantize_coord(weirdness),
        }
    }

    #[allow(clippy::too_many_arguments)] // OG factory shape
    pub fn parameters(
        temperature: Parameter,
        humidity: Parameter,
        continentalness: Parameter,
        erosion: Parameter,
        depth: Parameter,
        weirdness: Parameter,
        offset: f32,
    ) -> ParameterPoint {
        ParameterPoint {
            temperature,
            humidity,
            continentalness,
            erosion,
            depth,
            weirdness,
            offset: Climate::quantize_coord(offset),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetPoint {
    pub temperature: i64,
    pub humidity: i64,
    pub continentalness: i64,
    pub erosion: i64,
    pub depth: i64,
    pub weirdness: i64,
}

impl TargetPoint {
    pub fn to_parameter_array(&self) -> [i64; PARAMETER_COUNT] {
        [
            self.temperature,
            self.humidity,
            self.continentalness,
            self.erosion,
            self.depth,
            self.weirdness,
            0,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParameterPoint {
    pub temperature: Parameter,
    pub humidity: Parameter,
    pub continentalness: Parameter,
    pub erosion: Parameter,
    pub depth: Parameter,
    pub weirdness: Parameter,
    pub offset: i64,
}

impl ParameterPoint {
    pub fn fitness(&self, target: &TargetPoint) -> i64 {
        square(self.temperature.distance(target.temperature))
            + square(self.humidity.distance(target.humidity))
            + square(self.continentalness.distance(target.continentalness))
            + square(self.erosion.distance(target.erosion))
            + square(self.depth.distance(target.depth))
            + square(self.weirdness.distance(target.weirdness))
            + square(self.offset)
    }

    pub fn parameter_space(&self) -> [Parameter; PARAMETER_COUNT] {
        [
            self.temperature,
            self.humidity,
            self.continentalness,
            self.erosion,
            self.depth,
            self.weirdness,
            Parameter::new(self.offset, self.offset),
        ]
    }
}

fn square(value: i64) -> i64 {
    value * value
}

/// Climate.ParameterList<T> with T = biome id.
pub struct ParameterList {
    values: Vec<(ParameterPoint, i32)>,
    index: RTree,
}

impl ParameterList {
    pub fn new(values: Vec<(ParameterPoint, i32)>) -> ParameterList {
        let index = RTree::create(&values, 19);
        ParameterList { values, index }
    }

    pub fn values(&self) -> &[(ParameterPoint, i32)] {
        &self.values
    }

    pub fn find_value(&self, target: &TargetPoint) -> i32 {
        self.index.search(target)
    }

    pub fn find_value_brute_force(&self, target: &TargetPoint) -> i32 {
        let mut best_fitness = self.values[0].0.fitness(target);
        let mut best = self.values[0].1;
        for (point, value) in &self.values[1..] {
            let fitness = point.fitness(target);
            if fitness < best_fitness {
                best_fitness = fitness;
                best = *value;
            }
        }
        best
    }
}

#[derive(Clone)]
enum Node {
    Leaf {
        space: [Parameter; PARAMETER_COUNT],
        value: i32,
    },
    SubTree {
        space: [Parameter; PARAMETER_COUNT],
        children: Vec<Node>,
    },
}

impl Node {
    fn space(&self) -> &[Parameter; PARAMETER_COUNT] {
        match self {
            Node::Leaf { space, .. } => space,
            Node::SubTree { space, .. } => space,
        }
    }

    fn distance(&self, target: &[i64; PARAMETER_COUNT]) -> i64 {
        self.space()
            .iter()
            .zip(target.iter())
            .map(|(parameter, value)| square(parameter.distance(*value)))
            .sum()
    }

    /// Returns (leaf space, value) of the closest leaf, OG
    /// Node.search with candidate = last result leaf.
    fn search(
        &self,
        target: &[i64; PARAMETER_COUNT],
        candidate: Option<([Parameter; PARAMETER_COUNT], i32)>,
    ) -> ([Parameter; PARAMETER_COUNT], i32) {
        match self {
            Node::Leaf { space, value } => (*space, *value),
            Node::SubTree { children, .. } => {
                let mut min_distance = match &candidate {
                    None => i64::MAX,
                    Some((space, _)) => space_distance(space, target),
                };
                let mut closest = candidate;
                for child in children {
                    let child_distance = child.distance(target);
                    if min_distance > child_distance {
                        let leaf = child.search(target, closest);
                        let leaf_distance = if matches!(child, Node::Leaf { .. }) {
                            child_distance
                        } else {
                            space_distance(&leaf.0, target)
                        };
                        if min_distance > leaf_distance {
                            min_distance = leaf_distance;
                            closest = Some(leaf);
                        }
                    }
                }
                closest.expect("subtree has at least one child")
            }
        }
    }
}

fn space_distance(space: &[Parameter; PARAMETER_COUNT], target: &[i64; PARAMETER_COUNT]) -> i64 {
    let mut distance = 0i64;
    for i in 0..PARAMETER_COUNT {
        distance += square(space[i].distance(target[i]));
    }
    distance
}

struct RTree {
    root: Node,
    last_result: RefCell<Option<([Parameter; PARAMETER_COUNT], i32)>>,
}

impl RTree {
    fn create(values: &[(ParameterPoint, i32)], children_per_node: usize) -> RTree {
        assert!(
            !values.is_empty(),
            "Need at least one value to build the search tree."
        );
        let leaves: Vec<Node> = values
            .iter()
            .map(|(point, value)| Node::Leaf {
                space: point.parameter_space(),
                value: *value,
            })
            .collect();
        RTree {
            root: build(leaves, children_per_node),
            last_result: RefCell::new(None),
        }
    }

    fn search(&self, target: &TargetPoint) -> i32 {
        let target_array = target.to_parameter_array();
        let candidate = *self.last_result.borrow();
        let leaf = self.root.search(&target_array, candidate);
        *self.last_result.borrow_mut() = Some(leaf);
        leaf.1
    }
}

fn build(mut children: Vec<Node>, children_per_node: usize) -> Node {
    assert!(
        !children.is_empty(),
        "Need at least one child to build a node"
    );
    if children.len() == 1 {
        return children.pop().expect("one child");
    }
    if children.len() <= children_per_node {
        children.sort_by_key(|leaf| {
            let mut total_magnitude = 0i64;
            for parameter in leaf.space() {
                total_magnitude += ((parameter.min + parameter.max) / 2).abs();
            }
            total_magnitude
        });
        return subtree(children);
    }
    let mut min_cost = i64::MAX;
    let mut min_dimension = 0usize;
    let mut min_buckets: Vec<Node> = Vec::new();
    for dimension in 0..PARAMETER_COUNT {
        // OG sorts the same list in place per dimension and
        // bucketizes it; cloning preserves that order history.
        sort_nodes(&mut children, dimension, false);
        let buckets = bucketize(children.clone(), children_per_node);
        let total_cost: i64 = buckets.iter().map(|bucket| cost(bucket.space())).sum();
        if min_cost > total_cost {
            min_cost = total_cost;
            min_dimension = dimension;
            min_buckets = buckets;
        }
    }
    sort_nodes(&mut min_buckets, min_dimension, true);
    let built: Vec<Node> = min_buckets
        .into_iter()
        .map(|bucket| match bucket {
            Node::SubTree { children, .. } => build(children, children_per_node),
            leaf => leaf,
        })
        .collect();
    subtree(built)
}

fn subtree(children: Vec<Node>) -> Node {
    let mut bounds: [Option<Parameter>; PARAMETER_COUNT] = [None; PARAMETER_COUNT];
    for child in &children {
        for (d, bound) in bounds.iter_mut().enumerate() {
            *bound = Some(child.space()[d].span(*bound));
        }
    }
    let space = bounds.map(|bound| bound.expect("subtree needs at least one child"));
    Node::SubTree { space, children }
}

fn sort_nodes(nodes: &mut [Node], dimension: usize, absolute: bool) {
    nodes.sort_by(|a, b| {
        for d in 0..PARAMETER_COUNT {
            let dim = (dimension + d) % PARAMETER_COUNT;
            let order = center_key(a, dim, absolute).cmp(&center_key(b, dim, absolute));
            if order != Ordering::Equal {
                return order;
            }
        }
        Ordering::Equal
    });
}

fn center_key(node: &Node, dimension: usize, absolute: bool) -> i64 {
    let parameter = node.space()[dimension];
    let center = (parameter.min + parameter.max) / 2;
    if absolute {
        center.abs()
    } else {
        center
    }
}

fn bucketize(nodes: Vec<Node>, children_per_node: usize) -> Vec<Node> {
    let mut buckets = Vec::new();
    let mut children: Vec<Node> = Vec::new();
    let expected = (children_per_node as f64)
        .powf(((nodes.len() as f64 - 0.01).ln() / (children_per_node as f64).ln()).floor())
        as usize;
    for node in nodes {
        children.push(node);
        if children.len() >= expected {
            buckets.push(subtree(std::mem::take(&mut children)));
        }
    }
    if !children.is_empty() {
        buckets.push(subtree(children));
    }
    buckets
}

fn cost(space: &[Parameter; PARAMETER_COUNT]) -> i64 {
    space.iter().map(|p| (p.max - p.min).abs()).sum()
}

/// Climate.Sampler over density bounds (temperature, humidity,
/// continentalness, erosion, depth, weirdness).
pub struct Sampler {
    pub temperature: Bound,
    pub humidity: Bound,
    pub continentalness: Bound,
    pub erosion: Bound,
    pub depth: Bound,
    pub weirdness: Bound,
}

impl Sampler {
    pub fn sample(&self, quart_x: i32, quart_y: i32, quart_z: i32) -> TargetPoint {
        let block_x = QuartPos::to_block(quart_x);
        let block_y = QuartPos::to_block(quart_y);
        let block_z = QuartPos::to_block(quart_z);
        Climate::target(
            self.temperature.sample_value(block_x, block_y, block_z),
            self.humidity.sample_value(block_x, block_y, block_z),
            self.continentalness.sample_value(block_x, block_y, block_z),
            self.erosion.sample_value(block_x, block_y, block_z),
            self.depth.sample_value(block_x, block_y, block_z),
            self.weirdness.sample_value(block_x, block_y, block_z),
        )
    }
}
