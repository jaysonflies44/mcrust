//! Port of `net/minecraft/world/level/block/RotatedPillarBlock`
//! — C7, TESTED_PARTIAL (evidence_c7.py): getStateForPlacement
//! sets AXIS = clickedFace.getAxis(). Implemented in
//! block_item::get_placement_state.

use crate::net::minecraft::core::direction::{Axis, Direction};

pub fn placement_axis(clicked_face: Direction) -> Axis {
    clicked_face.get_axis()
}
