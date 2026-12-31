//! G12 sound engine glue (platform, no new game rules):
//! resolves OG sound events from the runtime-downloaded
//! sounds.json (official asset index, hash-verified by
//! the Java downloader; nothing embedded), applies the
//! OG SoundEngine volume/pitch/attenuation formulas, and
//! queues playback commands for the Android Java player
//! (SoundPool short sounds, MediaPlayer stream/loop/
//! music). Host-testable: commands are plain data.
//!
//! OG formulas (decompiled SoundEngine/Options/Sound):
//! - instanceVolume = instance.volume * sound.volume
//! - volume = clamp(instanceVolume,0,1) *
//!   clamp(finalCategoryVolume,0,1) * gainBySource,
//!   finalCategoryVolume = category * master (master
//!   itself for MASTER)
//! - pitch = clamp(instance.pitch * sound.pitch, 0.5, 2)
//! - attenuationDistance = max(instanceVolume,1) *
//!   sound.attenuationDistance (default 16); LINEAR
//!   attenuation is the OpenAL linear model
//!   gain = clamp(1 - distance/attenuationDistance)
//!   (stated adaptation: OpenAL also pans/HRTFs; here
//!   stereo pan = dot(dir, right) with constant-power
//!   L/R, computed in Rust, applied by Java)
//! - volume == 0 skips playback except MUSIC (which
//!   starts silently in OG so the track position is
//!   kept; here the command is still queued at 0).

use std::collections::HashMap;

use crate::net::minecraft::client::resources::sounds::abstract_sound_instance::AbstractSoundInstance;
use crate::net::minecraft::client::resources::sounds::biome_ambient_sounds_handler::BiomeAmbientSoundsHandler;
use crate::net::minecraft::client::resources::sounds::simple_sound_instance;
use crate::net::minecraft::client::resources::sounds::sound::{Sound, SoundType};
use crate::net::minecraft::client::resources::sounds::sound_instance::Attenuation;
use crate::net::minecraft::client::resources::sounds::under_liquid_ambient_sound_instance::UnderLiquidAmbientSoundInstance;
use crate::net::minecraft::client::resources::sounds::underwater_ambient_sound_handler::UnderwaterAmbientSoundHandler;
use crate::net::minecraft::client::sounds::music_manager::{
    MusicAction, MusicFrequency, MusicManager,
};
use crate::net::minecraft::client::sounds::weighed_sound_events::WeighedSoundEvents;
use crate::net::minecraft::core::block_pos::BlockPos;
use crate::net::minecraft::sounds::music::Music;
use crate::net::minecraft::sounds::sound_events;
use crate::net::minecraft::sounds::sound_source::SoundSource;
use crate::net::minecraft::util::mth;
use crate::net::minecraft::util::random_source::RandomSource;
use crate::net::minecraft::world::attribute::ambient_mood_settings::LEGACY_CAVE_SETTINGS;
use crate::net::minecraft::world::level::block::sounds::block_sound_set::BlockSoundSet;
use crate::net::minecraft::world::level::levelgen::legacy_random_source::LegacyRandomSource;
use crate::net::minecraft::world::level::levelgen::random_support;

use super::json::{self, Value};

/// Starter-scope events whose .ogg files are downloaded
/// on first launch (SFX set) — block sets for the ten
/// wired sound sets (stone/grass/gravel/wood/sand/glass
/// plus snow/ice/packed_ice/blue_ice from the H surface
/// set) plus every wired non-block event: 80 events,
/// 228 unique .ogg files in asset index 36.
/// Music events are enumerated separately: their tracks
/// (42 unique files, ~133.5 MB in index 36) download
/// on demand when MusicManager selects them, hash-
/// verified into the same cache (stated subset; OG
/// downloads the whole 485 MB asset index up front).
pub const SFX_EVENTS: &[&str] = &[
    "block.stone.break",
    "block.stone.step",
    "block.stone.place",
    "block.stone.hit",
    "block.stone.fall",
    "block.grass.break",
    "block.grass.step",
    "block.grass.place",
    "block.grass.hit",
    "block.grass.fall",
    "block.gravel.break",
    "block.gravel.step",
    "block.gravel.place",
    "block.gravel.hit",
    "block.gravel.fall",
    "block.wood.break",
    "block.wood.step",
    "block.wood.place",
    "block.wood.hit",
    "block.wood.fall",
    "block.sand.break",
    "block.sand.step",
    "block.sand.place",
    "block.sand.hit",
    "block.sand.fall",
    "block.glass.break",
    "block.glass.step",
    "block.glass.place",
    "block.glass.hit",
    "block.glass.fall",
    "block.snow.break",
    "block.snow.step",
    "block.snow.place",
    "block.snow.hit",
    "block.snow.fall",
    "block.ice.break",
    "block.ice.step",
    "block.ice.place",
    "block.ice.hit",
    "block.ice.fall",
    "block.packed_ice.break",
    "block.packed_ice.step",
    "block.packed_ice.place",
    "block.packed_ice.hit",
    "block.packed_ice.fall",
    "block.blue_ice.break",
    "block.blue_ice.step",
    "block.blue_ice.place",
    "block.blue_ice.hit",
    "block.blue_ice.fall",
    sound_events::UI_BUTTON_CLICK,
    sound_events::PLAYER_HURT,
    sound_events::PLAYER_HURT_DROWN,
    sound_events::PLAYER_HURT_ON_FIRE,
    sound_events::PLAYER_DEATH,
    sound_events::PLAYER_SMALL_FALL,
    sound_events::PLAYER_BIG_FALL,
    sound_events::PLAYER_SPLASH,
    sound_events::PLAYER_SPLASH_HIGH_SPEED,
    sound_events::PLAYER_SWIM,
    sound_events::PLAYER_LEVELUP,
    sound_events::EXPERIENCE_ORB_PICKUP,
    sound_events::ITEM_PICKUP,
    sound_events::GENERIC_BURN,
    sound_events::GENERIC_EXTINGUISH_FIRE,
    sound_events::BUCKET_FILL,
    sound_events::BUCKET_FILL_LAVA,
    sound_events::BUCKET_EMPTY,
    sound_events::BUCKET_EMPTY_LAVA,
    sound_events::WATER_AMBIENT,
    sound_events::LAVA_AMBIENT,
    sound_events::LAVA_POP,
    sound_events::LAVA_EXTINGUISH,
    sound_events::AMBIENT_CAVE,
    sound_events::AMBIENT_UNDERWATER_ENTER,
    sound_events::AMBIENT_UNDERWATER_EXIT,
    sound_events::AMBIENT_UNDERWATER_LOOP,
    sound_events::AMBIENT_UNDERWATER_LOOP_ADDITIONS,
    sound_events::AMBIENT_UNDERWATER_LOOP_ADDITIONS_RARE,
    sound_events::AMBIENT_UNDERWATER_LOOP_ADDITIONS_ULTRA_RARE,
];

