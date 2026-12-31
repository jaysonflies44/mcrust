//! G12 OG sounds tests. Fixtures are hand-derived from
//! the supplied Minecraft Java 26.4.1 JAR / official
//! asset-index sounds.json traced for G12 and checked by
//! tools/evidence_g12.py; no proprietary sound data is
//! embedded in these tests.

use mcrust::net::minecraft::client::player::local_player::LocalPlayer;
use mcrust::net::minecraft::client::resources::sounds::simple_sound_instance;
use mcrust::net::minecraft::client::resources::sounds::sound::Sound;
use mcrust::net::minecraft::client::resources::sounds::under_liquid_ambient_sound_instance::UnderLiquidAmbientSoundInstance;
use mcrust::net::minecraft::client::resources::sounds::underwater_ambient_sound_handler::UnderwaterAmbientSoundHandler;
use mcrust::net::minecraft::client::sounds::music_manager::{
    MusicAction, MusicFrequency, MusicManager,
};
use mcrust::net::minecraft::client::sounds::weighed_sound_events::WeighedSoundEvents;
use mcrust::net::minecraft::core::block_pos::BlockPos;
use mcrust::net::minecraft::core::registries::built_in_registries::BuiltInRegistries;
use mcrust::net::minecraft::sounds::musics;
use mcrust::net::minecraft::sounds::sound_events;
use mcrust::net::minecraft::sounds::sound_source::SoundSource;
use mcrust::net::minecraft::world::attribute::background_music;
use mcrust::net::minecraft::world::entity::player::player;
use mcrust::net::minecraft::world::level::block::sounds::block_sound_set::BlockSoundSet;
use mcrust::net::minecraft::world::level::block::sounds::block_sound_sets;
use mcrust::net::minecraft::world::phys::vec3::Vec3;
use mcrust::platform::sound::{
    calculate_pitch, calculate_volume, final_category_volume, linear_attenuation_gain,
    source_index, GameSoundEvent, PlayCommand, SoundCommand, SoundEngine, StepOutcome,
    MUSIC_EVENTS, SFX_EVENTS,
};

fn close(actual: f32, expected: f32, label: &str) {
    assert!(
        (actual - expected).abs() < 1.0e-6,
        "{label}: {actual} vs {expected}"
    );
}

/// One deterministic file per wired event. The file stem
/// is derived from the event only for test readability;
/// production paths always come from runtime sounds.json.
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
    assert_eq!(
        engine.load_sounds_json(&json).unwrap(),
        SFX_EVENTS.len() + MUSIC_EVENTS.len()
    );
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

fn one_play(engine: &mut SoundEngine) -> PlayCommand {
    let found = plays(engine);
    assert_eq!(found.len(), 1, "expected one play, got {found:?}");
    found.into_iter().next().unwrap()
}

#[test]
fn starter_blocks_map_to_og_sound_sets() {
    let reg = BuiltInRegistries::bootstrap();
    let expected = [
        ("stone", Some("stone")),
        ("cobblestone", Some("stone")),
        ("bedrock", Some("stone")),
        ("obsidian", Some("stone")),
        ("grass_block", Some("grass")),
        ("oak_leaves", Some("grass")),
        ("dirt", Some("gravel")),
        ("oak_planks", Some("wood")),
        ("oak_log", Some("wood")),
        ("sand", Some("sand")),
        ("glass", Some("glass")),
        ("water", None),
        ("lava", None),
    ];
    for (block, set) in expected {
        let actual = reg
            .block_by_name(block)
            .unwrap_or_else(|| panic!("starter block {block}"))
            .properties()
            .block_sound_set
            .as_ref()
            .map(|id| id.get_path());
        assert_eq!(actual, set, "{block}");
        let resolved = block_sound_sets::by_name(actual);
        if set.is_none() {
            assert_eq!(resolved, BlockSoundSet::EMPTY, "{block} noSound");
        } else {
            assert_eq!(resolved.volume, 1.0, "{block} volume default");
            assert_eq!(resolved.pitch, 1.0, "{block} pitch default");
        }
    }
    assert_eq!(
        block_sound_sets::by_name(Some("unknown")),
        BlockSoundSet::EMPTY
    );
    assert_eq!(block_sound_sets::by_name(None), BlockSoundSet::EMPTY);
}

