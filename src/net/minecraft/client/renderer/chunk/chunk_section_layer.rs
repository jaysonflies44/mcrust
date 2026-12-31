//! Port of `net/minecraft/client/renderer/chunk/ChunkSectionLayer`
//! — C5 (workstream B), TESTED_PARTIAL (see tests/c5_meshing.rs).
//!
//! Decompiled individually 2026-12-30
//! (research/decompiled/primary/net/minecraft/client/renderer/
//! chunk/ChunkSectionLayer.java): enum SOLID / CUTOUT /
//! TRANSLUCENT, each carrying a TerrainRenderPipelineVariant, a
//! buffer size (4194304 / 4194304 / 786432) and a `translucent`
//! flag (false / false / true). `byTransparency` maps a
//! material's Transparency: hasTranslucent -> TRANSLUCENT, else
//! hasTransparent -> CUTOUT, else SOLID.
//!
//! Ported here: the three constants in OG order, `translucent()`,
//! `label()` (lowercase name) and `buffer_size()`. Deferred:
//! `pipeline(...)` and the vertex-format accessors (render
//! pipelines / Blaze3D, later tasks) and `byTransparency` itself
//! (needs the Transparency type; the mapping rule above is what
//! section_compiler.rs applies to the starter set: a
//! force_translucent texture is TRANSLUCENT, leaves (transparent
//! texels, cutout leaves on) are CUTOUT, everything else SOLID).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChunkSectionLayer {
    Solid,
    Cutout,
    Translucent,
}

impl ChunkSectionLayer {
    pub const VALUES: [ChunkSectionLayer; 3] = [
        ChunkSectionLayer::Solid,
        ChunkSectionLayer::Cutout,
        ChunkSectionLayer::Translucent,
    ];

    /// `translucent()`: only TRANSLUCENT.
    pub fn translucent(&self) -> bool {
        matches!(self, ChunkSectionLayer::Translucent)
    }

    /// `label()`: lowercase enum name.
    pub fn label(&self) -> &'static str {
        match self {
            ChunkSectionLayer::Solid => "solid",
            ChunkSectionLayer::Cutout => "cutout",
            ChunkSectionLayer::Translucent => "translucent",
        }
    }

    /// `bufferSize()` initial buffer capacity in bytes.
    pub fn buffer_size(&self) -> i32 {
        match self {
            ChunkSectionLayer::Solid | ChunkSectionLayer::Cutout => 4_194_304,
            ChunkSectionLayer::Translucent => 786_432,
        }
    }
}
