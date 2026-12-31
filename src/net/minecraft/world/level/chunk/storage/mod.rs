//! Mirror of `net.minecraft.world.level.chunk.storage`
//! — C9 subset: RegionFile (+ version ids). RegionFileStorage
//! / SerializableChunkData live in platform::save until their
//! own class ports; ledger records the split.

pub mod region_file;
