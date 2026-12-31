//! Port of `net/minecraft/client/CloudStatus` (G2 subset)
//! — TESTED_PARTIAL. OFF/FAST/FANCY with boolean codec
//! (false=off, true=fancy); captions options.clouds.*.
//! Clouds absent: option present-but-disabled.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudStatus {
    Off,
    Fast,
    Fancy,
}

impl CloudStatus {
    pub const VALUES: [CloudStatus; 3] = [CloudStatus::Off, CloudStatus::Fast, CloudStatus::Fancy];
    pub fn caption_key(&self) -> &'static str {
        match self {
            CloudStatus::Off => "options.off",
            CloudStatus::Fast => "options.clouds.fast",
            CloudStatus::Fancy => "options.clouds.fancy",
        }
    }
}
