//! H sounds audit tests (stream E): G12 wiring vs OG
//! 26.4.1 sounds.json / BlockSoundSet data / SoundEvents.
//! Fixtures are hand-derived from the supplied JAR and
//! the official asset-index sounds.json; the local-only
//! tests extract the real block_sound_set JSON from
//! research/original/client.jar and load the cached
//! research/g12/sounds.json when present (research/ is
//! excluded from source zips, so they skip gracefully).
//! No proprietary sound data is embedded here: event ids
//! and counts only.

use mcrust::net::minecraft::client::resources::sounds::simple_sound_instance;
use mcrust::net::minecraft::client::sounds::music_manager::{
    MusicAction, MusicFrequency, MusicManager,
};
use mcrust::net::minecraft::client::sounds::weighed_sound_events::WeighedSoundEvents;
use mcrust::net::minecraft::sounds::sound_source::SoundSource;
use mcrust::net::minecraft::sounds::{musics, sound_events};
use mcrust::net::minecraft::world::level::block::sounds::block_sound_sets;
use mcrust::platform::sound::{PlayCommand, SoundCommand, SoundEngine, StepOutcome};
use mcrust::platform::sound::{MUSIC_EVENTS, SFX_EVENTS};
use mcrust::platform::zip::ZipArchive;

const SET_NAMES: [&str; 10] = [
    "stone",
    "grass",
    "gravel",
    "wood",
    "sand",
    "glass",
    "snow",
    "ice",
    "packed_ice",
    "blue_ice",
];

fn fixture_engine() -> SoundEngine {
    let mut entries = Vec::new();
    for event in SFX_EVENTS.iter().chain(MUSIC_EVENTS.iter()) {
        entries.push(format!(
            "\"{event}\":{{\"sounds\":[\"fixture/{}\"]}}",
            event.replace('.', "/")
        ));
    }
    let json = format!("{{{}}}", entries.join(","));
    let mut engine = SoundEngine::with_seed(42);
    engine.load_sounds_json(&json).unwrap();
    engine.set_listener((0.5, 64.5, 0.5), 0.0);
    engine
}

fn plays(engine: &mut SoundEngine) -> Vec<PlayCommand> {
    engine
        .take_commands()
        .into_iter()
        .filter_map(|command| match command {
            SoundCommand::Play(play) => Some(play),
            _ => None,
        })
        .collect()
}

#[test]
fn download_list_covers_every_wired_set_and_event() {
    // 10 block sets x 5 actions + 30 non-block events.
    assert_eq!(SFX_EVENTS.len(), 80);
    assert_eq!(MUSIC_EVENTS.len(), 3);
    for name in SET_NAMES {
        let set = block_sound_sets::by_name(Some(name));
        for event in [
            set.break_sound,
            set.step_sound,
            set.place_sound,
            set.hit_sound,
            set.fall_sound,
        ] {
            let event = event.unwrap_or_else(|| panic!("{name} set incomplete"));
            assert!(
                SFX_EVENTS.contains(&event),
                "{event} wired but not in download list"
            );
        }
    }
    // Every named non-block event is downloaded (music
    // events on demand via MUSIC_EVENTS).
    for event in [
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
    ] {
        assert!(SFX_EVENTS.contains(&event), "{event} not downloaded");
    }
    for event in [
        sound_events::MUSIC_MENU,
        sound_events::MUSIC_GAME,
        sound_events::MUSIC_CREATIVE,
    ] {
        assert!(MUSIC_EVENTS.contains(&event), "{event} not in music list");
    }
    // No duplicates in either list.
    let mut all: Vec<_> = SFX_EVENTS.iter().chain(MUSIC_EVENTS.iter()).collect();
    all.sort();
    let before = all.len();
    all.dedup();
    assert_eq!(all.len(), before, "duplicate download events");
}

#[test]
fn java_sfx_mirror_matches_rust() {
    // The Java downloader mirrors SFX_EVENTS by hand;
    // evidence_g12.py checks this too, keep it in cargo.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/android/java/dev/mcrust/McRustActivity.java"
    );
    let java = std::fs::read_to_string(path).expect("McRustActivity.java in repo");
    let block = java
        .split("private static final String[] SFX_EVENTS")
        .nth(1)
        .expect("Java SFX_EVENTS")
        .split("};")
        .next()
        .unwrap();
    let java_events: Vec<&str> = block
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|s| s.contains('.'))
        .collect();
    assert_eq!(java_events, SFX_EVENTS, "Java/Rust SFX mirror drift");
}

#[test]
fn sound_source_order_and_names_match_og() {
    let names: Vec<&str> = SoundSource::VALUES.iter().map(|s| s.get_name()).collect();
    assert_eq!(
        names,
        [
            "master", "music", "record", "weather", "block", "hostile", "neutral", "player",
            "ambient", "voice", "ui"
        ]
    );
}

