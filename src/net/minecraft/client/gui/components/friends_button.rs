//! Port of `net/minecraft/client/gui/components/FriendsButton`
//! (G1 subset) — TESTED_PARTIAL. Sprite friends/friends
//! scaled 16, height 20, active = friendsAvailable, label
//! gui.friends.open. Notification badges / social manager
//! deferred (no friends system; present-but-disabled on
//! the title screen, Jayson G1 rule).

use super::button::Button;

pub const SPRITE: &str = "friends/friends";
pub const ICON_SIZE: i32 = 16;
pub const MESSAGE_KEY: &str = "gui.friends.open";

pub fn friends_button(x: i32, y: i32, width: i32, available: bool) -> Button {
    let button = Button::icon_only("friends", x, y, width, MESSAGE_KEY, SPRITE, ICON_SIZE);
    if available {
        button
    } else {
        button.disabled()
    }
}
