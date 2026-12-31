//! C6 Android touch controls (platform glue, no game rules):
//! B3 mapping implemented — virtual joystick (left) produces
//! the same ClientInput moveVector semantics as KeyboardInput,
//! drag on the right side is mouse-look, JUMP/SNEAK/SPRINT
//! buttons set the same Input flags as Space/Shift/Ctrl.
//! G7 adds an F5 camera button (first/third-back/
//! third-front cycle, queued for the game loop).
//! Multi-touch tracked per pointer id so move + look + jump
//! work simultaneously. C7 adds BREAK (hold) / PLACE (tap or
//! hold-repeat) buttons and a 9-slot hotbar tap row; layout
//! fractions are platform choices, documented
//! in ANDROID.md; sensitivity 0.25 deg/px carried from C5
//! drag-look proof (setting, not an OG constant).

use crate::net::minecraft::client::player::client_input::ClientInput;
use crate::net::minecraft::world::entity::player::input::Input;
use crate::net::minecraft::world::phys::vec2::Vec2;
use std::collections::HashMap;

pub const LOOK_DEG_PER_PX: f32 = 0.25;
/// Joystick deflection (fraction of radius) above which the
/// sprint flag is set (analog magnitude -> sprint threshold,
/// B3 design; OG sprint still needs forward impulse).
pub const SPRINT_DEFLECTION: f32 = 0.92;
/// Joystick deadzone (fraction of radius, platform setting).
pub const JOYSTICK_DEADZONE: f32 = 0.12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchRole {
    Joystick,
    Look,
    Jump,
    Sneak,
    Sprint,
    Break,
    Place,
    Camera,
    Hotbar(u8),
}

#[derive(Clone, Copy, Debug)]
struct Pointer {
    role: TouchRole,
    x: f32,
    y: f32,
}

#[derive(Clone, Debug)]
pub struct TouchControls {
    pointers: HashMap<i32, Pointer>,
    pub width: f32,
    pub height: f32,
    /// Accumulated look delta in degrees, consumed per frame.
    pub look_yaw_deg: f32,
    pub look_pitch_deg: f32,
    /// Current joystick deflection -1..1 (x=strafe right,
    /// y=forward), for rendering + input.
    pub joystick: Vec2,
    /// C7: hotbar slot tapped since last take (queued intent;
    /// the game loop applies it on the GL thread).
    selected_slot_request: Option<usize>,
    /// G7: F5 touch button tapped since last take.
    camera_toggle_request: bool,
    /// C8: gui scale factor (pixels per gui unit) for the
    /// OG-layout hotbar tap row.
    pub gui_scale: f32,
    /// C8: look sensitivity multiplier from Options
    /// (platform mapping, default 1.0 at sensitivity 0.5).
    pub look_scale: f32,
}

impl Default for TouchControls {
    fn default() -> Self {
        Self {
            pointers: HashMap::new(),
            width: 0.0,
            height: 0.0,
            look_yaw_deg: 0.0,
            look_pitch_deg: 0.0,
            joystick: Vec2::ZERO,
            selected_slot_request: None,
            camera_toggle_request: false,
            gui_scale: 1.0,
            look_scale: 1.0,
        }
    }
}