#[test]
fn type_event_wrapper_weighs_inner_total() {
    // OG SoundManager wrapper getWeight = inner event
    // total. Fixture shaped like music.creative: inner
    // event total weight 37, six weight-1 tracks, so the
    // outer roll bound is 43, not 7.
    let mut engine = SoundEngine::with_seed(1);
    let mut inner = String::from("{\"sounds\":[");
    for i in 0..32 {
        let weight = if i < 5 { 2 } else { 1 };
        inner.push_str(&format!(
            "{{\"name\":\"inner/track{i}\",\"weight\":{weight}}},"
        ));
    }
    inner.pop();
    inner.push_str("]}");
    let json = format!(
        "{{\"inner\":{inner},\"outer\":{{\"sounds\":[\
         {{\"name\":\"inner\",\"type\":\"event\"}},\
         \"outer/a\",\"outer/b\",\"outer/c\",\"outer/d\",\"outer/e\",\"outer/f\"]}}}}"
    );
    engine.load_sounds_json(&json).unwrap();
    assert_eq!(engine.needed_files(&["outer"]).len(), 38);

    // Direct weighed check with a stub registry weight.
    let weighed: WeighedSoundEvents = {
        let mut e = SoundEngine::with_seed(1);
        e.load_sounds_json(&json).unwrap();
        // Rebuild the outer list through a play below;
        // here just verify get_weight_with arithmetic on
        // a hand-built list.
        drop(e);
        WeighedSoundEvents {
            list: vec![
                mcrust::net::minecraft::client::resources::sounds::sound::Sound {
                    location: "inner".into(),
                    volume: 1.0,
                    pitch: 1.0,
                    weight: 1,
                    kind:
                        mcrust::net::minecraft::client::resources::sounds::sound::SoundType::SoundEvent,
                    stream: false,
                    preload: false,
                    attenuation_distance: 16,
                },
                mcrust::net::minecraft::client::resources::sounds::sound::Sound::file(
                    "outer/a".into(),
                ),
            ],
            subtitle: None,
        }
    };
    assert_eq!(weighed.get_weight_with(&|_| 37), 38);
    assert_eq!(weighed.get_weight(), 1, "missing inner weighs 0");

    // Engine roll: bound must be 43. Probe many seeds and
    // confirm inner tracks dominate (~37/43 of picks),
    // which the old weight-1 wrapper (~1/7) cannot do.
    let mut inner_picks = 0;
    for seed in 0..200 {
        let mut e = SoundEngine::with_seed(seed);
        e.load_sounds_json(&json).unwrap();
        e.set_listener((0.0, 0.0, 0.0), 0.0);
        e.play(simple_sound_instance::for_music("outer"));
        let found = plays(&mut e);
        assert_eq!(found.len(), 1);
        if found[0].path.contains("inner/track") {
            inner_picks += 1;
        }
    }
    assert!(
        inner_picks > 140,
        "inner picks {inner_picks}/200, expected ~172 (37/43)"
    );
}

#[test]
fn wading_step_is_swim_plus_muffled() {
    let mut engine = fixture_engine();
    // On ground, in water, not swimming pose: SwimStep.
    assert_eq!(
        engine.tick_step_tracker(2.0, false, true, false, true),
        StepOutcome::SwimStep
    );
    engine.reset_step_tracker();
    // Dry on ground: plain step. Swimming pose: swim only.
    assert_eq!(
        engine.tick_step_tracker(2.0, false, true, false, false),
        StepOutcome::Step
    );
    engine.reset_step_tracker();
    assert_eq!(
        engine.tick_step_tracker(2.0, false, true, true, true),
        StepOutcome::Swim
    );

    // Muffled formula: volume*0.05, pitch*0.8, PLAYERS.
    engine.block_step_muffled(block_sound_sets::GRASS, (0.5, 64.5, 0.5));
    let found = plays(&mut engine);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].event, "block.grass.step");
    assert_eq!(found[0].source, SoundSource::Player);
    assert!((found[0].volume - 0.05).abs() < 1.0e-6);
    assert!((found[0].pitch - 0.8).abs() < 1.0e-6);
}

#[test]
fn underwater_reenter_stops_orphaned_loop() {
    let mut engine = fixture_engine();
    engine.tick_underwater(true, (0.5, 64.5, 0.5));
    let first_loop = plays(&mut engine)
        .into_iter()
        .find(|p| p.event == sound_events::AMBIENT_UNDERWATER_LOOP)
        .expect("first loop")
        .id;
    engine.tick_underwater(false, (0.5, 64.5, 0.5));
    let _ = engine.take_commands();
    // Re-enter during fade-out: old loop must be stopped,
    // not orphaned looping at partial volume.
    engine.tick_underwater(true, (0.5, 64.5, 0.5));
    let commands = engine.take_commands();
    assert!(
        commands
            .iter()
            .any(|c| matches!(c, SoundCommand::Stop { id } if *id == first_loop)),
        "orphaned loop not stopped: {commands:?}"
    );
}