#[test]
fn every_starter_set_has_exact_five_og_events() {
    for (name, set) in [
        ("stone", block_sound_sets::STONE),
        ("grass", block_sound_sets::GRASS),
        ("gravel", block_sound_sets::GRAVEL),
        ("wood", block_sound_sets::WOOD),
        ("sand", block_sound_sets::SAND),
        ("glass", block_sound_sets::GLASS),
    ] {
        assert_eq!(
            set.break_sound,
            Some(format!("block.{name}.break").leak() as &str)
        );
        assert_eq!(
            set.step_sound,
            Some(format!("block.{name}.step").leak() as &str)
        );
        assert_eq!(
            set.place_sound,
            Some(format!("block.{name}.place").leak() as &str)
        );
        assert_eq!(
            set.hit_sound,
            Some(format!("block.{name}.hit").leak() as &str)
        );
        assert_eq!(
            set.fall_sound,
            Some(format!("block.{name}.fall").leak() as &str)
        );
        for event in [
            set.break_sound,
            set.step_sound,
            set.place_sound,
            set.hit_sound,
            set.fall_sound,
        ] {
            assert!(SFX_EVENTS.contains(&event.unwrap()), "{event:?} downloaded");
        }
    }
}

#[test]
fn block_action_volume_pitch_and_source_formulas() {
    // Non-default set proves formulas rather than constants:
    // break/place (2+1)/2=1.5 clamped to 1 by SoundEngine,
    // hit (2+1)/8=.375, step 2*.15=.3, fall 2*.5=1.
    let set = BlockSoundSet {
        volume: 2.0,
        pitch: 1.5,
        ..block_sound_sets::STONE
    };
    let pos = BlockPos::new(0, 64, 0);
    let player_pos = (0.5, 64.5, 0.5);

    let mut engine = fixture_engine();
    engine.block_break(set, pos);
    let play = one_play(&mut engine);
    assert_eq!(play.event, "block.stone.break");
    assert_eq!(play.source, SoundSource::Block);
    close(play.volume, 1.0, "break clamped volume");
    close(play.pitch, 1.2, "break pitch");

    engine.block_place(set, pos);
    let play = one_play(&mut engine);
    assert_eq!(play.event, "block.stone.place");
    assert_eq!(play.source, SoundSource::Block);
    close(play.volume, 1.0, "place clamped volume");
    close(play.pitch, 1.2, "place pitch");

    engine.block_hit(set, pos);
    let play = one_play(&mut engine);
    assert_eq!(play.event, "block.stone.hit");
    assert_eq!(play.source, SoundSource::Block);
    close(play.volume, 0.375, "hit volume");
    close(play.pitch, 0.75, "hit pitch");

    engine.block_step(set, player_pos);
    let play = one_play(&mut engine);
    assert_eq!(play.event, "block.stone.step");
    assert_eq!(play.source, SoundSource::Player);
    close(play.volume, 0.3, "step volume");
    close(play.pitch, 1.5, "step pitch");

    engine.block_fall(set, player_pos);
    let play = one_play(&mut engine);
    assert_eq!(play.event, "block.stone.fall");
    assert_eq!(play.source, SoundSource::Player);
    close(play.volume, 1.0, "fall volume");
    close(play.pitch, 1.125, "fall pitch");

    // EMPTY/noSound produces no commands for any action.
    engine.block_break(BlockSoundSet::EMPTY, pos);
    engine.block_place(BlockSoundSet::EMPTY, pos);
    engine.block_hit(BlockSoundSet::EMPTY, pos);
    engine.block_step(BlockSoundSet::EMPTY, player_pos);
    engine.block_fall(BlockSoundSet::EMPTY, player_pos);
    assert!(engine.take_commands().is_empty());
}

