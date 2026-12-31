//! Platform infrastructure outside the `net/minecraft` class mirror
//! (ARCHITECTURE.md): no game rules live here.
//!
//! B4 adds the official asset pipeline skeleton (master prompt §16,
//! Phase 4): [`assets`] (manifest/metadata/index resolution,
//! content-addressed verified cache), with its own [`json`] parser and
//! [`sha1`] implementation so the crate stays at zero external
//! dependencies (DECISIONS.md, B4). B5 adds [`log`]: levels/targets/
//! atomic filter, stderr + Android logcat sinks, panic hook with a
//! configurable last-panic record path (Phase 1.5 foundation). C5 adds
//! the zero-crate decoders the jar/texture path needs: [`inflate`]
//! (DEFLATE/zlib), [`png`] and [`zip`], plus [`client_data`]
//! (verified client-JAR extraction) and [`world`] (playable-area
//! generate/light assembly for the renderer).

pub mod assets;
pub mod client_data;
pub mod day_cycle;
pub mod deflate;
pub mod download;
pub mod gui_assets;
pub mod inflate;
pub mod json;
pub mod log;
pub mod menu;
pub mod png;
pub mod render_math;
pub mod save;
pub mod sha1;
pub mod sound;
pub mod touch;
pub mod world;
pub mod zip;