#[test]
fn music_fade_out_stop_uses_frequency_delay() {
    // OG fadePlaying -> stopPlaying: nextSongDelay =
    // frequency delay(situational) + 100.
    let mut manager = MusicManager::new(MusicFrequency::Constant);
    manager.current_music = Some(musics::GAME);
    manager.current_gain = 0.000_05;
    let mut rng = |min: i32, _max: i32| min;
    // Gain below target volume 0: fade reaches silence.
    assert_eq!(
        manager.tick(Some(musics::GAME), 0.0, true, false, &mut rng),
        MusicAction::Stop
    );
    assert_eq!(manager.current_music, None);
    assert_eq!(manager.next_song_delay, 200, "constant 100 + 100");
}

#[test]
fn missing_or_empty_event_is_silent_not_crash() {
    let mut engine = SoundEngine::with_seed(9);
    // Not loaded at all: play is a no-op.
    engine.ui_click();
    assert!(engine.take_commands().is_empty());
    engine
        .load_sounds_json(r#"{"test.empty":{"sounds":[]}}"#)
        .unwrap();
    engine.play(simple_sound_instance::for_ui("test.empty"));
    engine.play(simple_sound_instance::for_ui("test.absent"));
    engine.play(simple_sound_instance::for_ui("test.absent"));
    assert!(engine.take_commands().is_empty());
    assert_eq!(engine.unknown_events, vec!["test.empty", "test.absent"]);
    // Malformed sounds.json is an error, not a panic.
    assert!(engine.load_sounds_json("{not json").is_err());
}

// ---- local-only OG data mapping (skips without research/) ----

#[test]
fn jar_block_sound_sets_match_rust_sets() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/research/original/client.jar");
    let Ok(jar) = std::fs::read(path) else {
        eprintln!("skipping: research client.jar absent");
        return;
    };
    let archive = ZipArchive::parse(&jar).unwrap();
    for name in SET_NAMES {
        let entry = format!("data/minecraft/block_sound_set/{name}.json");
        let bytes = archive
            .read(&entry)
            .unwrap()
            .unwrap_or_else(|| panic!("{entry} in jar"));
        let text = String::from_utf8(bytes).unwrap();
        // Codec defaults: no volume/pitch keys in any
        // wired set, so Rust 1.0/1.0 is exact.
        assert!(!text.contains("\"volume\""), "{name} volume: {text}");
        assert!(!text.contains("\"pitch\""), "{name} pitch: {text}");
        let set = block_sound_sets::by_name(Some(name));
        assert_eq!(set.volume, 1.0, "{name} volume default");
        assert_eq!(set.pitch, 1.0, "{name} pitch default");
        for (field, event) in [
            ("break_sound", set.break_sound),
            ("step_sound", set.step_sound),
            ("place_sound", set.place_sound),
            ("hit_sound", set.hit_sound),
            ("fall_sound", set.fall_sound),
        ] {
            let expected = format!("\"{field}\": \"minecraft:{}\"", event.unwrap());
            assert!(
                text.contains(&expected),
                "{name} {field}: jar {text} lacks {expected}"
            );
        }
    }
}

#[test]
fn cached_sounds_json_covers_download_list() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/research/g12/sounds.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!("skipping: research/g12/sounds.json absent");
        return;
    };
    let mut engine = SoundEngine::with_seed(42);
    let count = engine.load_sounds_json(&text).unwrap();
    assert_eq!(count, 2049, "sounds.json event count");
    // Every wired event resolves to at least one file.
    for event in SFX_EVENTS.iter().chain(MUSIC_EVENTS.iter()) {
        assert!(
            !engine.needed_files(&[event]).is_empty(),
            "{event} has no files in sounds.json"
        );
    }
    // Exact enumeration (asset index 36): SFX 228 files,
    // music 42 tracks on demand.
    assert_eq!(engine.needed_files(SFX_EVENTS).len(), 228);
    assert_eq!(engine.needed_files(MUSIC_EVENTS).len(), 42);
    // music.creative = music.game files (via type=event)
    // plus its six creative tracks.
    let game = engine.needed_files(&[sound_events::MUSIC_GAME]);
    let creative = engine.needed_files(&[sound_events::MUSIC_CREATIVE]);
    assert_eq!(creative.len(), game.len() + 6);
    for file in &game {
        assert!(creative.contains(file), "creative lacks {file}");
    }
}
