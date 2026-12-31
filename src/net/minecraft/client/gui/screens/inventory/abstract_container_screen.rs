//! Port of `net/minecraft/client/gui/screens/inventory/AbstractContainerScreen` — G4,
//! TESTED_PARTIAL. Decompiled individually +
//! bytecode-checked 2026-12-31 (tools/evidence_g4.py).
//!
//! G4 subset: default image 176x166, leftPos/topPos
//! centring, title/inventory label positions and
//! colour (-12566464 = 0xFF404040), isHovering rect
//! (left-1 .. left+w+1), hasClickedOutside, and the
//! mouse-button -> ContainerInput mapping subset
//! (primary/secondary PICKUP, shift QUICK_MOVE,
//! number-key SWAP, drop-key THROW, double-click
//! PICKUP_ALL) expressed as touch gestures by the
//! platform layer. Recipe book, narration/tab order,
//! quick-craft drag and tooltip component rendering
//! beyond the item-name line are deferred.

pub const DEFAULT_IMAGE_WIDTH: i32 = 176;
pub const DEFAULT_IMAGE_HEIGHT: i32 = 166;
pub const TITLE_LABEL_X: i32 = 8;
pub const TITLE_LABEL_Y: i32 = 6;
pub const INVENTORY_LABEL_X: i32 = 8;
/// inventoryLabelY = imageHeight - 94 (= 72).
pub const INVENTORY_LABEL_Y_OFFSET: i32 = 94;
/// Label colour -12566464 (0xFF404040).
pub const LABEL_COLOR: i32 = -12566464;
pub const INVENTORY_TEXTURE: &str = "container/inventory";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContainerLayout {
    pub image_width: i32,
    pub image_height: i32,
    pub left_pos: i32,
    pub top_pos: i32,
    pub title_label_x: i32,
    pub title_label_y: i32,
    pub inventory_label_x: i32,
    pub inventory_label_y: i32,
}

impl ContainerLayout {
    pub fn new(gui_width: i32, gui_height: i32) -> Self {
        Self::with_image(
            gui_width,
            gui_height,
            DEFAULT_IMAGE_WIDTH,
            DEFAULT_IMAGE_HEIGHT,
        )
    }
    pub fn with_image(
        gui_width: i32,
        gui_height: i32,
        image_width: i32,
        image_height: i32,
    ) -> Self {
        Self {
            image_width,
            image_height,
            left_pos: (gui_width - image_width) / 2,
            top_pos: (gui_height - image_height) / 2,
            title_label_x: TITLE_LABEL_X,
            title_label_y: TITLE_LABEL_Y,
            inventory_label_x: INVENTORY_LABEL_X,
            inventory_label_y: image_height - INVENTORY_LABEL_Y_OFFSET,
        }
    }
    /// OG isHovering(left, top, w, h, xm, ym).
    pub fn is_hovering(&self, left: i32, top: i32, w: i32, h: i32, xm: f64, ym: f64) -> bool {
        let xm = xm - self.left_pos as f64;
        let ym = ym - self.top_pos as f64;
        xm >= (left - 1) as f64
            && xm < (left + w + 1) as f64
            && ym >= (top - 1) as f64
            && ym < (top + h + 1) as f64
    }
    /// OG hasClickedOutside.
    pub fn has_clicked_outside(&self, mouse_x: f64, mouse_y: f64) -> bool {
        mouse_x < self.left_pos as f64
            || mouse_y < self.top_pos as f64
            || mouse_x >= (self.left_pos + self.image_width) as f64
            || mouse_y >= (self.top_pos + self.image_height) as f64
    }
}