#[test]
fn sounds_json_defaults_weighted_selection_and_event_wrapper() {
    let mut engine = SoundEngine::with_seed(7);
    let count = engine
        .load_sounds_json(
            r#"{
              "test.weighted":{"sounds":[
                {"name":"a/first","weight":2},
                {"name":"a/second","weight":3,"volume":0.5,"pitch":1.25,
                 "stream":true,"attenuation_distance":32}
              ]},
              "test.wrapper":{"sounds":[
                {"name":"test.weighted","type":"event","volume":0.5,
                 "pitch":0.8,"weight":9}
              ]},
              "test.empty":{"sounds":[]}
            }"#,
        )
        .unwrap();
    assert_eq!(count, 3);
    assert_eq!(
        engine.needed_files(&["test.wrapper", "test.weighted"]),
        vec![
            "sounds/a/first.ogg".to_string(),
            "sounds/a/second.ogg".to_string()
        ]
    );

    // Direct weighted walk: total 5; index 0/1 -> first,
    // 2/3/4 -> second after subtracting weights.
    let mut first = Sound::file("a/first".into());
    first.weight = 2;
    let mut second = Sound::file("a/second".into());
    second.weight = 3;
    let weighed = WeighedSoundEvents {
        list: vec![first, second],
        subtitle: None,
    };
    for (index, expected) in [
        (0, "a/first"),
        (1, "a/first"),
        (2, "a/second"),
        (4, "a/second"),
    ] {
        let picked = weighed.get_sound(&mut |bound| {
            assert_eq!(bound, 5);
            index
        });
        assert_eq!(picked.unwrap().location, expected);
    }
    assert!(WeighedSoundEvents::default()
        .get_sound(&mut |_| panic!("empty must not roll"))
        .is_none());

    // Wrapper volume/pitch multiply the inner sampled
    // values and stream is OR-ed. Seed is fixed; either
    // inner file is valid, so assert the corresponding
    // exact pair.
    engine.set_listener((0.0, 0.0, 0.0), 0.0);
    engine.play(simple_sound_instance::positional(
        "test.wrapper",
        SoundSource::Block,
        1.0,
        1.0,
        0.0,
        0.0,
        0.0,
    ));
    let play = one_play(&mut engine);
    if play.path.ends_with("first.ogg") {
        close(play.volume, 0.5, "wrapper first volume");
        close(play.pitch, 0.8, "wrapper first pitch");
        assert!(!play.stream);
    } else {
        assert!(play.path.ends_with("second.ogg"));
        close(play.volume, 0.25, "wrapper second volume");
        close(play.pitch, 1.0, "wrapper second pitch");
        assert!(play.stream);
    }

    engine.play(simple_sound_instance::for_ui("test.empty"));
    engine.play(simple_sound_instance::for_ui("test.missing"));
    engine.play(simple_sound_instance::for_ui("test.missing"));
    assert!(engine.take_commands().is_empty());
    assert_eq!(engine.unknown_events, vec!["test.empty", "test.missing"]);
}

#[test]
fn category_master_gain_pitch_and_attenuation_formulas() {
    let mut volumes = [1.0; 11];
    volumes[source_index(SoundSource::Master)] = 0.5;
    volumes[source_index(SoundSource::Block)] = 0.4;
    volumes[source_index(SoundSource::Music)] = 0.25;
    close(
        final_category_volume(&volumes, SoundSource::Master),
        0.5,
        "master final",
    );
    close(
        final_category_volume(&volumes, SoundSource::Block),
        0.2,
        "block*master",
    );
    close(
        calculate_volume(2.0, SoundSource::Block, &volumes, 0.5),
        0.1,
        "clamp instance then category*gain",
    );
    close(calculate_pitch(0.1), 0.5, "pitch low clamp");
    close(calculate_pitch(3.0), 2.0, "pitch high clamp");
    close(calculate_pitch(1.25), 1.25, "pitch unchanged");

    let sound = Sound::file("x".into());
    close(
        sound.get_attenuation_distance(0.25),
        16.0,
        "attenuation min",
    );
    close(
        sound.get_attenuation_distance(2.0),
        32.0,
        "attenuation scaled",
    );
    close(linear_attenuation_gain(0.0, 16.0), 1.0, "gain at source");
    close(linear_attenuation_gain(8.0, 16.0), 0.5, "gain half");
    close(linear_attenuation_gain(16.0, 16.0), 0.0, "gain edge");
    close(linear_attenuation_gain(24.0, 16.0), 0.0, "gain beyond");
}

