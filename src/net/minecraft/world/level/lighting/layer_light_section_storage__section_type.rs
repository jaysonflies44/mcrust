//! Port of `LayerLightSectionStorage$SectionType` — C4,
//! TESTED_PARTIAL. Display strings are OG debug values:
//! EMPTY "2", LIGHT_ONLY "1", LIGHT_AND_DATA "0".

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SectionType {
    Empty,
    LightOnly,
    LightAndData,
}

impl SectionType {
    pub const VALUES: [SectionType; 3] = [
        SectionType::Empty,
        SectionType::LightOnly,
        SectionType::LightAndData,
    ];

    pub fn display(self) -> &'static str {
        match self {
            SectionType::Empty => "2",
            SectionType::LightOnly => "1",
            SectionType::LightAndData => "0",
        }
    }
}
