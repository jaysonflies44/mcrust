//! Port of `net/minecraft/client/gui/layouts/HeaderAndFooterLayout`
//! (G1 subset) — TESTED_PARTIAL. Constants traced:
//! DEFAULT_HEADER_AND_FOOTER_HEIGHT 33, MAGIC_PADDING 13,
//! DEFAULT_CONTENT_MARGIN_TOP 30; contentHeight =
//! height-header-footer; header/footer children centred
//! (FrameLayout align 0.5, offset (int)lerp(0.5,0,len-w)).
//! Full layout engine (Grid/Linear/Frame) deferred: screens
//! compute their traced child positions directly.

pub const MAGIC_PADDING: i32 = 13;
pub const DEFAULT_HEADER_AND_FOOTER_HEIGHT: i32 = 33;
pub const DEFAULT_CONTENT_MARGIN_TOP: i32 = 30;

pub fn content_height(screen_height: i32, header_height: i32, footer_height: i32) -> i32 {
    screen_height - header_height - footer_height
}
/// FrameLayout.alignInDimension with align 0.5.
pub fn centered_offset(container_len: i32, child_len: i32) -> i32 {
    (0.5f32 * (container_len - child_len) as f32) as i32
}
