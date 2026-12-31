//! Port of
//! `net/minecraft/client/gui/contextualbar/ExperienceBar`
//! — G3, TESTED_PARTIAL (tools/evidence_g3.py).
//! extractBackground: when xpNeededForNextLevel > 0, draw
//! hud/experience_bar_background 182x5 at (left, top) and
//! hud/experience_bar_progress cropped to
//! (int)(experienceProgress * 183.0F) pixels wide — OG
//! multiplies by 183, not 182, so a nearly-full bar can
//! draw the full 182. Shown only when hasExperience
//! (GameType.isSurvival; Hud.nextContextualInfoState).

use super::contextual_bar;

pub const BACKGROUND_SPRITE: &str = "hud/experience_bar_background";
pub const PROGRESS_SPRITE: &str = "hud/experience_bar_progress";

/// OG progress pixel width: (int)(progress * 183.0F).
pub fn progress_width(experience_progress: f32) -> i32 {
    (experience_progress * 183.0) as i32
}

/// (x, y, width, height) in gui units.
pub type Rect = (i32, i32, i32, i32);

/// (background rect, progress rect or None) in gui units.
/// Progress rect width is the OG crop width; the renderer
/// samples the sprite's left fraction width/182.
pub fn layout(
    gui_width: i32,
    gui_height: i32,
    experience_progress: f32,
    xp_needed_for_next_level: i32,
) -> Option<(Rect, Option<Rect>)> {
    if xp_needed_for_next_level <= 0 {
        return None;
    }
    let left = contextual_bar::left(gui_width);
    let top = contextual_bar::top(gui_height);
    let background = (left, top, contextual_bar::WIDTH, contextual_bar::HEIGHT);
    let progress = progress_width(experience_progress);
    let progress_rect = if progress > 0 {
        Some((left, top, progress, contextual_bar::HEIGHT))
    } else {
        None
    };
    Some((background, progress_rect))
}