/// Music events in the wired selection subset
/// (Musics.MENU/GAME/CREATIVE via dimension defaults;
/// biome music overrides deferred, stated).
pub const MUSIC_EVENTS: &[&str] = &[
    sound_events::MUSIC_MENU,
    sound_events::MUSIC_GAME,
    sound_events::MUSIC_CREATIVE,
];

/// OG com.mojang.blaze3d.audio.Library channel pools
/// (decompiled I3): total channel count from the
/// OpenAL device, DEFAULT_CHANNEL_COUNT 30 when
/// unknown; streaming = clamp((int)sqrt(total),2,8),
/// static = clamp(total-streaming,8,255).
/// CountingChannelPool.acquire returns null at the
/// limit -- the new sound is dropped, an already
/// playing channel is NEVER stolen/cut. Android
/// SoundPool steals the lowest-priority stream at
/// maxStreams instead, so the Java player mirrors
/// this allocator (maxStreams 25 + active-stream
/// tracking with duration expiry, skip-new at cap)
/// and MediaPlayer streaming is capped at 5.
pub const DEFAULT_TOTAL_CHANNELS: i32 = 30;

pub fn streaming_channel_count(total: i32) -> i32 {
    ((total as f64).sqrt() as i32).clamp(2, 8)
}

pub fn static_channel_count(total: i32) -> i32 {
    (total - streaming_channel_count(total)).clamp(8, 255)
}

/// Static-pool size at the OG default total (25).
pub const STATIC_CHANNELS: i32 = 25;
/// Streaming-pool size at the OG default total (5).
pub const STREAMING_CHANNELS: i32 = 5;

/// CountingChannelPool mirror: acquire fails (false)
/// at the limit instead of stealing.
#[derive(Clone, Debug)]
pub struct ChannelPool {
    limit: i32,
    active: std::collections::HashSet<u64>,
}

