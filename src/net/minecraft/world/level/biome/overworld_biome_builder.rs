//! Port of `net/minecraft/world/level/biome/OverworldBiomeBuilder`
//! — G8, TESTED_PARTIAL. Decompiled individually 2026-12-31.
//!
//! The overworld multi-noise parameter list is code-generated
//! (the JAR parameter-list JSON is only {"preset":
//! "minecraft:overworld"}), so the tables and slice builders are
//! transcribed here exactly: ranges, biome tables, weirdness
//! slices, pick* helpers, addSurfaceBiome emitting depth 0 and
//! depth 1 points, underground depth span [0.2, 0.9], bottom
//! depth point 1.1. Deferred: debug square-terrain biomes
//! (SharedConstants debug flag false in shipped client), spawn
//! target (already in noise settings JSON), debug strings.

use super::biomes;
use super::climate::{Climate, ParameterPoint};
use super::climate__parameter::Parameter;

type Entries = Vec<(ParameterPoint, i32)>;

fn span(min: f32, max: f32) -> Parameter {
    Parameter::span_f32(min, max)
}

fn span_of(min: Parameter, max: Parameter) -> Parameter {
    Parameter::span_parameters(min, max)
}

fn id(name: &str) -> i32 {
    biomes::id_of(name).expect("builder biome name in registry")
}

pub struct OverworldBiomeBuilder {
    full_range: Parameter,
    temperatures: [Parameter; 5],
    humidities: [Parameter; 5],
    erosions: [Parameter; 7],
    frozen_range: Parameter,
    unfrozen_range: Parameter,
    mushroom_fields_continentalness: Parameter,
    deep_ocean_continentalness: Parameter,
    ocean_continentalness: Parameter,
    coast_continentalness: Parameter,
    inland_continentalness: Parameter,
    near_inland_continentalness: Parameter,
    mid_inland_continentalness: Parameter,
    far_inland_continentalness: Parameter,
}

const OCEANS: [[&str; 5]; 2] = [
    [
        "deep_frozen_ocean",
        "deep_cold_ocean",
        "deep_ocean",
        "deep_lukewarm_ocean",
        "warm_ocean",
    ],
    [
        "frozen_ocean",
        "cold_ocean",
        "ocean",
        "lukewarm_ocean",
        "warm_ocean",
    ],
];

const MIDDLE_BIOMES: [[&str; 5]; 5] = [
    [
        "snowy_plains",
        "snowy_plains",
        "snowy_plains",
        "snowy_taiga",
        "taiga",
    ],
    [
        "plains",
        "plains",
        "forest",
        "taiga",
        "old_growth_spruce_taiga",
    ],
    [
        "flower_forest",
        "plains",
        "forest",
        "birch_forest",
        "dark_forest",
    ],
    ["savanna", "savanna", "forest", "jungle", "jungle"],
    ["desert", "desert", "desert", "desert", "desert"],
];

const MIDDLE_BIOMES_VARIANT: [[Option<&str>; 5]; 5] = [
    [Some("ice_spikes"), None, Some("snowy_taiga"), None, None],
    [
        Some("dappled_forest"),
        None,
        None,
        None,
        Some("old_growth_pine_taiga"),
    ],
    [
        Some("sunflower_plains"),
        None,
        None,
        Some("old_growth_birch_forest"),
        None,
    ],
    [
        None,
        None,
        Some("plains"),
        Some("sparse_jungle"),
        Some("bamboo_jungle"),
    ],
    [None, None, None, None, None],
];

const PLATEAU_BIOMES: [[&str; 5]; 5] = [
    [
        "snowy_plains",
        "snowy_plains",
        "snowy_plains",
        "snowy_taiga",
        "snowy_taiga",
    ],
    [
        "meadow",
        "meadow",
        "forest",
        "taiga",
        "old_growth_spruce_taiga",
    ],
    ["meadow", "meadow", "meadow", "meadow", "pale_garden"],
    [
        "savanna_plateau",
        "savanna_plateau",
        "forest",
        "forest",
        "jungle",
    ],
    [
        "badlands",
        "badlands",
        "badlands",
        "wooded_badlands",
        "wooded_badlands",
    ],
];