#[test]
fn positional_pan_and_distance_use_listener_yaw() {
    let mut engine = fixture_engine();
    // OG yaw 0 faces +Z (south); right hand is -X.
    engine.set_listener((0.0, 0.0, 0.0), 0.0);
    engine.local_sound(
        sound_events::LAVA_POP,
        SoundSource::Ambient,
        1.0,
        1.0,
        (-8.0, 0.0, 0.0),
    );
    let right = one_play(&mut engine);
    close(right.volume, 0.5, "8 of 16 attenuation");
    close(right.pan, 1.0, "west is right when facing south");

    engine.local_sound(
        sound_events::LAVA_POP,
        SoundSource::Ambient,
        1.0,
        1.0,
        (8.0, 0.0, 0.0),
    );
    let left = one_play(&mut engine);
    close(left.pan, -1.0, "east is left when facing south");

    engine.local_sound(
        sound_events::LAVA_POP,
        SoundSource::Ambient,
        1.0,
        1.0,
        (0.0, 0.0, 16.0),
    );
    assert!(
        engine.take_commands().is_empty(),
        "fully attenuated skipped"
    );
}

#[test]
fn ui_click_is_quarter_volume_ui_source_unattenuated() {
    let mut engine = fixture_engine();
    engine.set_listener((1000.0, 1000.0, 1000.0), 90.0);
    engine.ui_click();
    let play = one_play(&mut engine);
    assert_eq!(play.event, sound_events::UI_BUTTON_CLICK);
    assert_eq!(play.source, SoundSource::Ui);
    close(play.volume, 0.25, "UI click volume");
    close(play.pitch, 1.0, "UI click pitch");
    close(play.pan, 0.0, "UI click pan");
}

#[test]
fn zero_volume_skips_sfx_but_music_still_starts_silently() {
    let mut engine = fixture_engine();
    let mut volumes = [1.0; 11];
    volumes[source_index(SoundSource::Master)] = 0.0;
    engine.set_volumes(volumes);
    engine.ui_click();
    assert!(engine.take_commands().is_empty());

    for _ in 0..100 {
        engine.tick_music(Some(musics::MENU), false, MusicFrequency::Default);
    }
    let play = one_play(&mut engine);
    assert_eq!(play.event, sound_events::MUSIC_MENU);
    assert_eq!(play.source, SoundSource::Music);
    close(play.volume, 0.0, "silent music volume");
    assert_eq!(engine.music_playing(), Some(sound_events::MUSIC_MENU));
}

#[test]
fn hurt_death_variants_and_took_full_gate() {
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    player.hurt(1.0, player::DEATH_MESSAGE_GENERIC);
    assert_eq!(
        player.take_sound_events(),
        vec![GameSoundEvent::Hurt {
            event: sound_events::PLAYER_HURT
        }]
    );
    // Immediate weaker hit is inside damage cooldown and
    // does not take full damage, so no second hurt sound.
    player.hurt(0.5, player::DEATH_MESSAGE_GENERIC);
    assert!(player.take_sound_events().is_empty());

    for (key, expected) in [
        (player::DEATH_MESSAGE_DROWN, sound_events::PLAYER_HURT_DROWN),
        (
            player::DEATH_MESSAGE_LAVA,
            sound_events::PLAYER_HURT_ON_FIRE,
        ),
        (
            player::DEATH_MESSAGE_ON_FIRE,
            sound_events::PLAYER_HURT_ON_FIRE,
        ),
    ] {
        let mut p = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
        p.hurt(1.0, key);
        assert_eq!(
            p.take_sound_events(),
            vec![GameSoundEvent::Hurt { event: expected }]
        );
    }

    let mut dying = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    dying.hurt(100.0, player::DEATH_MESSAGE_LAVA);
    assert_eq!(dying.take_sound_events(), vec![GameSoundEvent::Death]);
}