impl ChannelPool {
    pub fn new(limit: i32) -> Self {
        Self {
            limit,
            active: std::collections::HashSet::new(),
        }
    }
    pub fn acquire(&mut self, id: u64) -> bool {
        if self.active.len() as i32 >= self.limit {
            return false;
        }
        self.active.insert(id);
        true
    }
    pub fn release(&mut self, id: u64) -> bool {
        self.active.remove(&id)
    }
    pub fn used(&self) -> i32 {
        self.active.len() as i32
    }
    pub fn max(&self) -> i32 {
        self.limit
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlayCommand {
    pub id: u64,
    pub event: String,
    /// Path under the sounds cache dir, e.g.
    /// "sounds/dig/grass1.ogg".
    pub path: String,
    pub volume: f32,
    pub pitch: f32,
    /// -1 left .. 1 right.
    pub pan: f32,
    pub looping: bool,
    /// stream=true in sounds.json (MediaPlayer in Java).
    pub stream: bool,
    pub source: SoundSource,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SoundCommand {
    Play(PlayCommand),
    Stop {
        id: u64,
    },
    SetVolume {
        id: u64,
        volume: f32,
    },
    /// Pause/resume everything except MUSIC+UI
    /// (Minecraft pause: pauseAllExcept(MUSIC, UI)).
    PauseAllExceptMusicUi,
    ResumeAll,
}

struct LongInstance {
    id: u64,
    source: SoundSource,
    /// Instance volume before category/gain (for
    /// refreshCategoryVolume recomputation).
    instance_volume: f32,
    sound_volume: f32,
}

pub struct SoundEngine {
    registry: HashMap<String, WeighedSoundEvents>,
    pub loaded: bool,
    volumes: [f32; 11],
    gain_by_source: [f32; 11],
    listener: (f64, f64, f64),
    listener_yaw_deg: f32,
    random: Box<dyn RandomSource + Send>,
    queue: Vec<SoundCommand>,
    next_id: u64,
    music_manager: MusicManager,
    music_instance: Option<LongInstance>,
    music_active: bool,
    underwater_loop: Option<LongInstance>,
    underwater_fade: Option<UnderLiquidAmbientSoundInstance>,
    was_underwater: bool,
    cave_handler: BiomeAmbientSoundsHandler,
    underwater_handler: UnderwaterAmbientSoundHandler,
    /// Entity moveDist/nextStep step-sound tracker.
    move_dist: f32,
    next_step: f32,
    pub unknown_events: Vec<String>,
}

impl Default for SoundEngine {
    fn default() -> Self {
        Self::new()
    }
}

pub fn source_index(source: SoundSource) -> usize {
    SoundSource::VALUES
        .iter()
        .position(|s| *s == source)
        .unwrap_or(0)
}

/// Options.getFinalSoundSourceVolume.
pub fn final_category_volume(volumes: &[f32; 11], source: SoundSource) -> f32 {
    if source == SoundSource::Master {
        volumes[source_index(SoundSource::Master)]
    } else {
        volumes[source_index(source)] * volumes[source_index(SoundSource::Master)]
    }
}

/// SoundEngine.calculateVolume.
pub fn calculate_volume(
    instance_volume: f32,
    source: SoundSource,
    volumes: &[f32; 11],
    gain: f32,
) -> f32 {
    instance_volume.clamp(0.0, 1.0) * final_category_volume(volumes, source).clamp(0.0, 1.0) * gain
}

/// SoundEngine.calculatePitch.
pub fn calculate_pitch(instance_pitch: f32) -> f32 {
    instance_pitch.clamp(0.5, 2.0)
}

/// OpenAL linear attenuation gain.
pub fn linear_attenuation_gain(distance: f64, attenuation_distance: f32) -> f32 {
    if attenuation_distance <= 0.0 {
        return 0.0;
    }
    (1.0 - distance as f32 / attenuation_distance).clamp(0.0, 1.0)
}

impl SoundEngine {
    pub fn new() -> Self {
        Self {
            registry: HashMap::new(),
            loaded: false,
            volumes: [1.0; 11],
            gain_by_source: [1.0; 11],
            listener: (0.0, 0.0, 0.0),
            listener_yaw_deg: 0.0,
            random: Box::new(LegacyRandomSource::new(
                random_support::generate_unique_seed(),
            )),
            queue: Vec::new(),
            next_id: 1,
            music_manager: MusicManager::new(MusicFrequency::Default),
            music_instance: None,
            music_active: false,
            underwater_loop: None,
            underwater_fade: None,
            was_underwater: false,
            cave_handler: BiomeAmbientSoundsHandler::new(),
            underwater_handler: UnderwaterAmbientSoundHandler::new(),
            move_dist: 0.0,
            next_step: 1.0,
            unknown_events: Vec::new(),
        }
    }

    pub fn with_seed(seed: i64) -> Self {
        let mut engine = Self::new();
        engine.random = Box::new(LegacyRandomSource::new(seed));
        engine
    }

    /// Parse the runtime sounds.json (SoundManager
    /// preparations subset: every event, serializer
    /// defaults). Returns the event count.
    pub fn load_sounds_json(&mut self, text: &str) -> Result<usize, String> {
        let root = json::parse(text).map_err(|e| format!("sounds.json: {e}"))?;
        let object = root
            .as_object()
            .ok_or("sounds.json: root is not an object")?;
        let mut registry = HashMap::new();
        for (event, value) in object {
            let mut weighed = WeighedSoundEvents {
                list: Vec::new(),
                subtitle: value
                    .get("subtitle")
                    .and_then(Value::as_str)
                    .map(str::to_string),
            };
            if let Some(sounds) = value.get("sounds").and_then(Value::as_array) {
                for entry in sounds {
                    weighed.list.push(parse_sound_entry(entry));
                }
            }
            registry.insert(event.clone(), weighed);
        }
        let count = registry.len();
        self.registry = registry;
        self.loaded = true;
        Ok(count)
    }

    pub fn event_count(&self) -> usize {
        self.registry.len()
    }

    /// Unique .ogg paths an event set needs (type=event
    /// resolved recursively), sorted. This is the exact
    /// download enumeration the Java downloader mirrors
    /// from sounds.json + the asset index.
    pub fn needed_files(&self, events: &[&str]) -> Vec<String> {
        let mut files = Vec::new();
        for event in events {
            self.collect_files(event, &mut files, 0);
        }
        files.sort();
        files.dedup();
        files
    }

    fn collect_files(&self, event: &str, out: &mut Vec<String>, depth: u32) {
        if depth > 8 {
            return;
        }
        if let Some(weighed) = self.registry.get(event) {
            for sound in &weighed.list {
                match sound.kind {
                    SoundType::File => out.push(sound.get_path()),
                    SoundType::SoundEvent => self.collect_files(&sound.location, out, depth + 1),
                }
            }
        }
    }

    pub fn set_volumes(&mut self, volumes: [f32; 11]) {
        self.volumes = volumes;
    }

    pub fn set_listener(&mut self, pos: (f64, f64, f64), yaw_deg: f32) {
        self.listener = pos;
        self.listener_yaw_deg = yaw_deg;
    }

    pub fn take_commands(&mut self) -> Vec<SoundCommand> {
        std::mem::take(&mut self.queue)
    }

    /// OG wrapper getWeight: a type=event entry weighs
    /// the inner event's total weight (recursive, cycle-
    /// guarded; missing inner event weighs 0).
    fn event_weight(&self, event: &str, depth: u32) -> i32 {
        if depth > 8 {
            return 0;
        }
        match self.registry.get(event) {
            Some(weighed) => weighed.get_weight_with(&|inner| self.event_weight(inner, depth + 1)),
            None => 0,
        }
    }

    fn resolve(&mut self, event: &str) -> Option<Sound> {
        let weighed = self.registry.get(event)?.clone();
        // Snapshot inner-event weights before borrowing
        // the random mutably (registry is not mutated here).
        let inner_weights: std::collections::HashMap<String, i32> = weighed
            .list
            .iter()
            .filter(|s| s.kind == SoundType::SoundEvent)
            .map(|s| (s.location.clone(), self.event_weight(&s.location, 0)))
            .collect();
        let random = &mut self.random;
        let mut next_int = |bound: i32| random.next_int_bound(bound);
        let picked = weighed.get_sound_with(&mut next_int, &|inner| {
            inner_weights.get(inner).copied().unwrap_or(0)
        })?;
        match picked.kind {
            SoundType::File => Some(picked),
            SoundType::SoundEvent => {
                // SoundManager type=event wrapper: volume/
                // pitch multiplied, stream OR-ed, weight
                // and attenuation from the wrapper/inner
                // exactly as OG (attenuation inner).
                let inner = self.resolve(&picked.location)?;
                Some(Sound {
                    location: inner.location,
                    volume: inner.volume * picked.volume,
                    pitch: inner.pitch * picked.pitch,
                    weight: picked.weight,
                    kind: SoundType::File,
                    stream: inner.stream || picked.stream,
                    preload: inner.preload,
                    attenuation_distance: inner.attenuation_distance,
                })
            }
        }
    }

    /// SoundEngine.play subset. Returns the command id
    /// when a Play was queued.
    pub fn play(&mut self, instance: AbstractSoundInstance) -> Option<u64> {
        self.play_internal(instance).map(|(id, _, _)| id)
    }

    fn play_internal(&mut self, mut instance: AbstractSoundInstance) -> Option<(u64, f32, f32)> {
        if !self.loaded {
            return None;
        }
        let event = instance.identifier.clone();
        let Some(sound) = self.resolve(&event) else {
            if !self.unknown_events.contains(&event) {
                self.unknown_events.push(event);
            }
            return None;
        };
        instance.sound = Some(sound.clone());
        let instance_volume = instance.get_volume();
        let attenuation_distance = sound.get_attenuation_distance(instance_volume);
        let gain = self.gain_by_source[source_index(instance.source)];
        let mut volume = calculate_volume(instance_volume, instance.source, &self.volumes, gain);
        if volume == 0.0 && instance.source != SoundSource::Music {
            return None;
        }
        let pitch = calculate_pitch(instance.get_pitch());
        let mut pan = 0.0f32;
        if instance.attenuation == Attenuation::Linear && !instance.relative {
            let dx = instance.x - self.listener.0;
            let dy = instance.y - self.listener.1;
            let dz = instance.z - self.listener.2;
            let distance = (dx * dx + dy * dy + dz * dz).sqrt();
            volume *= linear_attenuation_gain(distance, attenuation_distance);
            if volume == 0.0 && instance.source != SoundSource::Music {
                return None;
            }
            if distance > 1.0e-6 {
                // Right vector for OG yaw (0 = south/+Z):
                // (-cos yaw, 0, -sin yaw).
                let yaw = self.listener_yaw_deg.to_radians();
                let (rx, rz) = (-yaw.cos() as f64, -yaw.sin() as f64);
                pan = ((dx * rx + dz * rz) / distance).clamp(-1.0, 1.0) as f32;
            }
        }
        let id = self.next_id;
        self.next_id += 1;
        self.queue.push(SoundCommand::Play(PlayCommand {
            id,
            event,
            path: sound.get_path(),
            volume,
            pitch,
            pan,
            looping: instance.looping,
            stream: sound.stream,
            source: instance.source,
        }));
        // Raw instance volume + sampled sound volume are
        // kept separately for long-instance refresh: OG
        // getVolume() is their product.
        Some((id, instance.volume, sound.volume))
    }

    fn play_long(&mut self, instance: AbstractSoundInstance) -> Option<LongInstance> {
        let source = instance.source;
        let (id, instance_volume, sound_volume) = self.play_internal(instance)?;
        Some(LongInstance {
            id,
            source,
            instance_volume,
            sound_volume,
        })
    }

    pub fn stop(&mut self, id: u64) {
        self.queue.push(SoundCommand::Stop { id });
    }

    /// Java reports a MediaPlayer finished (music track
    /// end / loop stopped): MusicManager isActive input.
    pub fn on_finished(&mut self, id: u64) {
        if self.music_instance.as_ref().map(|m| m.id) == Some(id) {
            self.music_active = false;
        }
        if self.underwater_loop.as_ref().map(|m| m.id) == Some(id) {
            self.underwater_loop = None;
            self.underwater_fade = None;
        }
    }

    /// SoundManager.refreshCategoryVolume: recompute the
    /// volume of long-running instances in the category
    /// (music + underwater loop; one-shots already sent
    /// keep their start volume, stated).
    pub fn refresh_category_volume(&mut self, source: SoundSource) {
        for long in [&self.music_instance, &self.underwater_loop]
            .into_iter()
            .flatten()
        {
            if long.source == source || source == SoundSource::Master {
                let gain = self.gain_by_source[source_index(long.source)];
                let volume = calculate_volume(
                    long.instance_volume * long.sound_volume,
                    long.source,
                    &self.volumes,
                    gain,
                );
                self.queue.push(SoundCommand::SetVolume {
                    id: long.id,
                    volume,
                });
            }
        }
    }

    pub fn pause_all_except_music_ui(&mut self) {
        self.queue.push(SoundCommand::PauseAllExceptMusicUi);
    }

    pub fn resume_all(&mut self) {
        self.queue.push(SoundCommand::ResumeAll);
    }

    // ---- OG call-site helpers (exact volume/pitch) ----

    /// AbstractWidget.playDownSound: forUI(UI_BUTTON_CLICK).
    pub fn ui_click(&mut self) {
        self.play(simple_sound_instance::for_ui(sound_events::UI_BUTTON_CLICK));
    }

    /// LevelEventHandler 2001 break: (volume+1)/2,
    /// pitch*0.8, BLOCKS, at block centre.
    pub fn block_break(&mut self, set: BlockSoundSet, pos: BlockPos) {
        if let Some(event) = set.break_sound {
            self.play(simple_sound_instance::at_block(
                event,
                SoundSource::Block,
                (set.volume + 1.0) / 2.0,
                set.pitch * 0.8,
                pos,
            ));
        }
    }

    /// BlockItem.place: (volume+1)/2, pitch*0.8, BLOCKS.
    pub fn block_place(&mut self, set: BlockSoundSet, pos: BlockPos) {
        if let Some(event) = set.place_sound {
            self.play(simple_sound_instance::at_block(
                event,
                SoundSource::Block,
                (set.volume + 1.0) / 2.0,
                set.pitch * 0.8,
                pos,
            ));
        }
    }

    /// ClientLevel.playBreakingSound (hit): fired on
    /// destroy start and every 4 ticks spent
    /// destroying (ServerPlayerGameMode levelEvent
    /// 2020, I3): (volume+1)/8, pitch*0.5, BLOCKS.
    /// Each hit is a new instance/channel; repeated
    /// hits overlap, never cut the previous.
    pub fn block_hit(&mut self, set: BlockSoundSet, pos: BlockPos) {
        if let Some(event) = set.hit_sound {
            self.play(simple_sound_instance::at_block(
                event,
                SoundSource::Block,
                (set.volume + 1.0) / 8.0,
                set.pitch * 0.5,
                pos,
            ));
        }
    }

    /// Entity.playStepSound: volume*0.15, pitch, at the
    /// entity position, PLAYERS source (Player
    /// getSoundSource).
    pub fn block_step(&mut self, set: BlockSoundSet, pos: (f64, f64, f64)) {
        if let Some(event) = set.step_sound {
            self.play(simple_sound_instance::positional(
                event,
                SoundSource::Player,
                set.volume * 0.15,
                set.pitch,
                pos.0,
                pos.1,
                pos.2,
            ));
        }
    }

    /// Entity.playMuffledStepSound (Player.playStepSound
    /// in swimmable liquid, combination secondary):
    /// volume*0.05, pitch*0.8, PLAYERS source.
    pub fn block_step_muffled(&mut self, set: BlockSoundSet, pos: (f64, f64, f64)) {
        if let Some(event) = set.step_sound {
            self.play(simple_sound_instance::positional(
                event,
                SoundSource::Player,
                set.volume * 0.05,
                set.pitch * 0.8,
                pos.0,
                pos.1,
                pos.2,
            ));
        }
    }

    /// LivingEntity.playBlockFallSound: volume*0.5,
    /// pitch*0.75.
    pub fn block_fall(&mut self, set: BlockSoundSet, pos: (f64, f64, f64)) {
        if let Some(event) = set.fall_sound {
            self.play(simple_sound_instance::positional(
                event,
                SoundSource::Player,
                set.volume * 0.5,
                set.pitch * 0.75,
                pos.0,
                pos.1,
                pos.2,
            ));
        }
    }

    /// Entity.playSound(event, volume, pitch) for the
    /// player (PLAYERS source at player position).
    pub fn player_sound(&mut self, event: &str, volume: f32, pitch: f32, pos: (f64, f64, f64)) {
        self.play(simple_sound_instance::positional(
            event,
            SoundSource::Player,
            volume,
            pitch,
            pos.0,
            pos.1,
            pos.2,
        ));
    }

    /// LivingEntity.handleDamageEvent / death (entity
    /// event 3): volume = getSoundVolume (1.0 player),
    /// pitch = (nextFloat - nextFloat) * 0.2 + 1.
    pub fn hurt_or_death(&mut self, event: &str, pos: (f64, f64, f64)) {
        let pitch = (self.random.next_float() - self.random.next_float()) * 0.2 + 1.0;
        self.player_sound(event, 1.0, pitch, pos);
    }

    /// Level.playLocalSound at a position (BLOCKS/AMBIENT
    /// call sites: fizz, bucket empty, liquid ambient).
    pub fn local_sound(
        &mut self,
        event: &str,
        source: SoundSource,
        volume: f32,
        pitch: f32,
        pos: (f64, f64, f64),
    ) {
        self.play(simple_sound_instance::positional(
            event, source, volume, pitch, pos.0, pos.1, pos.2,
        ));
    }

    pub fn next_float(&mut self) -> f32 {
        self.random.next_float()
    }

    pub fn next_int(&mut self, bound: i32) -> i32 {
        self.random.next_int_bound(bound)
    }

    /// (nextFloat - nextFloat) * scale + base, the OG
    /// pitch-jitter shape used by fizz/extinguish/swim.
    pub fn jitter(&mut self, base: f32, scale: f32) -> f32 {
        base + (self.random.next_float() - self.random.next_float()) * scale
    }

    // ---- per-tick systems ----

    /// MusicManager.tick with situational music from the
    /// caller (Minecraft.getSituationalMusic subset).
    pub fn tick_music(
        &mut self,
        situational: Option<Music>,
        loading_screen: bool,
        frequency: MusicFrequency,
    ) {
        if frequency != self.music_manager.game_music_frequency {
            let random = &mut self.random;
            let mut next = |min: i32, max: i32| mth::next_int(random.as_mut(), min, max);
            self.music_manager
                .set_minutes_between_songs(frequency, situational, &mut next);
        }
        // MusicManager fade gain -> gainBySource[MUSIC].
        let action = {
            let random = &mut self.random;
            let mut next = |min: i32, max: i32| mth::next_int(random.as_mut(), min, max);
            self.music_manager.tick(
                situational,
                1.0,
                self.music_active,
                loading_screen,
                &mut next,
            )
        };
        // OG fadePlaying -> updateCategoryVolume(MUSIC,
        // gain): gainBySource changes refresh the playing
        // track's volume immediately.
        let gain_index = source_index(SoundSource::Music);
        if self.gain_by_source[gain_index] != self.music_manager.current_gain {
            self.gain_by_source[gain_index] = self.music_manager.current_gain;
            self.refresh_category_volume(SoundSource::Music);
        }
        match action {
            MusicAction::StopAndStart(music) => {
                if let Some(long) = self.music_instance.take() {
                    self.stop(long.id);
                }
                self.music_active = false;
                let instance = simple_sound_instance::for_music(music.sound);
                if let Some(long) = self.play_long(instance) {
                    self.music_instance = Some(long);
                    self.music_active = true;
                }
            }
            MusicAction::Start(music) => {
                let instance = simple_sound_instance::for_music(music.sound);
                if let Some(long) = self.play_long(instance) {
                    // Record the selected track's sampled
                    // volume for category refresh (music
                    // entries carry volume 0.4 or 1.0).
                    self.music_instance = Some(long);
                    self.music_active = true;
                } else {
                    self.music_active = false;
                }
            }
            MusicAction::Stop => {
                if let Some(long) = self.music_instance.take() {
                    self.stop(long.id);
                }
                self.music_active = false;
            }
            MusicAction::None => {}
        }
    }

    pub fn music_playing(&self) -> Option<&'static str> {
        self.music_manager.current_music.map(|m| m.sound)
    }

    /// LocalPlayer.updateIsUnderwater transitions +
    /// UnderLiquidAmbientSoundInstance fade tick +
    /// UnderwaterAmbientSoundHandler additions.
    pub fn tick_underwater(&mut self, is_under_water: bool, player_pos: (f64, f64, f64)) {
        if !self.was_underwater && is_under_water {
            self.local_sound(
                sound_events::AMBIENT_UNDERWATER_ENTER,
                SoundSource::Ambient,
                1.0,
                1.0,
                player_pos,
            );
            let mut instance = simple_sound_instance::for_local_ambience(
                sound_events::AMBIENT_UNDERWATER_LOOP,
                1.0,
                1.0,
            );
            instance.looping = true;
            // Re-entering while the previous loop is still
            // fading out: OG starts a second instance and
            // the old one stops itself at fade < 0. The
            // platform player has one tracked loop, so stop
            // the orphan explicitly instead of leaving it
            // looping at its last fade volume forever.
            if let Some(old) = self.underwater_loop.take() {
                self.stop(old.id);
            }
            self.underwater_loop = self.play_long(instance);
            self.underwater_fade = Some(UnderLiquidAmbientSoundInstance::new());
        }
        if self.was_underwater && !is_under_water {
            self.local_sound(
                sound_events::AMBIENT_UNDERWATER_EXIT,
                SoundSource::Ambient,
                1.0,
                1.0,
                player_pos,
            );
        }
        self.was_underwater = is_under_water;
        if let Some(fade) = &mut self.underwater_fade {
            fade.tick(is_under_water);
            let volume = fade.volume;
            let stopped = fade.stopped;
            if let Some(long) = &self.underwater_loop {
                // Tickable instance volume = fade; category
                // volume applied on top (calculateVolume).
                let gain = self.gain_by_source[source_index(long.source)];
                let final_volume =
                    calculate_volume(volume * long.sound_volume, long.source, &self.volumes, gain);
                self.queue.push(SoundCommand::SetVolume {
                    id: long.id,
                    volume: final_volume,
                });
                if stopped {
                    let id = long.id;
                    self.stop(id);
                    self.underwater_loop = None;
                    self.underwater_fade = None;
                }
            }
        }
        let random = &mut self.random;
        let mut rand = || random.next_float();
        if let Some(event) = self.underwater_handler.tick(is_under_water, &mut rand) {
            // UnderLiquidSubSound: AMBIENT, relative, 1/1.
            self.play(simple_sound_instance::for_local_ambience(event, 1.0, 1.0));
        }
    }

    /// BiomeAmbientSoundsHandler mood tick (cave
    /// ambient). Caller samples the random block +
    /// brightnesses (level access lives in the world).
    pub fn tick_cave_mood(
        &mut self,
        player_pos: (f64, f64, f64),
        eye_y: f64,
        sample: (i32, i32, i32),
        sky_brightness: i32,
        block_brightness: i32,
    ) {
        if let Some(play) = self.cave_handler.tick_mood(
            LEGACY_CAVE_SETTINGS,
            player_pos,
            eye_y,
            sample,
            sky_brightness,
            block_brightness,
        ) {
            self.play(simple_sound_instance::for_ambient_mood(
                sound_events::AMBIENT_CAVE,
                play.x,
                play.y,
                play.z,
            ));
        }
    }

    pub fn moodiness(&self) -> f32 {
        self.cave_handler.get_moodiness()
    }

    /// Entity.applyMovementEmissionAndPlaySound step
    /// tracker: moveDist += horizontal * 0.6 (climbing
    /// uses full length; no climbable starter blocks);
    /// when moveDist > nextStep and the supporting block
    /// is not air: step sound (or swim sound in water
    /// when no step produced), nextStep = (int)moveDist+1.
    /// Returns what fired so the caller can supply the
    /// supporting block's sound set / swim volume.
    pub fn tick_step_tracker(
        &mut self,
        horizontal_moved: f64,
        supporting_is_air: bool,
        on_ground_or_crouch_still: bool,
        swimming: bool,
        in_water: bool,
    ) -> StepOutcome {
        self.move_dist += (horizontal_moved * 0.6) as f32;
        if self.move_dist > self.next_step && !supporting_is_air {
            let produced = on_ground_or_crouch_still && !swimming;
            if produced {
                self.next_step = self.move_dist as i32 as f32 + 1.0;
                // Player.playStepSound: in swimmable liquid
                // the step is waterSwimSound + muffled step,
                // not the plain step sound.
                return if in_water {
                    StepOutcome::SwimStep
                } else {
                    StepOutcome::Step
                };
            }
            if in_water {
                self.next_step = self.move_dist as i32 as f32 + 1.0;
                return StepOutcome::Swim;
            }
        }
        StepOutcome::None
    }

    pub fn reset_step_tracker(&mut self) {
        self.move_dist = 0.0;
        self.next_step = 1.0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepOutcome {
    None,
    Step,
    Swim,
    /// Wading step: swim sound + muffled step sound.
    SwimStep,
}

fn as_number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => Some(*n),
        _ => None,
    }
}

/// SoundEventRegistrationSerializer.deserializeSound:
/// string entry = file defaults; object entry reads
/// name/volume/pitch/weight/preload/stream/
/// attenuation_distance/type with OG defaults.
fn parse_sound_entry(entry: &Value) -> Sound {
    if let Some(name) = entry.as_str() {
        return Sound::file(name.to_string());
    }
    let name = entry
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let mut sound = Sound::file(name);
    if let Some(v) = entry.get("volume").and_then(as_number) {
        sound.volume = v as f32;
    }
    if let Some(v) = entry.get("pitch").and_then(as_number) {
        sound.pitch = v as f32;
    }
    if let Some(v) = entry.get("weight").and_then(as_number) {
        sound.weight = v as i32;
    }
    if let Some(v) = entry.get("preload").and_then(Value::as_bool) {
        sound.preload = v;
    }
    if let Some(v) = entry.get("stream").and_then(Value::as_bool) {
        sound.stream = v;
    }
    if let Some(v) = entry.get("attenuation_distance").and_then(as_number) {
        sound.attenuation_distance = v as i32;
    }
    if entry.get("type").and_then(Value::as_str) == Some("event") {
        sound.kind = SoundType::SoundEvent;
    }
    sound
}

/// Sound events produced by game logic (interaction,
/// player, fluids) and drained by the platform loop
/// with the player position. Each variant carries the
/// exact OG call-site parameters; volume/pitch formulas
/// are applied in `play_game_event`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameSoundEvent {
    BlockBreak {
        set: BlockSoundSet,
        pos: BlockPos,
    },
    BlockPlace {
        set: BlockSoundSet,
        pos: BlockPos,
    },
    BlockHit {
        set: BlockSoundSet,
        pos: BlockPos,
    },
    /// BucketPickup pickup sound: player.playSound
    /// (PLAYERS, 1.0, 1.0 at the player).
    BucketFill {
        lava: bool,
    },
    /// BucketItem.playEmptySound: BLOCKS 1.0/1.0 at pos.
    BucketEmpty {
        lava: bool,
        pos: BlockPos,
    },
    /// LivingEntity.handleDamageEvent hurt sound.
    Hurt {
        event: &'static str,
    },
    /// Entity event 3 death sound.
    Death,
    /// LivingEntity.causeFallDamage: fall damage sound
    /// (big when dmg > 4) + block fall sound. The block
    /// set is resolved by the drainer (block below).
    FallDamage {
        dmg: i32,
    },
    /// Entity.lavaHurt GENERIC_BURN 0.4,
    /// pitch 2.0 + nextFloat * 0.4.
    GenericBurn,
    /// Entity.playEntityOnFireExtinguishedSound:
    /// GENERIC_EXTINGUISH_FIRE 0.7,
    /// pitch 1.6 + (nextFloat - nextFloat) * 0.4.
    ExtinguishFire,
    /// Player.giveExperienceLevels levelup:
    /// volume already scaled vol * 0.75, pitch 1.
    LevelUp {
        volume: f32,
    },
    /// ClientPacketListener take-item: XP orb pickup
    /// 0.1, pitch (nextFloat-nextFloat)*0.35+0.9.
    XpPickup {
        pos: (f64, f64, f64),
    },
    /// Item pickup 0.2, pitch
    /// (nextFloat-nextFloat)*1.4+2.0.
    ItemPickup {
        pos: (f64, f64, f64),
    },
    /// LevelEvent 1501 fizz: LAVA_EXTINGUISH BLOCKS
    /// 0.5, pitch 2.6 + (nextFloat-nextFloat)*0.8.
    Fizz {
        pos: BlockPos,
    },
}

impl SoundEngine {
    /// Play one queued game event. `player_pos` is the
    /// entity position for player-sourced sounds;
    /// `fall_block_set` is the set of the block at
    /// floor(pos - 0.2) for FallDamage (None = air).
    pub fn play_game_event(
        &mut self,
        event: GameSoundEvent,
        player_pos: (f64, f64, f64),
        fall_block_set: Option<BlockSoundSet>,
    ) {
        match event {
            GameSoundEvent::BlockBreak { set, pos } => self.block_break(set, pos),
            GameSoundEvent::BlockPlace { set, pos } => self.block_place(set, pos),
            GameSoundEvent::BlockHit { set, pos } => self.block_hit(set, pos),
            GameSoundEvent::BucketFill { lava } => {
                let event = if lava {
                    sound_events::BUCKET_FILL_LAVA
                } else {
                    sound_events::BUCKET_FILL
                };
                self.player_sound(event, 1.0, 1.0, player_pos);
            }
            GameSoundEvent::BucketEmpty { lava, pos } => {
                let event = if lava {
                    sound_events::BUCKET_EMPTY_LAVA
                } else {
                    sound_events::BUCKET_EMPTY
                };
                self.play(simple_sound_instance::at_block(
                    event,
                    SoundSource::Block,
                    1.0,
                    1.0,
                    pos,
                ));
            }
            GameSoundEvent::Hurt { event } => self.hurt_or_death(event, player_pos),
            GameSoundEvent::Death => self.hurt_or_death(sound_events::PLAYER_DEATH, player_pos),
            GameSoundEvent::FallDamage { dmg } => {
                let event = if dmg > 4 {
                    sound_events::PLAYER_BIG_FALL
                } else {
                    sound_events::PLAYER_SMALL_FALL
                };
                // playSound(sound) = volume 1, pitch 1.
                self.player_sound(event, 1.0, 1.0, player_pos);
                if let Some(set) = fall_block_set {
                    self.block_fall(set, player_pos);
                }
            }
            GameSoundEvent::GenericBurn => {
                let pitch = 2.0 + self.random.next_float() * 0.4;
                self.player_sound(sound_events::GENERIC_BURN, 0.4, pitch, player_pos);
            }
            GameSoundEvent::ExtinguishFire => {
                let pitch = self.jitter(1.6, 0.4);
                self.player_sound(
                    sound_events::GENERIC_EXTINGUISH_FIRE,
                    0.7,
                    pitch,
                    player_pos,
                );
            }
            GameSoundEvent::LevelUp { volume } => {
                self.player_sound(sound_events::PLAYER_LEVELUP, volume, 1.0, player_pos);
            }
            GameSoundEvent::XpPickup { pos } => {
                let pitch = self.jitter(0.9, 0.35);
                self.local_sound(
                    sound_events::EXPERIENCE_ORB_PICKUP,
                    SoundSource::Player,
                    0.1,
                    pitch,
                    pos,
                );
            }
            GameSoundEvent::ItemPickup { pos } => {
                let pitch = self.jitter(2.0, 1.4);
                self.local_sound(
                    sound_events::ITEM_PICKUP,
                    SoundSource::Player,
                    0.2,
                    pitch,
                    pos,
                );
            }
            GameSoundEvent::Fizz { pos } => {
                let pitch = self.jitter(2.6, 0.8);
                self.play(simple_sound_instance::at_block(
                    sound_events::LAVA_EXTINGUISH,
                    SoundSource::Block,
                    0.5,
                    pitch,
                    pos,
                ));
            }
        }
    }
}
