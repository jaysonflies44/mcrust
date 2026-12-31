//! Port of `.../state/properties/NoteBlockInstrument` — C1,
//! TESTED_PARTIAL. Decompiled individually 2026-12-30: all 27 constants
//! in OG order with serialized names and Type. SoundEvent holders are
//! deferred (sound registry not ported); isTunable = Type.BASE_BLOCK.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    BaseBlock,
    MobHead,
    Custom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoteBlockInstrument {
    Harp,
    Basedrum,
    Snare,
    Hat,
    Bass,
    Flute,
    Bell,
    Guitar,
    Chime,
    Xylophone,
    IronXylophone,
    CowBell,
    Didgeridoo,
    Bit,
    Banjo,
    Pling,
    Trumpet,
    TrumpetExposed,
    TrumpetOxidized,
    TrumpetWeathered,
    Zombie,
    Skeleton,
    Creeper,
    Dragon,
    WitherSkeleton,
    Piglin,
    CustomHead,
}

impl NoteBlockInstrument {
    pub fn get_serialized_name(self) -> &'static str {
        use NoteBlockInstrument::*;
        match self {
            Harp => "harp",
            Basedrum => "basedrum",
            Snare => "snare",
            Hat => "hat",
            Bass => "bass",
            Flute => "flute",
            Bell => "bell",
            Guitar => "guitar",
            Chime => "chime",
            Xylophone => "xylophone",
            IronXylophone => "iron_xylophone",
            CowBell => "cow_bell",
            Didgeridoo => "didgeridoo",
            Bit => "bit",
            Banjo => "banjo",
            Pling => "pling",
            Trumpet => "trumpet",
            TrumpetExposed => "trumpet_exposed",
            TrumpetOxidized => "trumpet_oxidized",
            TrumpetWeathered => "trumpet_weathered",
            Zombie => "zombie",
            Skeleton => "skeleton",
            Creeper => "creeper",
            Dragon => "dragon",
            WitherSkeleton => "wither_skeleton",
            Piglin => "piglin",
            CustomHead => "custom_head",
        }
    }

    pub fn instrument_type(self) -> Type {
        use NoteBlockInstrument::*;
        match self {
            Zombie | Skeleton | Creeper | Dragon | WitherSkeleton | Piglin => Type::MobHead,
            CustomHead => Type::Custom,
            _ => Type::BaseBlock,
        }
    }

    pub fn is_tunable(self) -> bool {
        self.instrument_type() == Type::BaseBlock
    }
}
