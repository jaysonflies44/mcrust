//! Port of `net/minecraft/world/level/biome/FeatureSorter`
//! — G8, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! buildFeaturesPerStep over the biome source's possible
//! biomes (first-seen order): global first-seen feature index
//! per placed feature, edges between consecutive features in
//! each biome's flattened step-ordered list, DFS topological
//! sort (nodes/neighbours ordered by step then global index),
//! reversed, grouped per step. The decoration feature seed
//! uses the index within the step list (StepFeatureData
//! indexMapping), verified in ChunkGenerator.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::biome::Biome;

#[derive(Debug, Clone)]
pub struct StepFeatureData {
    /// Placed-feature identifiers in sorted order for the step.
    pub features: Vec<String>,
    /// Placed-feature identifier -> index within this step.
    pub index_mapping: HashMap<String, usize>,
}

type Node = (usize, usize); // (step, global feature index)

pub fn build_features_per_step(
    possible_biomes: &[i32],
    biomes: &[Biome],
) -> Result<Vec<StepFeatureData>, String> {
    let mut feature_index: HashMap<String, usize> = HashMap::new();
    let mut index_feature: Vec<String> = Vec::new();
    let mut edges: BTreeMap<Node, BTreeSet<Node>> = BTreeMap::new();
    let mut max_step = 0usize;
    for biome_id in possible_biomes {
        let biome = &biomes[*biome_id as usize];
        let features_for_step = &biome.generation.features;
        max_step = max_step.max(features_for_step.len());
        let mut feature_list: Vec<Node> = Vec::new();
        for (step, features) in features_for_step.iter().enumerate() {
            for feature in features {
                let index = *feature_index.entry(feature.clone()).or_insert_with(|| {
                    index_feature.push(feature.clone());
                    index_feature.len() - 1
                });
                feature_list.push((step, index));
            }
        }
        for (i, node) in feature_list.iter().enumerate() {
            let data = edges.entry(*node).or_default();
            if i + 1 < feature_list.len() {
                data.insert(feature_list[i + 1]);
            }
        }
    }
    let mut discovered: BTreeSet<Node> = BTreeSet::new();
    let mut currently_visiting: BTreeSet<Node> = BTreeSet::new();
    let mut sorted_features: Vec<Node> = Vec::new();
    for node in edges.keys().copied().collect::<Vec<_>>() {
        if !discovered.contains(&node)
            && depth_first_search(
                &edges,
                &mut discovered,
                &mut currently_visiting,
                &mut sorted_features,
                node,
            )
        {
            return Err("Feature order cycle found".to_string());
        }
    }
    sorted_features.reverse();
    let mut result = Vec::new();
    for step in 0..max_step {
        let features: Vec<String> = sorted_features
            .iter()
            .filter(|(node_step, _)| *node_step == step)
            .map(|(_, index)| index_feature[*index].clone())
            .collect();
        let index_mapping = features
            .iter()
            .enumerate()
            .map(|(index, feature)| (feature.clone(), index))
            .collect();
        result.push(StepFeatureData {
            features,
            index_mapping,
        });
    }
    Ok(result)
}

/// Graph.depthFirstSearch: returns true on cycle. Post-order
/// append to `sorted`.
fn depth_first_search(
    edges: &BTreeMap<Node, BTreeSet<Node>>,
    discovered: &mut BTreeSet<Node>,
    currently_visiting: &mut BTreeSet<Node>,
    sorted: &mut Vec<Node>,
    node: Node,
) -> bool {
    if discovered.contains(&node) {
        return currently_visiting.contains(&node);
    }
    discovered.insert(node);
    currently_visiting.insert(node);
    if let Some(neighbors) = edges.get(&node) {
        for neighbor in neighbors.iter().copied().collect::<Vec<_>>() {
            if depth_first_search(edges, discovered, currently_visiting, sorted, neighbor) {
                return true;
            }
        }
    }
    currently_visiting.remove(&node);
    sorted.push(node);
    false
}
