//! Port of `...options.SkinCustomizationScreen` (G2) —
//! TESTED_PARTIAL. PlayerModelPart values in OG order as
//! on/off cycles + mainHand, addSmall. Stored; player
//! model rendering absent (stated).

use crate::net::minecraft::client::gui::components::options_list::{Entry, WidgetSpec};

pub const TITLE_KEY: &str = "options.skinCustomisation.title";

pub fn entries() -> Vec<Entry> {
    let mut widgets: Vec<WidgetSpec> = (0..7).map(WidgetSpec::ModelPart).collect();
    widgets.push(WidgetSpec::Option("mainHand"));
    let mut out = Vec::new();
    let mut i = 0;
    while i < widgets.len() {
        out.push(Entry::Small(widgets[i], widgets.get(i + 1).copied()));
        i += 2;
    }
    out
}