impl TouchControls {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }
    fn joystick_center(&self) -> (f32, f32) {
        (self.width * 0.12, self.height * 0.74)
    }
    fn joystick_radius(&self) -> f32 {
        self.height * 0.11
    }
    /// Button centres/radius as fractions; renderer draws the
    /// same layout (single source: `buttons()`).
    pub fn buttons(&self) -> [(TouchRole, f32, f32, f32); 6] {
        // Right-thumb cluster: BREAK/PLACE/JUMP main,
        // SPRINT/SNEAK/F5 smaller (Jayson HUD fix).
        let r = self.height * 0.085;
        let small = self.height * 0.055;
        [
            (TouchRole::Jump, self.width * 0.905, self.height * 0.75, r),
            (
                TouchRole::Sneak,
                self.width * 0.905,
                self.height * 0.92,
                small,
            ),
            (
                TouchRole::Sprint,
                self.width * 0.795,
                self.height * 0.86,
                small,
            ),
            (TouchRole::Break, self.width * 0.905, self.height * 0.53, r),
            (TouchRole::Place, self.width * 0.795, self.height * 0.64, r),
            (
                TouchRole::Camera,
                self.width * 0.695,
                self.height * 0.86,
                small,
            ),
        ]
    }
    /// C7 hotbar row: (left x, centre y, slot size) in pixels.
    /// Centred at the bottom, clear of joystick/buttons in
    /// landscape; renderer draws the same layout.
    /// C8 OG hotbar in pixels: hud::hotbar_rect in gui
    /// units scaled (182x22, slot pitch 20). Returns
    /// (left x, centre y, slot pitch) in pixels.
    pub fn hotbar_layout(&self) -> (f32, f32, f32) {
        let s = if self.gui_scale > 0.0 {
            self.gui_scale
        } else {
            1.0
        };
        let gw = (self.width / s) as i32;
        let gh = (self.height / s) as i32;
        let (hx, hy, _hw, hh) = crate::net::minecraft::client::gui::hud::hotbar_rect(gw, gh);
        (
            (hx as f32 + 1.0) * s,
            (hy as f32 + hh as f32 / 2.0) * s,
            20.0 * s,
        )
    }
    fn hotbar_slot_at(&self, x: f32, y: f32) -> Option<usize> {
        let (left, cy, slot) = self.hotbar_layout();
        if (y - cy).abs() <= slot * 0.55 && x >= left && x < left + slot * 9.0 {
            Some(((x - left) / slot) as usize)
        } else {
            None
        }
    }
    pub fn joystick_layout(&self) -> (f32, f32, f32) {
        let (cx, cy) = self.joystick_center();
        (cx, cy, self.joystick_radius())
    }
    fn classify(&self, x: f32, y: f32) -> TouchRole {
        if let Some(slot) = self.hotbar_slot_at(x, y) {
            return TouchRole::Hotbar(slot as u8);
        }
        for (role, cx, cy, r) in self.buttons() {
            if (x - cx).hypot(y - cy) <= r * 1.25 {
                return role;
            }
        }
        let (cx, cy) = self.joystick_center();
        if (x - cx).hypot(y - cy) <= self.joystick_radius() * 1.6 || x < self.width * 0.38 {
            return TouchRole::Joystick;
        }
        TouchRole::Look
    }
    /// Android MotionEvent actions: 0=DOWN,1=UP,2=MOVE,
    /// 3=CANCEL,5=POINTER_DOWN,6=POINTER_UP (masked).
    pub fn on_touch(&mut self, action: i32, pointer_id: i32, x: f32, y: f32) {
        match action {
            0 | 5 => {
                let role = self.classify(x, y);
                if let TouchRole::Hotbar(slot) = role {
                    self.selected_slot_request = Some(slot as usize);
                }
                if role == TouchRole::Camera {
                    self.camera_toggle_request = true;
                }
                self.pointers.insert(pointer_id, Pointer { role, x, y });
                if role == TouchRole::Joystick {
                    self.update_joystick(x, y);
                }
            }
            2 => {
                if let Some(p) = self.pointers.get_mut(&pointer_id) {
                    let (dx, dy) = (x - p.x, y - p.y);
                    p.x = x;
                    p.y = y;
                    match p.role {
                        TouchRole::Look => {
                            self.look_yaw_deg += dx * LOOK_DEG_PER_PX * self.look_scale;
                            self.look_pitch_deg += dy * LOOK_DEG_PER_PX * self.look_scale;
                        }
                        TouchRole::Joystick => self.update_joystick(x, y),
                        _ => {}
                    }
                }
            }
            1 | 3 | 6 => {
                if let Some(p) = self.pointers.remove(&pointer_id) {
                    if p.role == TouchRole::Joystick {
                        self.joystick = Vec2::ZERO;
                    }
                }
                if action == 3 {
                    self.pointers.clear();
                    self.joystick = Vec2::ZERO;
                }
            }
            _ => {}
        }
    }
    fn update_joystick(&mut self, x: f32, y: f32) {
        let (cx, cy) = self.joystick_center();
        let r = self.joystick_radius().max(1.0);
        let mut v = Vec2::new((x - cx) / r, (cy - y) / r);
        let len = v.length();
        if len > 1.0 {
            v = v.scale(1.0 / len);
        }
        if len < JOYSTICK_DEADZONE {
            v = Vec2::ZERO; // dead zone (platform setting)
        }
        self.joystick = v;
    }
    pub fn break_held(&self) -> bool {
        self.held(TouchRole::Break)
    }
    pub fn place_held(&self) -> bool {
        self.held(TouchRole::Place)
    }
    pub fn take_selected_slot(&mut self) -> Option<usize> {
        self.selected_slot_request.take()
    }
    pub fn take_camera_toggle(&mut self) -> bool {
        let out = self.camera_toggle_request;
        self.camera_toggle_request = false;
        out
    }
    pub fn held(&self, role: TouchRole) -> bool {
        self.pointers.values().any(|p| p.role == role)
    }
    /// Produce the OG ClientInput for this tick. moveVector
    /// matches KeyboardInput convention Vec2(left, forward):
    /// joystick right = right strafe = left impulse negative.
    pub fn client_input(&self) -> ClientInput {
        let j = self.joystick;
        let sprint = self.held(TouchRole::Sprint) || (j.y > SPRINT_DEFLECTION && j.x.abs() < 0.5);
        ClientInput {
            key_presses: Input {
                forward: j.y > 0.12,
                backward: j.y < -0.12,
                left: j.x < -0.12,
                right: j.x > 0.12,
                jump: self.held(TouchRole::Jump),
                shift: self.held(TouchRole::Sneak),
                sprint,
            },
            move_vector: Vec2::new(-j.x, j.y),
        }
    }
    pub fn take_look_delta(&mut self) -> (f32, f32) {
        let out = (self.look_yaw_deg, self.look_pitch_deg);
        self.look_yaw_deg = 0.0;
        self.look_pitch_deg = 0.0;
        out
    }
}

/// C7 number-key hotbar selection (OG keys 1-9 select slots
/// 0-8). Host-testable; Android hardware-keyboard forwarding
/// is not wired yet (stated in ANDROID.md).
pub fn slot_for_number_key(key: u32) -> Option<usize> {
    if (1..=9).contains(&key) {
        Some((key - 1) as usize)
    } else {
        None
    }
}