#[test]
fn fall_damage_threshold_order_and_block_fall() {
    // calculateFallDamage: 8 blocks -> 5 (big, >4);
    // 7 blocks -> 4 (small). FallDamage is queued before
    // hurt() queues Hurt.
    let mut big = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    assert!(big.cause_fall_damage(8.0, 1.0));
    assert_eq!(
        big.take_sound_events(),
        vec![
            GameSoundEvent::FallDamage { dmg: 5 },
            GameSoundEvent::Hurt {
                event: sound_events::PLAYER_HURT
            }
        ]
    );
    let mut small = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    assert!(small.cause_fall_damage(7.0, 1.0));
    assert_eq!(
        small.take_sound_events()[0],
        GameSoundEvent::FallDamage { dmg: 4 }
    );

    let mut engine = fixture_engine();
    engine.play_game_event(
        GameSoundEvent::FallDamage { dmg: 5 },
        (0.5, 64.5, 0.5),
        Some(block_sound_sets::GRASS),
    );
    let found = plays(&mut engine);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].event, sound_events::PLAYER_BIG_FALL);
    close(found[0].volume, 1.0, "big fall volume");
    close(found[0].pitch, 1.0, "big fall pitch");
    assert_eq!(found[1].event, "block.grass.fall");
    close(found[1].volume, 0.5, "block fall volume");
    close(found[1].pitch, 0.75, "block fall pitch");

    engine.play_game_event(
        GameSoundEvent::FallDamage { dmg: 4 },
        (0.5, 64.5, 0.5),
        None,
    );
    let found = plays(&mut engine);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].event, sound_events::PLAYER_SMALL_FALL);
}

#[test]
fn bucket_fizz_pickup_burn_extinguish_and_levelup_formulas() {
    let mut engine = fixture_engine();
    let pos = BlockPos::new(0, 64, 0);
    let player_pos = (0.5, 64.5, 0.5);
    for (event, expected, source, volume, pitch) in [
        (
            GameSoundEvent::BucketFill { lava: false },
            sound_events::BUCKET_FILL,
            SoundSource::Player,
            1.0,
            Some(1.0),
        ),
        (
            GameSoundEvent::BucketFill { lava: true },
            sound_events::BUCKET_FILL_LAVA,
            SoundSource::Player,
            1.0,
            Some(1.0),
        ),
        (
            GameSoundEvent::BucketEmpty { lava: false, pos },
            sound_events::BUCKET_EMPTY,
            SoundSource::Block,
            1.0,
            Some(1.0),
        ),
        (
            GameSoundEvent::BucketEmpty { lava: true, pos },
            sound_events::BUCKET_EMPTY_LAVA,
            SoundSource::Block,
            1.0,
            Some(1.0),
        ),
        (
            GameSoundEvent::Fizz { pos },
            sound_events::LAVA_EXTINGUISH,
            SoundSource::Block,
            0.5,
            None,
        ),
        (
            GameSoundEvent::GenericBurn,
            sound_events::GENERIC_BURN,
            SoundSource::Player,
            0.4,
            None,
        ),
        (
            GameSoundEvent::ExtinguishFire,
            sound_events::GENERIC_EXTINGUISH_FIRE,
            SoundSource::Player,
            0.7,
            None,
        ),
        (
            GameSoundEvent::LevelUp { volume: 0.125 },
            sound_events::PLAYER_LEVELUP,
            SoundSource::Player,
            0.125,
            Some(1.0),
        ),
        (
            GameSoundEvent::XpPickup { pos: player_pos },
            sound_events::EXPERIENCE_ORB_PICKUP,
            SoundSource::Player,
            0.1,
            None,
        ),
        (
            GameSoundEvent::ItemPickup { pos: player_pos },
            sound_events::ITEM_PICKUP,
            SoundSource::Player,
            0.2,
            None,
        ),
    ] {
        engine.play_game_event(event, player_pos, None);
        let play = one_play(&mut engine);
        assert_eq!(play.event, expected);
        assert_eq!(play.source, source, "{expected}");
        close(play.volume, volume, expected);
        if let Some(pitch) = pitch {
            close(play.pitch, pitch, expected);
        }
    }
    // Jitter ranges after OG pitch clamp 0.5..2.
    for _ in 0..50 {
        engine.play_game_event(GameSoundEvent::Fizz { pos }, player_pos, None);
        let pitch = one_play(&mut engine).pitch;
        assert!((1.8..=2.0).contains(&pitch), "fizz pitch {pitch}");
        engine.play_game_event(GameSoundEvent::GenericBurn, player_pos, None);
        let pitch = one_play(&mut engine).pitch;
        assert!((2.0..=2.0).contains(&pitch), "burn clamped pitch {pitch}");
        engine.play_game_event(
            GameSoundEvent::ItemPickup { pos: player_pos },
            player_pos,
            None,
        );
        let pitch = one_play(&mut engine).pitch;
        assert!((0.6..=2.0).contains(&pitch), "item pitch {pitch}");
    }
}

