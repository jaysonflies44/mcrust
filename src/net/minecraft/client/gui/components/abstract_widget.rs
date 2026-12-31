//! C8 subset port of `net.minecraft.client.gui.components.AbstractWidget`
//! (decompiled + bytecode-checked; tools/evidence_c8.py).
//! Widget rect + active/visible/hovered semantics only;
//! narration/focus/tooltip/render-state extraction deferred.

#[derive(Clone, Debug, PartialEq)]
pub struct AbstractWidget {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub active: bool,
    pub visible: bool,
    pub hovered: bool,
}

impl AbstractWidget {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            active: true,
            visible: true,
            hovered: false,
        }
    }
    /// OG isMouseOver: x>=getX && y>=getY && x<getX+width && y<getY+height.
    pub fn is_mouse_over(&self, mouse_x: f64, mouse_y: f64) -> bool {
        self.visible
            && mouse_x >= self.x as f64
            && mouse_y >= self.y as f64
            && mouse_x < (self.x + self.width) as f64
            && mouse_y < (self.y + self.height) as f64
    }
    pub fn set_position(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
    }
}