const PLATEAU_BIOMES_VARIANT: [[Option<&str>; 5]; 5] = [
    [Some("ice_spikes"), None, None, None, None],
    [
        Some("cherry_grove"),
        None,
        Some("meadow"),
        Some("meadow"),
        Some("old_growth_pine_taiga"),
    ],
    [
        Some("cherry_grove"),
        Some("cherry_grove"),
        Some("forest"),
        Some("birch_forest"),
        None,
    ],
    [None, None, None, None, None],
    [
        Some("eroded_badlands"),
        Some("eroded_badlands"),
        None,
        None,
        None,
    ],
];

const SHATTERED_BIOMES: [[Option<&str>; 5]; 5] = [
    [
        Some("windswept_gravelly_hills"),
        Some("windswept_gravelly_hills"),
        Some("windswept_hills"),
        Some("windswept_forest"),
        Some("windswept_forest"),
    ],
    [
        Some("windswept_gravelly_hills"),
        Some("windswept_gravelly_hills"),
        Some("windswept_hills"),
        Some("windswept_forest"),
        Some("windswept_forest"),
    ],
    [
        Some("windswept_hills"),
        Some("windswept_hills"),
        Some("windswept_hills"),
        Some("windswept_forest"),
        Some("windswept_forest"),
    ],
    [None, None, None, None, None],
    [None, None, None, None, None],
];

impl Default for OverworldBiomeBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl OverworldBiomeBuilder {
    pub fn new() -> OverworldBiomeBuilder {
        let temperatures = [
            span(-1.0, -0.45),
            span(-0.45, -0.15),
            span(-0.15, 0.2),
            span(0.2, 0.55),
            span(0.55, 1.0),
        ];
        OverworldBiomeBuilder {
            full_range: span(-1.0, 1.0),
            temperatures,
            humidities: [
                span(-1.0, -0.35),
                span(-0.35, -0.1),
                span(-0.1, 0.1),
                span(0.1, 0.3),
                span(0.3, 1.0),
            ],
            erosions: [
                span(-1.0, -0.78),
                span(-0.78, -0.375),
                span(-0.375, -0.2225),
                span(-0.2225, 0.05),
                span(0.05, 0.45),
                span(0.45, 0.55),
                span(0.55, 1.0),
            ],
            frozen_range: temperatures[0],
            unfrozen_range: span_of(temperatures[1], temperatures[4]),
            mushroom_fields_continentalness: span(-1.2, -1.05),
            deep_ocean_continentalness: span(-1.05, -0.455),
            ocean_continentalness: span(-0.455, -0.19),
            coast_continentalness: span(-0.19, -0.11),
            inland_continentalness: span(-0.11, 0.55),
            near_inland_continentalness: span(-0.11, 0.03),
            mid_inland_continentalness: span(0.03, 0.3),
            far_inland_continentalness: span(0.3, 1.0),
        }
    }

    pub fn add_biomes(&self, biomes: &mut Entries) {
        self.add_off_coast_biomes(biomes);
        self.add_inland_biomes(biomes);
        self.add_underground_biomes(biomes);
    }

    fn add_off_coast_biomes(&self, biomes: &mut Entries) {
        self.add_surface_biome(
            biomes,
            self.full_range,
            self.full_range,
            self.mushroom_fields_continentalness,
            self.full_range,
            self.full_range,
            0.0,
            id("mushroom_fields"),
        );
        for temperature_index in 0..5 {
            let temperature = self.temperatures[temperature_index];
            self.add_surface_biome(
                biomes,
                temperature,
                self.full_range,
                self.deep_ocean_continentalness,
                self.full_range,
                self.full_range,
                0.0,
                id(OCEANS[0][temperature_index]),
            );
            self.add_surface_biome(
                biomes,
                temperature,
                self.full_range,
                self.ocean_continentalness,
                self.full_range,
                self.full_range,
                0.0,
                id(OCEANS[1][temperature_index]),
            );
        }
    }