#[test]
fn levelup_producer_conditions_and_volume() {
    let mut player = LocalPlayer::new(Vec3::new(0.5, 64.0, 0.5));
    player.living.entity.tick_count = 1000;
    player.give_experience_levels(4);
    assert!(player.take_sound_events().is_empty(), "level 4 no sound");
    player.give_experience_levels(1);
    assert_eq!(
        player.take_sound_events(),
        vec![GameSoundEvent::LevelUp {
            volume: (5.0 / 30.0) * 0.75
        }]
    );
    // Same tick / within 100 ticks: no repeat at level 10.
    player.give_experience_levels(5);
    assert!(player.take_sound_events().is_empty());
    player.living.entity.tick_count = 1101;
    player.give_experience_levels(5);
    assert_eq!(
        player.take_sound_events(),
        vec![GameSoundEvent::LevelUp {
            volume: (15.0 / 30.0) * 0.75
        }]
    );
}

#[test]
fn step_tracker_threshold_and_swim_outcome() {
    let mut engine = fixture_engine();
    // moveDist += horizontal*0.6; nextStep starts 1.
    assert_eq!(
        engine.tick_step_tracker(1.0, false, true, false, false),
        StepOutcome::None
    );
    assert_eq!(
        engine.tick_step_tracker(1.0, false, true, false, false),
        StepOutcome::Step
    );
    // nextStep=(int)1.2+1=2; another 1.8 horizontal adds
    // 1.08 -> 2.28, crosses.
    assert_eq!(
        engine.tick_step_tracker(1.8, false, true, false, false),
        StepOutcome::Step
    );
    engine.reset_step_tracker();
    assert_eq!(
        engine.tick_step_tracker(2.0, true, true, false, false),
        StepOutcome::None,
        "air support never steps"
    );
    engine.reset_step_tracker();
    assert_eq!(
        engine.tick_step_tracker(2.0, false, false, true, true),
        StepOutcome::Swim
    );
    engine.reset_step_tracker();
    assert_eq!(
        engine.tick_step_tracker(2.0, false, false, false, false),
        StepOutcome::None,
        "airborne dry movement produces neither"
    );
}

#[test]
fn underwater_enter_exit_loop_fade_and_additions() {
    let mut fade = UnderLiquidAmbientSoundInstance::new();
    for _ in 0..40 {
        fade.tick(true);
    }
    close(fade.volume, 1.0, "fade full after 40");
    for _ in 0..10 {
        fade.tick(false);
    }
    close(fade.volume, 0.5, "fade out twice as fast");
    for _ in 0..12 {
        fade.tick(false);
    }
    assert!(fade.stopped, "fade below zero stops");

    let mut handler = UnderwaterAmbientSoundHandler::new();
    assert_eq!(
        handler.tick(true, &mut || 0.00005),
        Some(sound_events::AMBIENT_UNDERWATER_LOOP_ADDITIONS_ULTRA_RARE)
    );
    assert_eq!(
        handler.tick(true, &mut || 0.0005),
        Some(sound_events::AMBIENT_UNDERWATER_LOOP_ADDITIONS_RARE)
    );
    assert_eq!(
        handler.tick(true, &mut || 0.005),
        Some(sound_events::AMBIENT_UNDERWATER_LOOP_ADDITIONS)
    );
    assert_eq!(handler.tick(true, &mut || 0.5), None);
    assert_eq!(
        handler.tick(false, &mut || panic!("dry must not roll")),
        None
    );

    let mut engine = fixture_engine();
    engine.tick_underwater(true, (0.5, 64.5, 0.5));
    let commands = engine.take_commands();
    let found: Vec<_> = commands
        .iter()
        .filter_map(|c| match c {
            SoundCommand::Play(play) => Some(play),
            _ => None,
        })
        .collect();
    assert!(found
        .iter()
        .any(|p| p.event == sound_events::AMBIENT_UNDERWATER_ENTER));
    let loop_play = found
        .iter()
        .find(|p| p.event == sound_events::AMBIENT_UNDERWATER_LOOP)
        .expect("underwater loop starts");
    assert!(loop_play.looping);
    assert_eq!(loop_play.source, SoundSource::Ambient);
    assert!(commands
        .iter()
        .any(|c| matches!(c, SoundCommand::SetVolume { .. })));

    engine.tick_underwater(false, (0.5, 64.5, 0.5));
    let found = plays(&mut engine);
    assert!(found
        .iter()
        .any(|p| p.event == sound_events::AMBIENT_UNDERWATER_EXIT));
}

