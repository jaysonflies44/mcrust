//! Port of `...options.OnlineOptionsScreen` (G2) —
//! TESTED_PARTIAL. Friends/Servers/Realms headers and OG
//! order. Friends list / friend requests / Xbox settings
//! present-but-disabled (no account/friends service);
//! inGameNotification, allowServerListing and
//! realmsNotifications stored.

use crate::net::minecraft::client::gui::components::options_list::{Entry, WidgetSpec};

pub const TITLE_KEY: &str = "options.online.title";

pub fn entries() -> Vec<Entry> {
    vec![
        Entry::Header("options.online.friends.header"),
        Entry::Small(
            WidgetSpec::DisabledCycle {
                label_key: "options.friendsList",
                value_key: "options.off",
            },
            Some(WidgetSpec::DisabledCycle {
                label_key: "options.allowFriendRequests",
                value_key: "options.off",
            }),
        ),
        Entry::Small(
            WidgetSpec::Option("inGameNotification"),
            Some(WidgetSpec::disabled_button(
                "xbox_settings",
                "options.xbox.settings",
            )),
        ),
        Entry::Header("options.online.servers.header"),
        Entry::Big(WidgetSpec::Option("allowServerListing")),
        Entry::Header("options.online.realms.header"),
        Entry::Big(WidgetSpec::Option("realmsNotifications")),
    ]
}