    fn add_inland_biomes(&self, biomes: &mut Entries) {
        self.add_mid_slice(biomes, span(-1.0, -0.93333334));
        self.add_high_slice(biomes, span(-0.93333334, -0.7666667));
        self.add_peaks(biomes, span(-0.7666667, -0.56666666));
        self.add_high_slice(biomes, span(-0.56666666, -0.4));
        self.add_mid_slice(biomes, span(-0.4, -0.26666668));
        self.add_low_slice(biomes, span(-0.26666668, -0.05));
        self.add_valleys(biomes, span(-0.05, 0.05));
        self.add_low_slice(biomes, span(0.05, 0.26666668));
        self.add_mid_slice(biomes, span(0.26666668, 0.4));
        self.add_high_slice(biomes, span(0.4, 0.56666666));
        self.add_peaks(biomes, span(0.56666666, 0.7666667));
        self.add_high_slice(biomes, span(0.7666667, 0.93333334));
        self.add_mid_slice(biomes, span(0.93333334, 1.0));
    }

    fn add_peaks(&self, biomes: &mut Entries, weirdness: Parameter) {
        for temperature_index in 0..5 {
            let temperature = self.temperatures[temperature_index];
            for humidity_index in 0..5 {
                let humidity = self.humidities[humidity_index];
                let middle = self.pick_middle_biome(temperature_index, humidity_index, weirdness);
                let middle_or_badlands =
                    self.pick_middle_or_badlands(temperature_index, humidity_index, weirdness);
                let middle_or_badlands_or_slope = self.pick_middle_or_badlands_or_slope(
                    temperature_index,
                    humidity_index,
                    weirdness,
                );
                let plateau = self.pick_plateau_biome(temperature_index, humidity_index, weirdness);
                let shattered =
                    self.pick_shattered_biome(temperature_index, humidity_index, weirdness);
                let shattered_or_savanna = self.maybe_windswept_savanna(
                    temperature_index,
                    humidity_index,
                    weirdness,
                    shattered,
                );
                let peak = self.pick_peak_biome(temperature_index, humidity_index, weirdness);
                let coast_far =
                    span_of(self.coast_continentalness, self.far_inland_continentalness);
                let coast_near =
                    span_of(self.coast_continentalness, self.near_inland_continentalness);
                let mid_far = span_of(
                    self.mid_inland_continentalness,
                    self.far_inland_continentalness,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    coast_far,
                    self.erosions[0],
                    weirdness,
                    0.0,
                    peak,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    coast_near,
                    self.erosions[1],
                    weirdness,
                    0.0,
                    middle_or_badlands_or_slope,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    self.erosions[1],
                    weirdness,
                    0.0,
                    peak,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    coast_near,
                    span_of(self.erosions[2], self.erosions[3]),
                    weirdness,
                    0.0,
                    middle,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    self.erosions[2],
                    weirdness,
                    0.0,
                    plateau,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.mid_inland_continentalness,
                    self.erosions[3],
                    weirdness,
                    0.0,
                    middle_or_badlands,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.far_inland_continentalness,
                    self.erosions[3],
                    weirdness,
                    0.0,
                    plateau,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    coast_far,
                    self.erosions[4],
                    weirdness,
                    0.0,
                    middle,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    coast_near,
                    self.erosions[5],
                    weirdness,
                    0.0,
                    shattered_or_savanna,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    self.erosions[5],
                    weirdness,
                    0.0,
                    shattered,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    coast_far,
                    self.erosions[6],
                    weirdness,
                    0.0,
                    middle,
                );
            }
        }
    }