#[test]
fn cave_moodiness_accumulates_decays_and_positions_play() {
    let mut engine = fixture_engine();
    engine.set_listener((0.5, 65.62, 0.5), 0.0);
    // Dark sample, block brightness 0:
    // moodiness -= (0-1)/6000 = +1/6000 per tick.
    for _ in 0..3000 {
        engine.tick_cave_mood((0.5, 64.0, 0.5), 65.62, (0, 64, 0), 0, 0);
    }
    assert!(
        (engine.moodiness() - 0.5).abs() < 1.0e-4,
        "half moodiness {}",
        engine.moodiness()
    );
    assert!(engine.take_commands().is_empty());
    // Sky brightness decays moodiness and clamps at zero.
    for _ in 0..1000 {
        engine.tick_cave_mood((0.5, 64.0, 0.5), 65.62, (0, 64, 0), 15, 0);
    }
    close(engine.moodiness(), 0.0, "sky decay clamp");
    // 6000 dark ticks reach 1 mathematically; f32
    // accumulation lands a hair under, so allow the
    // next tick exactly as the OG float state would.
    for _ in 0..6001 {
        engine.tick_cave_mood((0.5, 64.0, 0.5), 65.62, (8, 64, 0), 0, 0);
    }
    let play = one_play(&mut engine);
    assert_eq!(play.event, sound_events::AMBIENT_CAVE);
    assert_eq!(play.source, SoundSource::Ambient);
    assert!(
        play.volume > 0.0 && play.volume < 1.0,
        "positional cave volume"
    );
    close(engine.moodiness(), 0.0, "moodiness reset");
}

#[test]
fn music_selection_subset_and_manager_delays() {
    assert_eq!(musics::MENU.sound, sound_events::MUSIC_MENU);
    assert_eq!((musics::MENU.min_delay, musics::MENU.max_delay), (20, 600));
    const _: () = assert!(musics::MENU.replace_current_music);
    assert_eq!(
        (musics::GAME.min_delay, musics::GAME.max_delay),
        (12000, 24000)
    );
    assert_eq!(
        (musics::CREATIVE.min_delay, musics::CREATIVE.max_delay),
        (12000, 24000)
    );
    const _: () = assert!(!musics::GAME.replace_current_music);
    assert_eq!(
        background_music::OVERWORLD.select(false, false),
        Some(musics::GAME)
    );
    assert_eq!(
        background_music::OVERWORLD.select(true, false),
        Some(musics::CREATIVE)
    );
    // No underwater entry in overworld dimension data:
    // creative/default still wins (biome overrides deferred).
    assert_eq!(
        background_music::OVERWORLD.select(true, true),
        Some(musics::CREATIVE)
    );
    assert_eq!(
        background_music::OVERWORLD.select(false, true),
        Some(musics::GAME)
    );

    let mut manager = MusicManager::new(MusicFrequency::Default);
    let mut rng = |min: i32, _max: i32| min;
    for tick in 1..100 {
        assert_eq!(
            manager.tick(Some(musics::MENU), 1.0, false, false, &mut rng),
            MusicAction::None,
            "starting delay tick {tick}"
        );
    }
    assert_eq!(
        manager.tick(Some(musics::MENU), 1.0, false, false, &mut rng),
        MusicAction::Start(musics::MENU)
    );

    // Loading screen blocks the start even after delay.
    let mut loading = MusicManager::new(MusicFrequency::Default);
    loading.next_song_delay = 1;
    assert_eq!(
        loading.tick(Some(musics::MENU), 1.0, false, true, &mut rng),
        MusicAction::None
    );
    assert_eq!(
        loading.tick(Some(musics::MENU), 1.0, false, false, &mut rng),
        MusicAction::Start(musics::MENU)
    );

    // Menu music replaces game music; delay roll is
    // nextInt(0, minDelay/2=10), modelled with min.
    let mut replace = MusicManager::new(MusicFrequency::Default);
    replace.current_music = Some(musics::GAME);
    // Rolled replace delay 0: OG stops old and starts new
    // in the same tick, so both actions are reported.
    assert_eq!(
        replace.tick(Some(musics::MENU), 1.0, true, false, &mut rng),
        MusicAction::StopAndStart(musics::MENU)
    );
    assert_eq!(replace.current_music, Some(musics::MENU));
    assert_eq!(replace.next_song_delay, i32::MAX);

    // Frequencies: constant 100; default/frequent caps.
    assert_eq!(
        MusicFrequency::Constant.get_next_song_delay(Some(musics::GAME), &mut rng),
        100
    );
    assert_eq!(
        MusicFrequency::Default.get_next_song_delay(None, &mut rng),
        24000
    );
    assert_eq!(
        MusicFrequency::Frequent.get_next_song_delay(None, &mut rng),
        12000
    );
    let mut capped = |min: i32, max: i32| {
        assert_eq!((min, max), (12000, 12000));
        max
    };
    assert_eq!(
        MusicFrequency::Frequent.get_next_song_delay(Some(musics::GAME), &mut capped),
        12000
    );

    // stopPlaying delay = frequency delay + 100.
    let mut stopped = MusicManager::new(MusicFrequency::Constant);
    stopped.current_music = Some(musics::GAME);
    assert_eq!(
        stopped.stop_playing(Some(musics::GAME), &mut rng),
        MusicAction::Stop
    );
    assert_eq!(stopped.next_song_delay, 200);
}

