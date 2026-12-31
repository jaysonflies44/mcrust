//! Port of `net/minecraft/world/level/block/GrassBlock` — C7,
//! TESTED_PARTIAL (evidence_c7.py): getStateForPlacement sets
//! SNOWY = above block is in BlockTags.SNOW (snow, snow_block,
//! powder_snow in JAR tag JSON; none are starters, so false in
//! scope). Spread/decay random tick deferred.

pub fn is_snow_tag(block_path: &str) -> bool {
    matches!(block_path, "snow" | "snow_block" | "powder_snow")
}