    fn add_high_slice(&self, biomes: &mut Entries, weirdness: Parameter) {
        for temperature_index in 0..5 {
            let temperature = self.temperatures[temperature_index];
            for humidity_index in 0..5 {
                let humidity = self.humidities[humidity_index];
                let middle = self.pick_middle_biome(temperature_index, humidity_index, weirdness);
                let middle_or_badlands =
                    self.pick_middle_or_badlands(temperature_index, humidity_index, weirdness);
                let middle_or_badlands_or_slope = self.pick_middle_or_badlands_or_slope(
                    temperature_index,
                    humidity_index,
                    weirdness,
                );
                let plateau = self.pick_plateau_biome(temperature_index, humidity_index, weirdness);
                let shattered =
                    self.pick_shattered_biome(temperature_index, humidity_index, weirdness);
                let middle_or_savanna = self.maybe_windswept_savanna(
                    temperature_index,
                    humidity_index,
                    weirdness,
                    middle,
                );
                let slope = self.pick_slope_biome(temperature_index, humidity_index, weirdness);
                let peak = self.pick_peak_biome(temperature_index, humidity_index, weirdness);
                let coast_far =
                    span_of(self.coast_continentalness, self.far_inland_continentalness);
                let coast_near =
                    span_of(self.coast_continentalness, self.near_inland_continentalness);
                let mid_far = span_of(
                    self.mid_inland_continentalness,
                    self.far_inland_continentalness,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.coast_continentalness,
                    span_of(self.erosions[0], self.erosions[1]),
                    weirdness,
                    0.0,
                    middle,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.near_inland_continentalness,
                    self.erosions[0],
                    weirdness,
                    0.0,
                    slope,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    self.erosions[0],
                    weirdness,
                    0.0,
                    peak,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.near_inland_continentalness,
                    self.erosions[1],
                    weirdness,
                    0.0,
                    middle_or_badlands_or_slope,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    self.erosions[1],
                    weirdness,
                    0.0,
                    slope,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    coast_near,
                    span_of(self.erosions[2], self.erosions[3]),
                    weirdness,
                    0.0,
                    middle,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    self.erosions[2],
                    weirdness,
                    0.0,
                    plateau,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.mid_inland_continentalness,
                    self.erosions[3],
                    weirdness,
                    0.0,
                    middle_or_badlands,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.far_inland_continentalness,
                    self.erosions[3],
                    weirdness,
                    0.0,
                    plateau,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    coast_far,
                    self.erosions[4],
                    weirdness,
                    0.0,
                    middle,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    coast_near,
                    self.erosions[5],
                    weirdness,
                    0.0,
                    middle_or_savanna,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    self.erosions[5],
                    weirdness,
                    0.0,
                    shattered,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    coast_far,
                    self.erosions[6],
                    weirdness,
                    0.0,
                    middle,
                );
            }
        }
    }

    fn add_swamp_entries(&self, biomes: &mut Entries, weirdness: Parameter) {
        self.add_surface_biome(
            biomes,
            span_of(self.temperatures[1], self.temperatures[2]),
            self.full_range,
            span_of(
                self.near_inland_continentalness,
                self.far_inland_continentalness,
            ),
            self.erosions[6],
            weirdness,
            0.0,
            id("swamp"),
        );
        self.add_surface_biome(
            biomes,
            span_of(self.temperatures[3], self.temperatures[4]),
            self.full_range,
            span_of(
                self.near_inland_continentalness,
                self.far_inland_continentalness,
            ),
            self.erosions[6],
            weirdness,
            0.0,
            id("mangrove_swamp"),
        );
    }