#[test]
fn engine_music_finish_and_category_refresh() {
    let mut engine = SoundEngine::with_seed(3);
    engine
        .load_sounds_json(
            r#"{"music.menu":{"sounds":[
              {"name":"music/menu","volume":0.4,"stream":true}
            ]}}"#,
        )
        .unwrap();
    for _ in 0..100 {
        engine.tick_music(Some(musics::MENU), false, MusicFrequency::Default);
    }
    let play = one_play(&mut engine);
    close(play.volume, 0.4, "sampled music volume");
    assert!(play.stream);

    let mut volumes = [1.0; 11];
    volumes[source_index(SoundSource::Master)] = 0.5;
    volumes[source_index(SoundSource::Music)] = 0.5;
    engine.set_volumes(volumes);
    engine.refresh_category_volume(SoundSource::Music);
    let commands = engine.take_commands();
    assert_eq!(commands.len(), 1);
    match commands[0] {
        SoundCommand::SetVolume { id, volume } => {
            assert_eq!(id, play.id);
            close(volume, 0.1, "0.4 sampled * 0.5 music * 0.5 master");
        }
        ref other => panic!("expected SetVolume, got {other:?}"),
    }

    // Finished track clears active state; manager then
    // schedules by frequency rather than restarting at once.
    engine.on_finished(play.id);
    engine.tick_music(Some(musics::MENU), false, MusicFrequency::Constant);
    // Constant frequency was just selected, which resets
    // delay to 100 via set_minutes_between_songs; no
    // immediate restart command is queued.
    assert!(plays(&mut engine).is_empty());
}

#[test]
fn needed_files_enumerates_unique_sorted_recursive_paths() {
    let engine = fixture_engine();
    let sfx = engine.needed_files(SFX_EVENTS);
    assert_eq!(sfx.len(), SFX_EVENTS.len());
    let mut sorted = sfx.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sfx, sorted);
    assert!(sfx
        .iter()
        .all(|p| p.starts_with("sounds/") && p.ends_with(".ogg")));
    let music = engine.needed_files(MUSIC_EVENTS);
    assert_eq!(music.len(), MUSIC_EVENTS.len());
    assert!(engine.needed_files(&["missing.event"]).is_empty());
}

#[test]
fn pause_resume_commands_are_queued() {
    let mut engine = fixture_engine();
    engine.pause_all_except_music_ui();
    engine.resume_all();
    assert_eq!(
        engine.take_commands(),
        vec![SoundCommand::PauseAllExceptMusicUi, SoundCommand::ResumeAll]
    );
}