    fn add_mid_slice(&self, biomes: &mut Entries, weirdness: Parameter) {
        self.add_surface_biome(
            biomes,
            self.full_range,
            self.full_range,
            self.coast_continentalness,
            span_of(self.erosions[0], self.erosions[2]),
            weirdness,
            0.0,
            id("stony_shore"),
        );
        self.add_swamp_entries(biomes, weirdness);
        for temperature_index in 0..5 {
            let temperature = self.temperatures[temperature_index];
            for humidity_index in 0..5 {
                let humidity = self.humidities[humidity_index];
                let middle = self.pick_middle_biome(temperature_index, humidity_index, weirdness);
                let middle_or_badlands =
                    self.pick_middle_or_badlands(temperature_index, humidity_index, weirdness);
                let middle_or_badlands_or_slope = self.pick_middle_or_badlands_or_slope(
                    temperature_index,
                    humidity_index,
                    weirdness,
                );
                let shattered =
                    self.pick_shattered_biome(temperature_index, humidity_index, weirdness);
                let plateau = self.pick_plateau_biome(temperature_index, humidity_index, weirdness);
                let beach = self.pick_beach_biome(temperature_index);
                let middle_or_savanna = self.maybe_windswept_savanna(
                    temperature_index,
                    humidity_index,
                    weirdness,
                    middle,
                );
                let shattered_coast =
                    self.pick_shattered_coast_biome(temperature_index, humidity_index, weirdness);
                let slope = self.pick_slope_biome(temperature_index, humidity_index, weirdness);
                let near_far = span_of(
                    self.near_inland_continentalness,
                    self.far_inland_continentalness,
                );
                let near_mid = span_of(
                    self.near_inland_continentalness,
                    self.mid_inland_continentalness,
                );
                let mid_far = span_of(
                    self.mid_inland_continentalness,
                    self.far_inland_continentalness,
                );
                let coast_far =
                    span_of(self.coast_continentalness, self.far_inland_continentalness);
                let coast_near =
                    span_of(self.coast_continentalness, self.near_inland_continentalness);
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    near_far,
                    self.erosions[0],
                    weirdness,
                    0.0,
                    slope,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    near_mid,
                    self.erosions[1],
                    weirdness,
                    0.0,
                    middle_or_badlands_or_slope,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.far_inland_continentalness,
                    self.erosions[1],
                    weirdness,
                    0.0,
                    if temperature_index == 0 {
                        slope
                    } else {
                        plateau
                    },
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.near_inland_continentalness,
                    self.erosions[2],
                    weirdness,
                    0.0,
                    middle,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.mid_inland_continentalness,
                    self.erosions[2],
                    weirdness,
                    0.0,
                    middle_or_badlands,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.far_inland_continentalness,
                    self.erosions[2],
                    weirdness,
                    0.0,
                    plateau,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    coast_near,
                    self.erosions[3],
                    weirdness,
                    0.0,
                    middle,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    self.erosions[3],
                    weirdness,
                    0.0,
                    middle_or_badlands,
                );
                if weirdness.max < 0 {
                    self.add_surface_biome(
                        biomes,
                        temperature,
                        humidity,
                        self.coast_continentalness,
                        self.erosions[4],
                        weirdness,
                        0.0,
                        beach,
                    );
                    self.add_surface_biome(
                        biomes,
                        temperature,
                        humidity,
                        near_far,
                        self.erosions[4],
                        weirdness,
                        0.0,
                        middle,
                    );
                } else {
                    self.add_surface_biome(
                        biomes,
                        temperature,
                        humidity,
                        coast_far,
                        self.erosions[4],
                        weirdness,
                        0.0,
                        middle,
                    );
                }
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.coast_continentalness,
                    self.erosions[5],
                    weirdness,
                    0.0,
                    shattered_coast,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.near_inland_continentalness,
                    self.erosions[5],
                    weirdness,
                    0.0,
                    middle_or_savanna,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    self.erosions[5],
                    weirdness,
                    0.0,
                    shattered,
                );
                if weirdness.max < 0 {
                    self.add_surface_biome(
                        biomes,
                        temperature,
                        humidity,
                        self.coast_continentalness,
                        self.erosions[6],
                        weirdness,
                        0.0,
                        beach,
                    );
                } else {
                    self.add_surface_biome(
                        biomes,
                        temperature,
                        humidity,
                        self.coast_continentalness,
                        self.erosions[6],
                        weirdness,
                        0.0,
                        middle,
                    );
                }
                if temperature_index == 0 {
                    self.add_surface_biome(
                        biomes,
                        temperature,
                        humidity,
                        near_far,
                        self.erosions[6],
                        weirdness,
                        0.0,
                        middle,
                    );
                }
            }
        }
    }

    fn add_low_slice(&self, biomes: &mut Entries, weirdness: Parameter) {
        self.add_surface_biome(
            biomes,
            self.full_range,
            self.full_range,
            self.coast_continentalness,
            span_of(self.erosions[0], self.erosions[2]),
            weirdness,
            0.0,
            id("stony_shore"),
        );
        self.add_swamp_entries(biomes, weirdness);
        for temperature_index in 0..5 {
            let temperature = self.temperatures[temperature_index];
            for humidity_index in 0..5 {
                let humidity = self.humidities[humidity_index];
                let middle = self.pick_middle_biome(temperature_index, humidity_index, weirdness);
                let middle_or_badlands =
                    self.pick_middle_or_badlands(temperature_index, humidity_index, weirdness);
                let middle_or_badlands_or_slope = self.pick_middle_or_badlands_or_slope(
                    temperature_index,
                    humidity_index,
                    weirdness,
                );
                let beach = self.pick_beach_biome(temperature_index);
                let middle_or_savanna = self.maybe_windswept_savanna(
                    temperature_index,
                    humidity_index,
                    weirdness,
                    middle,
                );
                let shattered_coast =
                    self.pick_shattered_coast_biome(temperature_index, humidity_index, weirdness);
                let near_far = span_of(
                    self.near_inland_continentalness,
                    self.far_inland_continentalness,
                );
                let mid_far = span_of(
                    self.mid_inland_continentalness,
                    self.far_inland_continentalness,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.near_inland_continentalness,
                    span_of(self.erosions[0], self.erosions[1]),
                    weirdness,
                    0.0,
                    middle_or_badlands,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    span_of(self.erosions[0], self.erosions[1]),
                    weirdness,
                    0.0,
                    middle_or_badlands_or_slope,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.near_inland_continentalness,
                    span_of(self.erosions[2], self.erosions[3]),
                    weirdness,
                    0.0,
                    middle,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    span_of(self.erosions[2], self.erosions[3]),
                    weirdness,
                    0.0,
                    middle_or_badlands,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.coast_continentalness,
                    span_of(self.erosions[3], self.erosions[4]),
                    weirdness,
                    0.0,
                    beach,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    near_far,
                    self.erosions[4],
                    weirdness,
                    0.0,
                    middle,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.coast_continentalness,
                    self.erosions[5],
                    weirdness,
                    0.0,
                    shattered_coast,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.near_inland_continentalness,
                    self.erosions[5],
                    weirdness,
                    0.0,
                    middle_or_savanna,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    mid_far,
                    self.erosions[5],
                    weirdness,
                    0.0,
                    middle,
                );
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    self.coast_continentalness,
                    self.erosions[6],
                    weirdness,
                    0.0,
                    beach,
                );
                if temperature_index == 0 {
                    self.add_surface_biome(
                        biomes,
                        temperature,
                        humidity,
                        near_far,
                        self.erosions[6],
                        weirdness,
                        0.0,
                        middle,
                    );
                }
            }
        }
    }

    fn add_valleys(&self, biomes: &mut Entries, weirdness: Parameter) {
        let coast_far = span_of(self.coast_continentalness, self.far_inland_continentalness);
        let inland_far = span_of(self.inland_continentalness, self.far_inland_continentalness);
        let frozen_river = id("frozen_river");
        let river = id("river");
        self.add_surface_biome(
            biomes,
            self.frozen_range,
            self.full_range,
            self.coast_continentalness,
            span_of(self.erosions[0], self.erosions[1]),
            weirdness,
            0.0,
            if weirdness.max < 0 {
                id("stony_shore")
            } else {
                frozen_river
            },
        );
        self.add_surface_biome(
            biomes,
            self.unfrozen_range,
            self.full_range,
            self.coast_continentalness,
            span_of(self.erosions[0], self.erosions[1]),
            weirdness,
            0.0,
            if weirdness.max < 0 {
                id("stony_shore")
            } else {
                river
            },
        );
        self.add_surface_biome(
            biomes,
            self.frozen_range,
            self.full_range,
            self.near_inland_continentalness,
            span_of(self.erosions[0], self.erosions[1]),
            weirdness,
            0.0,
            frozen_river,
        );
        self.add_surface_biome(
            biomes,
            self.unfrozen_range,
            self.full_range,
            self.near_inland_continentalness,
            span_of(self.erosions[0], self.erosions[1]),
            weirdness,
            0.0,
            river,
        );
        self.add_surface_biome(
            biomes,
            self.frozen_range,
            self.full_range,
            coast_far,
            span_of(self.erosions[2], self.erosions[5]),
            weirdness,
            0.0,
            frozen_river,
        );
        self.add_surface_biome(
            biomes,
            self.unfrozen_range,
            self.full_range,
            coast_far,
            span_of(self.erosions[2], self.erosions[5]),
            weirdness,
            0.0,
            river,
        );
        self.add_surface_biome(
            biomes,
            self.frozen_range,
            self.full_range,
            self.coast_continentalness,
            self.erosions[6],
            weirdness,
            0.0,
            frozen_river,
        );
        self.add_surface_biome(
            biomes,
            self.unfrozen_range,
            self.full_range,
            self.coast_continentalness,
            self.erosions[6],
            weirdness,
            0.0,
            river,
        );
        self.add_surface_biome(
            biomes,
            span_of(self.temperatures[1], self.temperatures[2]),
            self.full_range,
            inland_far,
            self.erosions[6],
            weirdness,
            0.0,
            id("swamp"),
        );
        self.add_surface_biome(
            biomes,
            span_of(self.temperatures[3], self.temperatures[4]),
            self.full_range,
            inland_far,
            self.erosions[6],
            weirdness,
            0.0,
            id("mangrove_swamp"),
        );
        self.add_surface_biome(
            biomes,
            self.frozen_range,
            self.full_range,
            inland_far,
            self.erosions[6],
            weirdness,
            0.0,
            frozen_river,
        );
        for temperature_index in 0..5 {
            let temperature = self.temperatures[temperature_index];
            for humidity_index in 0..5 {
                let humidity = self.humidities[humidity_index];
                let middle_or_badlands =
                    self.pick_middle_or_badlands(temperature_index, humidity_index, weirdness);
                self.add_surface_biome(
                    biomes,
                    temperature,
                    humidity,
                    span_of(
                        self.mid_inland_continentalness,
                        self.far_inland_continentalness,
                    ),
                    span_of(self.erosions[0], self.erosions[1]),
                    weirdness,
                    0.0,
                    middle_or_badlands,
                );
            }
        }
    }

    fn add_underground_biomes(&self, biomes: &mut Entries) {
        self.add_underground_biome(
            biomes,
            self.full_range,
            span(-1.0, 0.7),
            span(0.8, 1.0),
            self.full_range,
            self.full_range,
            0.0,
            id("dripstone_caves"),
        );
        self.add_underground_biome(
            biomes,
            self.full_range,
            span(0.7, 1.0),
            self.full_range,
            self.full_range,
            self.full_range,
            0.0,
            id("lush_caves"),
        );
        self.add_underground_biome(
            biomes,
            self.full_range,
            span(-1.0, 0.7),
            span_of(self.coast_continentalness, self.inland_continentalness),
            span_of(self.erosions[5], self.erosions[6]),
            span(-1.1, -0.85),
            0.0,
            id("sulfur_caves"),
        );
        self.add_bottom_biome(
            biomes,
            self.full_range,
            self.full_range,
            self.full_range,
            span_of(self.erosions[0], self.erosions[1]),
            self.full_range,
            0.0,
            id("deep_dark"),
        );
        self.add_underground_biome(
            biomes,
            span(-1.0, -0.8),
            span(-1.0, 0.7),
            span_of(self.deep_ocean_continentalness, self.ocean_continentalness),
            self.full_range,
            span(0.5, 1.1),
            0.0,
            id("ice_caves"),
        );
    }

    fn pick_middle_biome(
        &self,
        temperature_index: usize,
        humidity_index: usize,
        weirdness: Parameter,
    ) -> i32 {
        if weirdness.max < 0 {
            return id(MIDDLE_BIOMES[temperature_index][humidity_index]);
        }
        match MIDDLE_BIOMES_VARIANT[temperature_index][humidity_index] {
            Some(variant) => id(variant),
            None => id(MIDDLE_BIOMES[temperature_index][humidity_index]),
        }
    }

    fn pick_middle_or_badlands(
        &self,
        temperature_index: usize,
        humidity_index: usize,
        weirdness: Parameter,
    ) -> i32 {
        if temperature_index == 4 {
            self.pick_badlands_biome(humidity_index, weirdness)
        } else {
            self.pick_middle_biome(temperature_index, humidity_index, weirdness)
        }
    }

    fn pick_middle_or_badlands_or_slope(
        &self,
        temperature_index: usize,
        humidity_index: usize,
        weirdness: Parameter,
    ) -> i32 {
        if temperature_index == 0 {
            self.pick_slope_biome(temperature_index, humidity_index, weirdness)
        } else {
            self.pick_middle_or_badlands(temperature_index, humidity_index, weirdness)
        }
    }

    fn maybe_windswept_savanna(
        &self,
        temperature_index: usize,
        humidity_index: usize,
        weirdness: Parameter,
        underlying: i32,
    ) -> i32 {
        if temperature_index > 1 && humidity_index < 4 && weirdness.max >= 0 {
            id("windswept_savanna")
        } else {
            underlying
        }
    }

    fn pick_shattered_coast_biome(
        &self,
        temperature_index: usize,
        humidity_index: usize,
        weirdness: Parameter,
    ) -> i32 {
        let beach_or_middle = if weirdness.max >= 0 {
            self.pick_middle_biome(temperature_index, humidity_index, weirdness)
        } else {
            self.pick_beach_biome(temperature_index)
        };
        self.maybe_windswept_savanna(
            temperature_index,
            humidity_index,
            weirdness,
            beach_or_middle,
        )
    }

    fn pick_beach_biome(&self, temperature_index: usize) -> i32 {
        if temperature_index == 0 {
            id("snowy_beach")
        } else if temperature_index == 4 {
            id("desert")
        } else {
            id("beach")
        }
    }

    fn pick_badlands_biome(&self, humidity_index: usize, weirdness: Parameter) -> i32 {
        if humidity_index < 2 {
            if weirdness.max < 0 {
                id("badlands")
            } else {
                id("eroded_badlands")
            }
        } else if humidity_index < 3 {
            id("badlands")
        } else {
            id("wooded_badlands")
        }
    }

    fn pick_plateau_biome(
        &self,
        temperature_index: usize,
        humidity_index: usize,
        weirdness: Parameter,
    ) -> i32 {
        if weirdness.max >= 0 {
            if let Some(variant) = PLATEAU_BIOMES_VARIANT[temperature_index][humidity_index] {
                return id(variant);
            }
        }
        id(PLATEAU_BIOMES[temperature_index][humidity_index])
    }

    fn pick_peak_biome(
        &self,
        temperature_index: usize,
        humidity_index: usize,
        weirdness: Parameter,
    ) -> i32 {
        if temperature_index <= 2 {
            if weirdness.max < 0 {
                id("jagged_peaks")
            } else {
                id("frozen_peaks")
            }
        } else if temperature_index == 3 {
            id("stony_peaks")
        } else {
            self.pick_badlands_biome(humidity_index, weirdness)
        }
    }

    fn pick_slope_biome(
        &self,
        temperature_index: usize,
        humidity_index: usize,
        weirdness: Parameter,
    ) -> i32 {
        if temperature_index >= 3 {
            self.pick_plateau_biome(temperature_index, humidity_index, weirdness)
        } else if humidity_index <= 1 {
            id("snowy_slopes")
        } else {
            id("grove")
        }
    }

    fn pick_shattered_biome(
        &self,
        temperature_index: usize,
        humidity_index: usize,
        weirdness: Parameter,
    ) -> i32 {
        match SHATTERED_BIOMES[temperature_index][humidity_index] {
            Some(biome) => id(biome),
            None => self.pick_middle_biome(temperature_index, humidity_index, weirdness),
        }
    }

    #[allow(clippy::too_many_arguments)] // OG addSurfaceBiome shape
    fn add_surface_biome(
        &self,
        biomes: &mut Entries,
        temperature: Parameter,
        humidity: Parameter,
        continentalness: Parameter,
        erosion: Parameter,
        weirdness: Parameter,
        offset: f32,
        biome: i32,
    ) {
        biomes.push((
            Climate::parameters(
                temperature,
                humidity,
                continentalness,
                erosion,
                Parameter::point(0.0),
                weirdness,
                offset,
            ),
            biome,
        ));
        biomes.push((
            Climate::parameters(
                temperature,
                humidity,
                continentalness,
                erosion,
                Parameter::point(1.0),
                weirdness,
                offset,
            ),
            biome,
        ));
    }

    #[allow(clippy::too_many_arguments)] // OG addUndergroundBiome shape
    fn add_underground_biome(
        &self,
        biomes: &mut Entries,
        temperature: Parameter,
        humidity: Parameter,
        continentalness: Parameter,
        erosion: Parameter,
        weirdness: Parameter,
        offset: f32,
        biome: i32,
    ) {
        biomes.push((
            Climate::parameters(
                temperature,
                humidity,
                continentalness,
                erosion,
                span(0.2, 0.9),
                weirdness,
                offset,
            ),
            biome,
        ));
    }

    #[allow(clippy::too_many_arguments)] // OG addBottomBiome shape
    fn add_bottom_biome(
        &self,
        biomes: &mut Entries,
        temperature: Parameter,
        humidity: Parameter,
        continentalness: Parameter,
        erosion: Parameter,
        weirdness: Parameter,
        offset: f32,
        biome: i32,
    ) {
        biomes.push((
            Climate::parameters(
                temperature,
                humidity,
                continentalness,
                erosion,
                Parameter::point(1.1),
                weirdness,
                offset,
            ),
            biome,
        ));
    }
}
