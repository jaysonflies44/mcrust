//! Android platform shell (B3, master prompt §15 / Phases 3, 13, 16).
//!
//! Cross-cutting platform code, outside the JAR package mirror. It holds
//! **no game rules**: only the surface/lifecycle state machine and, on
//! Android, the JNI boundary plus a raw OpenGL ES 3.0 clear-colour proof.
//! The rendering-backend decision and rejected alternatives are recorded
//! in DECISIONS.md / ANDROID.md (B3, 2026-12-30): raw GLES 3.0 through a
//! thin own FFI layer, plain Java `Activity` + `GLSurfaceView`, zero
//! external crates.
//!
//! The state machine is platform-independent so host tests can verify
//! lifecycle semantics (created → changed → frames; pause blocks frames;
//! context recreation resets GPU-side state) without a device. On-device
//! behaviour is **not** claimed until Jayson runs the APK on the Helio
//! G96 phone; host/APK-structure evidence is reported as exactly that.
//!
//! C5 adds the GLES world renderer (`renderer` module, Android only):
//! official client-JAR download (Java platform TLS) -> Rust verify +
//! extract -> generate/light/mesh -> texture-array atlas draw with
//! drag-look proof. Player controls are C6, interaction C7,
//! title/menu/pause/HUD C8 (gui module + platform::menu).

#[cfg(target_os = "android")]
pub mod gui;
pub mod renderer;

/// Surface/lifecycle state for the shell proof. Mirrors the callbacks a
/// `GLSurfaceView.Renderer` receives; a future renderer (Phase 13) owns
/// GPU resources keyed to `surface_generation`, recreating them whenever
/// the EGL context is lost (`preserveEGLContextOnPause=false`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellState {
    /// Incremented on every surface (re)creation; GPU resources from an
    /// older generation are invalid.
    pub surface_generation: u64,
    pub width: i32,
    pub height: i32,
    pub paused: bool,
    pub frames_drawn: u64,
    pub touches_seen: u64,
    pub last_touch_action: i32,
}

impl Default for ShellState {
    fn default() -> Self {
        Self::new()
    }
}

impl ShellState {
    pub fn new() -> Self {
        ShellState {
            surface_generation: 0,
            width: 0,
            height: 0,
            paused: false,
            frames_drawn: 0,
            touches_seen: 0,
            last_touch_action: -1,
        }
    }

    /// EGL context (re)created. Any previous GPU state is gone.
    pub fn on_surface_created(&mut self) {
        self.surface_generation += 1;
        self.width = 0;
        self.height = 0;
    }

    /// Surface resized/rotated. Non-positive sizes are rejected (the
    /// surface is not drawable yet) rather than stored.
    pub fn on_surface_changed(&mut self, width: i32, height: i32) -> bool {
        if width <= 0 || height <= 0 {
            return false;
        }
        self.width = width;
        self.height = height;
        true
    }

    pub fn on_pause(&mut self) {
        self.paused = true;
    }

    pub fn on_resume(&mut self) {
        self.paused = false;
    }

    /// Whether a frame may be drawn now: needs a sized surface and must
    /// not be paused. `GLSurfaceView.onPause` also stops its render
    /// thread; this guard is the native-side belt to that brace.
    pub fn drawable(&self) -> bool {
        !self.paused && self.width > 0 && self.height > 0
    }

    /// Record one drawn frame; returns the clear colour for it, or
    /// `None` when not drawable (frame not counted).
    pub fn draw_frame(&mut self) -> Option<(f32, f32, f32, f32)> {
        if !self.drawable() {
            return None;
        }
        let colour = clear_colour(self.frames_drawn);
        self.frames_drawn += 1;
        Some(colour)
    }

    /// Record a raw touch event (Android `MotionEvent` action code).
    /// Mapping touches to game semantics is Phase 14.15/16.5 design in
    /// ANDROID.md, implemented in Milestone C — not here.
    pub fn on_touch(&mut self, action: i32) -> u64 {
        self.touches_seen += 1;
        self.last_touch_action = action;
        self.touches_seen
    }
}

/// Deterministic clear colour for frame `n`: a slow triangle-wave pulse
/// so a human can see the surface is really redrawing (and freezing on
/// pause), with no game meaning. Pure function for host tests.
pub fn clear_colour(frame: u64) -> (f32, f32, f32, f32) {
    const PERIOD: u64 = 240;
    let phase = (frame % PERIOD) as f32 / PERIOD as f32; // 0.0..1.0
    let tri = if phase < 0.5 {
        phase * 2.0
    } else {
        2.0 - phase * 2.0
    };
    (0.05 + 0.10 * tri, 0.25 + 0.35 * tri, 0.35 + 0.30 * tri, 1.0)
}

#[cfg(target_os = "android")]
mod jni_shell {
    //! JNI exports. Method names must match
    //! `dev.mcrust.McRustActivity` exactly; the Activity loads
    //! this library from its own static initializer so symbols
    //! register under the app classloader (ANDROID.md).
    //! C8: title/menu/pause/HUD flow (platform::menu) over the
    //! C5-C7 world; world creation runs on a Java worker
    //! thread via nativeCreateWorld with progress status.
    use super::gui::{capture_world_icon, BootstrapRenderer, GuiRenderer};
    use super::renderer::{
        ensure_extracted, prepare_world_with_saved, PreparedWorld, WorldRenderer, SKY_CLEAR,
    };
    use super::ShellState;
    use crate::net::minecraft::client::gui::hud::Hud;
    use crate::net::minecraft::client::renderer::chunk::section_compiler::MeshWorld;
    use crate::net::minecraft::core::block_pos::BlockPos;
    use crate::net::minecraft::world::level::storage::level_storage_source::LevelStorageSource;
    use crate::net::minecraft::world::level::storage::primary_level_data::PrimaryLevelData;
    use crate::platform::download::{LineKind, Phase, ProgressLog};
    use crate::platform::gui_assets::{load_gui_assets, GuiAssets};
    use crate::platform::menu::{gui_scale_factor, AppScreen, MenuState, PendingAction};
    use crate::platform::save;
    use crate::platform::sound::{GameSoundEvent, SoundCommand, SoundEngine};
    use std::ffi::{c_char, c_int, c_uint, c_void, CStr, CString};
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    static PREPARED: Mutex<Option<PreparedWorld>> = Mutex::new(None);
    static RENDERER: Mutex<Option<WorldRenderer>> = Mutex::new(None);
    static GAME: Mutex<Option<GameState>> = Mutex::new(None);
    static MENU: Mutex<Option<MenuState>> = Mutex::new(None);
    static GUI_ASSETS: Mutex<Option<GuiAssets>> = Mutex::new(None);
    static GUI_RENDERER: Mutex<Option<GuiRenderer>> = Mutex::new(None);
    static CACHE_INFO: Mutex<Option<(String, String, String, u64)>> = Mutex::new(None);
    /// G6 download-screen state (Java events -> Rust).
    static DOWNLOAD: Mutex<Option<ProgressLog>> = Mutex::new(None);
    /// G6 generating-screen state (same component).
    static GEN_LOG: Mutex<Option<ProgressLog>> = Mutex::new(None);
    static BOOTSTRAP_RENDERER: Mutex<Option<BootstrapRenderer>> = Mutex::new(None);
    static START: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    static ACTIVE_WORLD: Mutex<Option<ActiveWorld>> = Mutex::new(None);
    /// World icon captured for the current pause (reset in
    /// game); capture runs on the GL thread before overlay.
    static ICON_CAPTURED_FOR_PAUSE: Mutex<bool> = Mutex::new(false);
    /// G12 sound engine (commands drained by Java via
    /// nativePollSoundCommands).
    static SOUND: Mutex<Option<SoundEngine>> = Mutex::new(None);
    static SOUND_LAST_TICK_MS: Mutex<u64> = Mutex::new(0);
    static SOUND_PAUSED: Mutex<bool> = Mutex::new(false);
    static SOUND_VOLUMES: Mutex<[f32; 11]> = Mutex::new([1.0; 11]);

    struct ActiveWorld {
        id: String,
        dir: PathBuf,
        level: PrimaryLevelData,
        /// WorldOptions subset preserved across saves (G1).
        gen: save::WorldGenSettings,
    }

    struct GameState {
        player: crate::net::minecraft::client::player::local_player::LocalPlayer,
        game_mode:
            crate::net::minecraft::client::multiplayer::multi_player_game_mode::MultiPlayerGameMode,
        touch: crate::platform::touch::TouchControls,
        timer: crate::net::minecraft::client::delta_tracker__timer::Timer,
        start: std::time::Instant,
        hud: Hud,
        item_entities: Vec<crate::net::minecraft::world::entity::item::item_entity::ItemEntity>,
        /// G7 first-person equip state + avatar + lightmap.
        hands: crate::net::minecraft::client::player::first_person_hands_and_items::FirstPersonHandsAndItems,
        avatar: crate::net::minecraft::client::renderer::entity::player::avatar_renderer::AvatarRenderer,
        lightmap_extractor:
            crate::net::minecraft::client::renderer::lightmap_render_state_extractor::LightmapRenderStateExtractor,
        lightmap_state:
            crate::net::minecraft::client::renderer::state::lightmap_render_state::LightmapRenderState,
        /// G11 OG Camera eyeHeight/fovModifier smoothing.
        camera_anim: crate::net::minecraft::client::camera::CameraAnimState,
        /// G12 step/splash tracking (prev tick state).
        sound_prev_pos: crate::net::minecraft::world::phys::vec3::Vec3,
        sound_was_in_water: bool,
        /// H OG Minecraft.particleEngine (terrain subset).
        particle_engine:
            crate::net::minecraft::client::particle::particle_engine::ParticleEngine,
    }

    /// G7 held-item model id + block kind for a starter
    /// stack: item registry name -> `block/<name>` model
    /// (starter item definitions point there; evidence_g7).
    fn held_item_model(
        prepared: &PreparedWorld,
        stack: crate::net::minecraft::world::item::item_stack::ItemStack,
    ) -> Option<(
        String,
        crate::net::minecraft::world::level::block::block::BlockKind,
    )> {
        if stack.is_empty() {
            return None;
        }
        let name = prepared
            .world
            .registries
            .item
            .get_key_by_id(stack.get_item_id())?
            .get_path()
            .to_string();
        let kind = prepared
            .world
            .registries
            .block_by_name(&name)
            .map(|b| b.kind())
            .unwrap_or(crate::net::minecraft::world::level::block::block::BlockKind::Plain);
        Some((format!("block/{name}"), kind))
    }

    /// G7 held-item quads: display transform for `context`
    /// applied inside `pose`, then model quads.
    fn held_item_quads(
        prepared: &PreparedWorld,
        stack: crate::net::minecraft::world::item::item_stack::ItemStack,
        context: &str,
        left_hand: bool,
        mut pose: crate::platform::render_math::PoseStack,
        light: [f32; 2],
    ) -> Vec<crate::platform::render_math::DynamicQuad> {
        let Some((model_id, kind)) = held_item_model(prepared, stack) else {
            return Vec::new();
        };
        // I2: item/generated held types (OG item model
        // definitions): buckets + plant items are flat
        // generated sprites, not block models.
        let name = model_id.trim_start_matches("block/");
        let generated_texture = match name {
            "bucket" | "water_bucket" | "lava_bucket" | "leaf_litter" => {
                Some(format!("item/{name}"))
            }
            "short_grass" | "red_shrub" | "brown_mushroom" | "poplar_sapling" => {
                Some(format!("block/{name}"))
            }
            _ => None,
        };
        if let Some(texture) = generated_texture {
            // items/short_grass.json grass tint (temp 0.5,
            // downfall 1.0) = item_grass_tint.
            let tint = if name == "short_grass" {
                prepared.compiler.item_grass_tint()
            } else {
                [1.0, 1.0, 1.0]
            };
            return prepared
                .compiler
                .generated_item_quads(&texture, tint, context, left_hand, pose, light);
        }
        if let Some(model) = prepared.compiler.models().model_by_id(&model_id) {
            model
                .display
                .get_transform(context)
                .apply(left_hand, &mut pose);
        }
        prepared
            .compiler
            .item_model_quads(&model_id, kind, pose.last(), light)
    }

    /// G7 player light coords at the eye block (entity
    /// light subset: block/sky levels at eye position).
    fn player_light(prepared: &PreparedWorld, pos: [f32; 3]) -> [f32; 2] {
        let (x, y, z) = (
            pos[0].floor() as i32,
            (pos[1] + 1.62).floor() as i32,
            pos[2].floor() as i32,
        );
        crate::platform::render_math::light_coords(
            prepared.world.block_light(x, y, z),
            prepared.world.sky_light(x, y, z),
        )
    }

    /// H entity light coords at an entity position
    /// (OG EntityRenderer light coords: block/sky at the
    /// entity block position; falling sand / item
    /// entities were full-bright before).
    fn entity_light(prepared: &PreparedWorld, pos: [f32; 3]) -> [f32; 2] {
        let (x, y, z) = (
            pos[0].floor() as i32,
            pos[1].floor() as i32,
            pos[2].floor() as i32,
        );
        crate::platform::render_math::light_coords(
            prepared.world.block_light(x, y, z),
            prepared.world.sky_light(x, y, z),
        )
    }

    /// G7 shadow world adapter over the playable world.
    struct ShadowAdapter<'a> {
        prepared: &'a PreparedWorld,
        sky_darken: i32,
    }
    impl crate::net::minecraft::client::renderer::feature::shadow_feature_renderer::ShadowWorld
        for ShadowAdapter<'_>
    {
        fn is_full_cube(&self, x: i32, y: i32, z: i32) -> bool {
            use crate::net::minecraft::world::entity::entity::CollisionWorld;
            self.prepared.world.is_solid(x, y, z)
        }
        fn raw_brightness(&self, x: i32, y: i32, z: i32) -> i32 {
            let sky = self.prepared.world.sky_light(x, y, z) - self.sky_darken;
            sky.max(self.prepared.world.block_light(x, y, z))
                .clamp(0, 15)
        }
    }

    static STATE: Mutex<ShellState> = Mutex::new(ShellState {
        surface_generation: 0,
        width: 0,
        height: 0,
        paused: false,
        frames_drawn: 0,
        touches_seen: 0,
        last_touch_action: -1,
    });

    const GL_COLOR_BUFFER_BIT: c_uint = 0x0000_4000;
    const GL_VENDOR: c_uint = 0x1F00;
    const GL_RENDERER: c_uint = 0x1F01;
    const GL_VERSION: c_uint = 0x1F02;

    #[link(name = "GLESv3")]
    extern "C" {
        fn glClearColor(red: f32, green: f32, blue: f32, alpha: f32);
        fn glClear(mask: c_uint);
        fn glViewport(x: c_int, y: c_int, width: c_int, height: c_int);
        fn glGetString(name: c_uint) -> *const u8;
    }

    fn gl_string(name: c_uint) -> String {
        let ptr = unsafe { glGetString(name) };
        if ptr.is_null() {
            return "<null>".to_string();
        }
        unsafe { CStr::from_ptr(ptr as *const c_char) }
            .to_string_lossy()
            .into_owned()
    }

    fn with_state<R>(f: impl FnOnce(&mut ShellState) -> R) -> R {
        let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut guard)
    }

    fn menu_mut<R>(f: impl FnOnce(&mut MenuState) -> R) -> R {
        let mut guard = MENU.lock().unwrap_or_else(|e| e.into_inner());
        let menu = guard.get_or_insert_with(MenuState::new);
        f(menu)
    }

    fn download_mut<R>(f: impl FnOnce(&mut ProgressLog) -> R) -> R {
        let mut guard = DOWNLOAD.lock().unwrap_or_else(|e| e.into_inner());
        let state = guard.get_or_insert_with(|| ProgressLog::new("Downloading game data"));
        f(state)
    }

    fn gen_mut<R>(f: impl FnOnce(&mut ProgressLog) -> R) -> R {
        let mut guard = GEN_LOG.lock().unwrap_or_else(|e| e.into_inner());
        let state = guard.get_or_insert_with(|| ProgressLog::new("Generating world"));
        f(state)
    }

    fn ensure_bootstrap_renderer(generation: u64) {
        let mut renderer = BOOTSTRAP_RENDERER.lock().unwrap_or_else(|e| e.into_inner());
        if renderer
            .as_ref()
            .map(|r| r.generation() != generation)
            .unwrap_or(false)
        {
            *renderer = None;
        }
        if renderer.is_none() {
            match BootstrapRenderer::upload(generation) {
                Ok(r) => *renderer = Some(r),
                Err(e) => {
                    crate::log_error!("android.g6", "bootstrap upload failed: {e}")
                }
            }
        }
    }

    fn time_ms() -> u64 {
        let mut start = START.lock().unwrap_or_else(|e| e.into_inner());
        let start = start.get_or_insert_with(std::time::Instant::now);
        start.elapsed().as_millis() as u64
    }

    fn random_seed() -> i64 {
        use crate::net::minecraft::util::random_source;
        let mut rng = random_source::create();
        rng.next_long()
    }

    fn now_millis() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }

    /// App-private game dir: parent of <filesDir>/mcrust-cache.
    /// Saves: <gameDir>/saves, options: <gameDir>/options.txt.
    fn game_dir() -> Option<PathBuf> {
        let info = CACHE_INFO
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()?;
        Path::new(&info.0).parent().map(|p| p.to_path_buf())
    }

    fn refresh_saved_worlds() {
        let Some(dir) = game_dir() else { return };
        let source = LevelStorageSource::create_default(dir.join("saves"));
        match source.load_level_summaries() {
            Ok(worlds) => menu_mut(|m| m.set_saved_worlds(worlds)),
            Err(e) => menu_mut(|m| m.status = format!("saved worlds unavailable: {e}")),
        }
    }

    fn save_options_now() -> Result<(), String> {
        let dir = game_dir().ok_or("options save before prepare")?;
        let (options, unknown) = menu_mut(|m| (m.options.clone(), m.options_unknown.clone()));
        save::save_options(&dir.join("options.txt"), &options, &unknown)
    }

    fn save_current_world() -> Result<String, String> {
        let prepared = PREPARED.lock().unwrap_or_else(|e| e.into_inner());
        let game = GAME.lock().unwrap_or_else(|e| e.into_inner());
        let mut active_guard = ACTIVE_WORLD.lock().unwrap_or_else(|e| e.into_inner());
        let (Some(prepared), Some(game), Some(active)) =
            (prepared.as_ref(), game.as_ref(), active_guard.as_mut())
        else {
            return Err("no active world to save".to_string());
        };
        let ticks = menu_mut(|m| m.game_ticks);
        active.level.game_time = ticks as i64;
        active.level.last_played = now_millis();
        active.level.initialized = true;
        let bytes = save::save_world_with_settings(
            &active.dir,
            &active.level,
            active.gen,
            &prepared.world,
            &game.player,
            ticks as i64,
        )?;
        Ok(format!(
            "saved {} [{}] ({} region bytes)",
            active.level.level_name, active.id, bytes
        ))
    }

    fn sound_mut<R>(f: impl FnOnce(&mut SoundEngine) -> R) -> R {
        let mut guard = SOUND.lock().unwrap_or_else(|e| e.into_inner());
        let engine = guard.get_or_insert_with(SoundEngine::new);
        f(engine)
    }

    /// G12: load sounds.json from the Java-downloaded
    /// cache (cacheDir/sounds/sounds.json) when present.
    /// Returns a status note for the download log.
    fn load_sounds(cache_dir: &Path) -> String {
        let path = cache_dir.join("sounds").join("sounds.json");
        match std::fs::read_to_string(&path) {
            Ok(text) => sound_mut(|engine| {
                if engine.loaded {
                    return "sounds already loaded".to_string();
                }
                match engine.load_sounds_json(&text) {
                    Ok(count) => {
                        let sfx = engine
                            .needed_files(crate::platform::sound::SFX_EVENTS)
                            .len();
                        let music = engine
                            .needed_files(crate::platform::sound::MUSIC_EVENTS)
                            .len();
                        format!(
                            "sounds.json loaded ({count} events; {sfx} SFX ogg cached, {music} music tracks on demand)"
                        )
                    }
                    Err(e) => format!("sounds.json unusable: {e}"),
                }
            }),
            Err(_) => "sounds.json not downloaded yet (silent until prepare)".to_string(),
        }
    }

    /// G12 per-frame sound housekeeping: category volumes
    /// from G2 options (live), UI clicks, MusicManager
    /// tick at 20 TPS, pause/resume transitions
    /// (pauseAllExcept(MUSIC, UI)).
    fn tick_sound_frame(screen: AppScreen) {
        let (volumes, clicks, frequency_name) = menu_mut(|m| {
            let mut volumes = [1.0f32; 11];
            for (i, v) in volumes.iter_mut().enumerate() {
                *v = m.options.sound_volume(i) as f32;
            }
            let frequency = match m.options.get("musicFrequency") {
                crate::net::minecraft::client::options::OptValue::Str(s) => s,
                _ => "DEFAULT".to_string(),
            };
            (volumes, m.take_ui_clicks(), frequency)
        });
        let paused = menu_mut(|m| m.is_paused());
        sound_mut(|engine| {
            let mut last = SOUND_VOLUMES.lock().unwrap_or_else(|e| e.into_inner());
            if *last != volumes {
                engine.set_volumes(volumes);
                for source in crate::net::minecraft::sounds::sound_source::SoundSource::VALUES {
                    engine.refresh_category_volume(source);
                }
                *last = volumes;
            }
            for _ in 0..clicks {
                engine.ui_click();
            }
            let mut was_paused = SOUND_PAUSED.lock().unwrap_or_else(|e| e.into_inner());
            if paused && !*was_paused {
                engine.pause_all_except_music_ui();
            } else if !paused && *was_paused {
                engine.resume_all();
            }
            *was_paused = paused;
            // MusicManager.tick at 20 TPS.
            let now = time_ms();
            let mut last_tick = SOUND_LAST_TICK_MS.lock().unwrap_or_else(|e| e.into_inner());
            if *last_tick == 0 {
                *last_tick = now;
            }
            let mut ticks = ((now - *last_tick) / 50).min(5);
            if ticks > 0 {
                *last_tick += ticks * 50;
            }
            let in_world = matches!(
                screen,
                AppScreen::InGame
                    | AppScreen::Pause
                    | AppScreen::Inventory
                    | AppScreen::CreativeInventory
                    | AppScreen::Death
                    | AppScreen::ConfirmDeathTitle
            ) || (screen.is_options_screen() && paused);
            let loading = matches!(screen, AppScreen::Loading | AppScreen::Generating);
            let frequency =
                crate::net::minecraft::client::sounds::music_manager::MusicFrequency::from_option_name(
                    &frequency_name,
                );
            while ticks > 0 {
                ticks -= 1;
                let situational = if in_world {
                    let (creative, underwater) = {
                        let game = GAME.lock().unwrap_or_else(|e| e.into_inner());
                        match game.as_ref() {
                            Some(game) => (
                                game.player.abilities.instabuild && game.player.abilities.mayfly,
                                game.player.living.entity.eye_in_water,
                            ),
                            None => (false, false),
                        }
                    };
                    crate::net::minecraft::world::attribute::background_music::OVERWORLD
                        .select(creative, underwater)
                } else {
                    Some(crate::net::minecraft::sounds::musics::MENU)
                };
                engine.tick_music(situational, loading, frequency);
            }
        });
    }

    fn install_world(
        prepared: PreparedWorld,
        mut player: crate::net::minecraft::client::player::local_player::LocalPlayer,
        active: ActiveWorld,
        game_ticks: u64,
    ) {
        use crate::net::minecraft::client::delta_tracker__timer::{Timer, TICKS_PER_SECOND};
        // G5: saved playerGameType + abilities win;
        // otherwise level.dat GameType applies live
        // (updatePlayerAbilities: creative mayfly/
        // instabuild/invulnerable).
        if !player.has_saved_game_type {
            player.set_game_type(
                crate::net::minecraft::world::level::game_type::GameType::by_id(
                    active.level.game_type,
                ),
            );
        }
        let player_game_type = player.game_type;
        let dead_on_load = player.living.is_dead_or_dying();
        let death_snapshot = (player.score, player.death_message_key);
        *GAME.lock().unwrap_or_else(|e| e.into_inner()) = Some(GameState {
            player,
            game_mode: crate::net::minecraft::client::multiplayer::multi_player_game_mode::MultiPlayerGameMode::new(),
            touch: crate::platform::touch::TouchControls::new(),
            timer: Timer::new(TICKS_PER_SECOND, 0),
            start: std::time::Instant::now(),
            hud: Hud::new(),
            item_entities: Vec::new(),
            hands: crate::net::minecraft::client::player::first_person_hands_and_items::FirstPersonHandsAndItems::new(),
            avatar: crate::net::minecraft::client::renderer::entity::player::avatar_renderer::AvatarRenderer::new(false),
            lightmap_extractor: crate::net::minecraft::client::renderer::lightmap_render_state_extractor::LightmapRenderStateExtractor::new(),
            lightmap_state: Default::default(),
            camera_anim: Default::default(),
            sound_prev_pos: crate::net::minecraft::world::phys::vec3::Vec3::ZERO,
            sound_was_in_water: false,
            particle_engine:
                crate::net::minecraft::client::particle::particle_engine::ParticleEngine::new(),
        });
        let world_options =
            crate::net::minecraft::client::gui::screens::world_options_screen::WorldOptionsState {
                game_type: crate::net::minecraft::world::level::game_type::GameType::by_id(
                    active.level.game_type,
                ),
                personal_game_type: player_game_type,
                allow_commands: active.level.allow_commands,
                difficulty: crate::net::minecraft::world::difficulty::Difficulty::by_name(
                    &active.level.difficulty,
                )
                .unwrap_or(crate::net::minecraft::world::difficulty::Difficulty::Normal),
                difficulty_locked: active.level.difficulty_locked,
            };
        *PREPARED.lock().unwrap_or_else(|e| e.into_inner()) = Some(prepared);
        *ACTIVE_WORLD.lock().unwrap_or_else(|e| e.into_inner()) = Some(active);
        *RENDERER.lock().unwrap_or_else(|e| e.into_inner()) = None;
        menu_mut(|m| {
            m.player_game_type = player_game_type;
            m.game_ticks = game_ticks;
            m.last_autosave_tick = game_ticks;
            m.sync_world_options(world_options);
            m.on_world_ready();
            if dead_on_load {
                m.on_player_death(death_snapshot.0, death_snapshot.1);
            }
        });
    }

    /// G3 respawn execution: player back at world spawn,
    /// keepInventory false (OG default; no game-rule system
    /// yet), death screen closes to InGame.
    fn do_respawn() {
        let prepared = PREPARED.lock().unwrap_or_else(|e| e.into_inner());
        let mut game = GAME.lock().unwrap_or_else(|e| e.into_inner());
        if let (Some(prepared), Some(game)) = (prepared.as_ref(), game.as_mut()) {
            let (sx, sy, sz) = prepared.spawn;
            game.player.respawn(
                crate::net::minecraft::world::phys::vec3::Vec3::new(
                    sx as f64 + 0.5,
                    sy as f64,
                    sz as f64 + 0.5,
                ),
                false,
            );
            game.hud = Hud::new();
        }
        menu_mut(|m| m.on_respawned());
    }

    /// G4: spawn a dropped item entity from the player
    /// hand (OG LivingEntity.drop thrownFromHand).
    fn spawn_drop(
        game: &mut GameState,
        stack: crate::net::minecraft::world::item::item_stack::ItemStack,
    ) {
        if stack.is_empty() {
            return;
        }
        let eye = game.player.entity().get_eye_position();
        let (yaw, pitch) = (
            game.player.living.entity.y_rot,
            game.player.living.entity.x_rot,
        );
        // OG random spread, deterministic-ish from
        // time: dir angle, pow2 rand, y rand diff.
        let seed = (time_ms() % 1000) as f64 / 1000.0;
        let mut entity =
            crate::net::minecraft::world::entity::item::item_entity::ItemEntity::thrown_from_hand(
                eye,
                yaw,
                pitch,
                stack,
                (seed * std::f64::consts::TAU, seed, seed - 0.5),
            );
        entity.bob_offs = seed as f32 * std::f32::consts::TAU;
        game.item_entities.push(entity);
    }

    /// G4: apply queued inventory clicks + close
    /// place-back against the player inventory.
    /// Lock order GAME -> MENU (draw-frame order).
    fn execute_inventory_actions() {
        let clicks = menu_mut(|m| m.take_inventory_clicks());
        let creative_clicks = menu_mut(|m| m.take_creative_clicks());
        let close = menu_mut(|m| {
            let c = m.inventory_close_pending;
            m.inventory_close_pending = false;
            c
        });
        if clicks.is_empty() && creative_clicks.is_empty() && !close {
            return;
        }
        let mut game = GAME.lock().unwrap_or_else(|e| e.into_inner());
        let Some(game) = game.as_mut() else { return };
        let mut dropped = Vec::new();
        menu_mut(|m| {
            for (slot, button, input) in clicks {
                let outcome =
                    m.inventory_menu
                        .clicked(&mut game.player.inventory, slot, button, input);
                dropped.extend(outcome.dropped);
            }
            // G5 creative clicks (OG slotClicked).
            if !creative_clicks.is_empty() {
                use crate::net::minecraft::client::gui::screens::inventory::creative_mode_inventory_screen as creative;
                let picker = m.creative_picker();
                let visible = picker.scroll_to(m.creative_scroll);
                for click in creative_clicks {
                    let out = creative::slot_clicked(
                        m.creative_tab,
                        &visible,
                        &mut game.player.inventory,
                        &mut m.inventory_menu,
                        click.slot,
                        click.button,
                        click.input,
                        click.outside,
                    );
                    dropped.extend(out);
                }
            }
            if close {
                for stack in m.inventory_menu.removed() {
                    let mut stack = stack;
                    if !game.player.inventory.add(&mut stack) && !stack.is_empty() {
                        dropped.push(stack);
                    }
                }
            }
        });
        for stack in dropped {
            spawn_drop(game, stack);
        }
    }

    /// G4: Q drop selected / F swap offhand execution.
    fn execute_drop_or_swap(action: &PendingAction) {
        let mut game = GAME.lock().unwrap_or_else(|e| e.into_inner());
        let Some(game) = game.as_mut() else { return };
        match action {
            PendingAction::DropSelected { all } => {
                let selected = game.player.inventory.get_selected_slot();
                let stack = game.player.inventory.get_item(selected);
                if !stack.is_empty() {
                    let mut remaining = stack;
                    let taken = remaining.split(if *all { stack.get_count() } else { 1 });
                    game.player.inventory.set_item(
                        selected,
                        if remaining.is_empty() {
                            crate::net::minecraft::world::item::item_stack::ItemStack::EMPTY
                        } else {
                            remaining
                        },
                    );
                    spawn_drop(game, taken);
                }
            }
            PendingAction::SwapOffhand => {
                let selected = game.player.inventory.get_selected_slot();
                let main = game.player.inventory.get_item(selected);
                let off = game.player.inventory.get_item(40);
                game.player.inventory.set_item(selected, off);
                game.player.inventory.set_item(40, main);
            }
            _ => {}
        }
    }

    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeSurfaceCreated(
        _env: *mut c_void,
        _this: *mut c_void,
    ) {
        let generation = with_state(|s| {
            s.on_surface_created();
            s.surface_generation
        });
        crate::platform::log::install_panic_hook(None);
        crate::log_info!(
            "android.shell",
            "surface created (generation {generation}); GL_VENDOR={} GL_RENDERER={} GL_VERSION={}",
            gl_string(GL_VENDOR),
            gl_string(GL_RENDERER),
            gl_string(GL_VERSION)
        );
    }

    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeSurfaceChanged(
        _env: *mut c_void,
        _this: *mut c_void,
        width: c_int,
        height: c_int,
    ) {
        if with_state(|s| s.on_surface_changed(width, height)) {
            unsafe { glViewport(0, 0, width, height) };
        }
    }

    fn ensure_gui_renderer(generation: u64) {
        let mut gui = GUI_RENDERER.lock().unwrap_or_else(|e| e.into_inner());
        if gui
            .as_ref()
            .map(|g| g.generation() != generation)
            .unwrap_or(false)
        {
            *gui = None;
        }
        if gui.is_none() {
            let assets = GUI_ASSETS.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(assets) = assets.as_ref() {
                match GuiRenderer::upload(assets, generation) {
                    Ok(g) => *gui = Some(g),
                    Err(e) => crate::log_error!("android.c8", "gui upload failed: {e}"),
                }
            }
        }
    }

    fn ensure_world_renderer(generation: u64) {
        let mut renderer = RENDERER.lock().unwrap_or_else(|e| e.into_inner());
        if renderer
            .as_ref()
            .map(|r| r.generation() != generation)
            .unwrap_or(false)
        {
            *renderer = None;
        }
        if renderer.is_none() {
            let prepared = PREPARED.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(prepared) = prepared.as_ref() {
                match WorldRenderer::upload(prepared, generation) {
                    Ok(r) => *renderer = Some(r),
                    Err(e) => crate::log_error!("android.c5", "GPU upload failed: {e}"),
                }
            }
        }
    }

    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeDrawFrame(
        _env: *mut c_void,
        _this: *mut c_void,
    ) -> i64 {
        let frame = with_state(|s| {
            if !s.drawable() {
                return None;
            }
            s.frames_drawn += 1;
            Some((s.width, s.height, s.surface_generation, s.frames_drawn))
        });
        let Some((width, height, generation, frames)) = frame else {
            return -1;
        };
        ensure_gui_renderer(generation);
        let screen = menu_mut(|m| m.screen);
        tick_sound_frame(screen);
        match screen {
            AppScreen::Loading => {
                // G6 download screen: OG menu background +
                // font when extracted assets are cached,
                // procedural dirt fallback + tiny font
                // before the first download completes.
                let gui = GUI_RENDERER.lock().unwrap_or_else(|e| e.into_inner());
                let assets = GUI_ASSETS.lock().unwrap_or_else(|e| e.into_inner());
                if let (Some(gui), Some(assets)) = (gui.as_ref(), assets.as_ref()) {
                    let gui_scale = menu_mut(|m| m.options.gui_scale);
                    download_mut(|state| {
                        gui.draw_download(assets, state, width, height, gui_scale)
                    });
                    return frames as i64;
                }
                drop(gui);
                drop(assets);
                ensure_bootstrap_renderer(generation);
                let bootstrap = BOOTSTRAP_RENDERER.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(bootstrap) = bootstrap.as_ref() {
                    download_mut(|state| bootstrap.draw(state, width, height));
                    return frames as i64;
                }
                unsafe {
                    glViewport(0, 0, width, height);
                    glClearColor(0.23, 0.16, 0.11, 1.0);
                    glClear(GL_COLOR_BUFFER_BIT);
                }
                frames as i64
            }
            AppScreen::Title
            | AppScreen::SelectWorld
            | AppScreen::CreateWorld
            | AppScreen::EditWorld
            | AppScreen::ConfirmDelete
            | AppScreen::Generating => {
                let gui = GUI_RENDERER.lock().unwrap_or_else(|e| e.into_inner());
                let assets = GUI_ASSETS.lock().unwrap_or_else(|e| e.into_inner());
                if let (Some(gui), Some(assets)) = (gui.as_ref(), assets.as_ref()) {
                    let menu = MENU.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(menu) = menu.as_ref() {
                        gen_mut(|gen| gui.draw_menu(menu, assets, width, height, time_ms(), gen));
                        return frames as i64;
                    }
                }
                unsafe {
                    glViewport(0, 0, width, height);
                    glClearColor(SKY_CLEAR.0, SKY_CLEAR.1, SKY_CLEAR.2, SKY_CLEAR.3);
                    glClear(GL_COLOR_BUFFER_BIT);
                }
                frames as i64
            }
            s if s.is_options_screen() && menu_mut(|m| !m.is_paused()) => {
                let gui = GUI_RENDERER.lock().unwrap_or_else(|e| e.into_inner());
                let assets = GUI_ASSETS.lock().unwrap_or_else(|e| e.into_inner());
                if let (Some(gui), Some(assets)) = (gui.as_ref(), assets.as_ref()) {
                    let menu = MENU.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(menu) = menu.as_ref() {
                        gen_mut(|gen| gui.draw_menu(menu, assets, width, height, time_ms(), gen));
                    }
                }
                frames as i64
            }
            AppScreen::InGame
            | AppScreen::Pause
            | AppScreen::Inventory
            | AppScreen::CreativeInventory
            | AppScreen::Options
            | AppScreen::SkinCustomization
            | AppScreen::SoundOptions
            | AppScreen::VideoSettings
            | AppScreen::Controls
            | AppScreen::KeyBinds
            | AppScreen::MouseSettings
            | AppScreen::LanguageSelect
            | AppScreen::FontOptions
            | AppScreen::ChatOptions
            | AppScreen::AccessibilityOptions
            | AppScreen::OnlineOptions
            | AppScreen::ResourcePacks
            | AppScreen::Telemetry
            | AppScreen::Credits
            | AppScreen::WorldOptions
            | AppScreen::Death
            | AppScreen::ConfirmDeathTitle => {
                ensure_world_renderer(generation);
                let mut renderer = RENDERER.lock().unwrap_or_else(|e| e.into_inner());
                let Some(r) = renderer.as_mut() else {
                    return frames as i64;
                };
                let mut prepared = PREPARED.lock().unwrap_or_else(|e| e.into_inner());
                let mut game = GAME.lock().unwrap_or_else(|e| e.into_inner());
                let (Some(prepared), Some(game)) = (prepared.as_mut(), game.as_mut()) else {
                    r.draw(width, height);
                    return frames as i64;
                };
                let (
                    fov,
                    sensitivity,
                    gui_scale_option,
                    gamma,
                    invert_x,
                    invert_y,
                    render_distance,
                    ambient_occlusion,
                    biome_blend_radius,
                    entity_shadows,
                    camera_type,
                    model_parts,
                    cloud_range,
                    bob_view,
                    fov_effect_scale,
                    damage_tilt_strength,
                    particle_status,
                    high_contrast_outline,
                ) = menu_mut(|m| {
                    (
                        m.options.fov,
                        m.options.sensitivity,
                        m.options.gui_scale,
                        m.options.gamma(),
                        m.options.get_bool("invertMouseX"),
                        m.options.get_bool("invertMouseY"),
                        m.options.effective_render_distance(),
                        m.options.ambient_occlusion(),
                        m.options.biome_blend_radius(),
                        m.options.entity_shadows(),
                        m.options.get_camera_type(),
                        m.options.model_parts,
                        m.options.get_int("cloudRange"),
                        m.options.bob_view(),
                        m.options.get_double("fovEffectScale") as f32,
                        m.options.get_double("damageTiltStrength"),
                        // H Particles option (OG
                        // options.particles -> ParticleStatus).
                        match m.options.get("particles") {
                            crate::net::minecraft::client::options::OptValue::Str(v) => {
                                crate::net::minecraft::server::level::particle_status::ParticleStatus::from_option_value(&v)
                            }
                            _ => crate::net::minecraft::server::level::particle_status::ParticleStatus::All,
                        },
                        m.options.get_bool("highContrastBlockOutline"),
                    )
                });
                // G7 live options: stream radius + AO remesh.
                if prepared.world.radius != render_distance {
                    prepared.world.set_stream_radius(render_distance);
                }
                // H biome blend: OG allChanged remesh on
                // biomeBlendRadius change.
                if prepared.compiler.biome_blend_radius() != biome_blend_radius {
                    prepared.compiler.set_biome_blend_radius(biome_blend_radius);
                    let keys: Vec<_> = prepared.world.chunks.chunks.keys().copied().collect();
                    for chunk in keys {
                        for section_y in -4..20 {
                            prepared
                                .world
                                .queue_dirty_section((chunk.x(), section_y, chunk.z()));
                        }
                    }
                }
                if prepared.compiler.ambient_occlusion() != ambient_occlusion {
                    prepared.compiler.set_ambient_occlusion(ambient_occlusion);
                    let keys: Vec<_> = prepared.world.chunks.chunks.keys().copied().collect();
                    for chunk in keys {
                        for section_y in -4..20 {
                            prepared
                                .world
                                .queue_dirty_section((chunk.x(), section_y, chunk.z()));
                        }
                    }
                }
                r.brightness = gamma as f32;
                let scale = gui_scale_factor(width, height, gui_scale_option);
                game.touch.set_size(width as f32, height as f32);
                game.touch.gui_scale = scale;
                game.touch.look_scale = (0.25 + 1.5 * sensitivity as f32).max(0.05);
                let in_game = screen == AppScreen::InGame;
                if in_game {
                    if game.touch.take_camera_toggle() {
                        menu_mut(|m| {
                            m.options.cycle_camera_type();
                        });
                    }
                    if let Some(slot) = game.touch.take_selected_slot() {
                        game.player.inventory.set_selected_slot(slot);
                    }
                    // Budgeted chunk streaming around the
                    // player: near->far loads, time-budgeted
                    // (I2: at least 1, more while under
                    // STREAM_LOAD_BUDGET_MS, cap
                    // STREAM_MAX_LOADS_PER_FRAME) so render
                    // distance 12 actually fills; 4 unloads
                    // farthest-first per frame.
                    {
                        let ppos = game.player.living.entity.position;
                        let player_chunk =
                            crate::net::minecraft::world::level::chunk_pos::ChunkPos::containing(
                                BlockPos::new(
                                    ppos.x.floor() as i32,
                                    ppos.y.floor() as i32,
                                    ppos.z.floor() as i32,
                                ),
                            );
                        let load_deadline = std::time::Instant::now()
                            + std::time::Duration::from_millis(
                                crate::platform::world::STREAM_LOAD_BUDGET_MS,
                            );
                        let mut loads_done = 0usize;
                        loop {
                            match prepared.world.stream_tick(
                                player_chunk,
                                1,
                                crate::platform::world::STREAM_MAX_UNLOADS_PER_FRAME,
                            ) {
                                Ok(report) => {
                                    for chunk in report.unloaded {
                                        r.remove_chunk_sections(chunk.x(), chunk.z());
                                        prepared.meshes.retain(|(k, _)| {
                                            !(k.0 == chunk.x() && k.2 == chunk.z())
                                        });
                                    }
                                    loads_done += report.loaded.len();
                                    if report.loaded.is_empty()
                                        || loads_done
                                            >= crate::platform::world::STREAM_MAX_LOADS_PER_FRAME
                                        || std::time::Instant::now() >= load_deadline
                                    {
                                        break;
                                    }
                                }
                                Err(e) => {
                                    crate::log_error!("android.g7", "chunk stream failed: {e}");
                                    menu_mut(|m| m.status = format!("chunk stream failed: {e}"));
                                    break;
                                }
                            }
                        }
                    }
                    let now_ms = game.start.elapsed().as_millis() as i64;
                    let ticks = game.timer.advance_game_time(now_ms).min(5);
                    let (dyaw, dpitch) = game.touch.take_look_delta();
                    let dyaw = if invert_x { -dyaw } else { dyaw };
                    let dpitch = if invert_y { -dpitch } else { dpitch };
                    let e = &mut game.player.living.entity;
                    let (yaw, pitch) = (e.y_rot + dyaw, e.x_rot + dpitch);
                    e.set_rotation(yaw, pitch);
                    let difficulty = menu_mut(|m| m.world_options_initial.difficulty);
                    for _ in 0..ticks {
                        menu_mut(|m| {
                            m.tick_game();
                        });
                        game.lightmap_extractor.tick();
                        // G7: pause physics/interaction while
                        // the player chunk is still streaming
                        // in (no invisible wall, no fall
                        // through unloaded space).
                        let ppos = game.player.living.entity.position;
                        let player_chunk_loaded = prepared.world.has_chunk(
                            crate::net::minecraft::world::level::chunk_pos::ChunkPos::containing(
                                BlockPos::new(
                                    ppos.x.floor() as i32,
                                    ppos.y.floor() as i32,
                                    ppos.z.floor() as i32,
                                ),
                            ),
                        );
                        if !player_chunk_loaded {
                            continue;
                        }
                        game.player.input = game.touch.client_input();
                        // G9 scheduled fluid ticks.
                        prepared.world.tick_fluids();
                        game.player
                            .tick_with_difficulty(&prepared.world, difficulty);
                        let eye = game.player.entity().get_eye_position();
                        let (yaw, pitch) = (
                            game.player.living.entity.y_rot,
                            game.player.living.entity.x_rot,
                        );
                        let hit = game.game_mode.pick(&prepared.world, eye, yaw, pitch);
                        game.game_mode.set_pick_context(eye, yaw, pitch);
                        let (break_held, place_held) =
                            (game.touch.break_held(), game.touch.place_held());
                        game.game_mode.tick_interaction(
                            &mut prepared.world,
                            &mut game.player,
                            &hit,
                            break_held,
                            place_held,
                        );
                        // I3: block drops spawn as world
                        // ItemEntities (OG popResource);
                        // drain into the entity list that
                        // ticks/merges/picks up below.
                        if !game.game_mode.item_entities.is_empty() {
                            let drops = std::mem::take(&mut game.game_mode.item_entities);
                            game.item_entities.extend(drops);
                        }
                        if game.game_mode.item_used_main {
                            game.game_mode.item_used_main = false;
                            game.hands.item_used(false);
                        }
                        // H particle tick: drain queued events
                        // into the engine (supporting-block
                        // resolution like the G12 fall sound),
                        // then tick live particles.
                        {
                            use crate::net::minecraft::client::particle::particle_engine::ParticleEvent;
                            use crate::net::minecraft::world::entity::entity::CollisionWorld;
                            let camera_pos = eye;
                            let mut events = game.player.take_particle_events();
                            events.extend(game.game_mode.take_particle_events());
                            for event in events {
                                match event {
                                    ParticleEvent::BlockBreak { pos, block_id } => {
                                        game.particle_engine
                                            .add_destroy_block_effect(pos, block_id);
                                    }
                                    ParticleEvent::BreakingHit {
                                        pos,
                                        direction,
                                        block_id,
                                    } => {
                                        game.particle_engine
                                            .add_breaking_particles(pos, direction, block_id);
                                    }
                                    ParticleEvent::Landing {
                                        position,
                                        fall_distance,
                                    } => {
                                        let support = BlockPos::new(
                                            position.x.floor() as i32,
                                            (position.y - 0.2).floor() as i32,
                                            position.z.floor() as i32,
                                        );
                                        let block_id = prepared
                                            .world
                                            .block_state(
                                                support.get_x(),
                                                support.get_y(),
                                                support.get_z(),
                                            )
                                            .get_block_id();
                                        game.particle_engine.add_landing_particles(
                                            particle_status,
                                            camera_pos,
                                            position,
                                            fall_distance,
                                            support,
                                            block_id,
                                        );
                                    }
                                    ParticleEvent::Sprint {
                                        position,
                                        delta_movement,
                                        width,
                                    } => {
                                        // getOnPosLegacy: feet - 0.2.
                                        let on_pos = BlockPos::new(
                                            position.x.floor() as i32,
                                            (position.y - 0.2).floor() as i32,
                                            position.z.floor() as i32,
                                        );
                                        let block_id = prepared
                                            .world
                                            .block_state(
                                                on_pos.get_x(),
                                                on_pos.get_y(),
                                                on_pos.get_z(),
                                            )
                                            .get_block_id();
                                        game.particle_engine.add_sprint_particle(
                                            particle_status,
                                            camera_pos,
                                            position,
                                            delta_movement,
                                            width,
                                            on_pos,
                                            block_id,
                                        );
                                    }
                                    ParticleEvent::Poof { spawns } => {
                                        game.particle_engine.add_poof_particles(
                                            particle_status,
                                            camera_pos,
                                            &spawns,
                                        );
                                    }
                                }
                            }
                            let world = &prepared.world;
                            game.particle_engine
                                .tick(&|x, y, z| world.is_solid(x, y, z));
                        }
                        // G12 sound tick: drain queued game
                        // events, step/swim/splash, underwater
                        // + cave ambient, fluid animateTick.
                        {
                            use crate::net::minecraft::sounds::sound_events;
                            use crate::net::minecraft::sounds::sound_source::SoundSource;
                            use crate::net::minecraft::world::level::block::sounds::block_sound_sets;
                            use crate::net::minecraft::world::level::material::fluid::Fluid;
                            use crate::platform::sound::StepOutcome;
                            let e = &game.player.living.entity;
                            let pos = e.position;
                            let player_pos = (pos.x, pos.y, pos.z);
                            let eye_y = pos.y + e.eye_height as f64;
                            let yaw = e.y_rot;
                            let in_water = e.in_water;
                            let eye_in_water = e.eye_in_water;
                            let swimming = e.swimming;
                            let on_ground = e.on_ground();
                            let delta = e.delta_movement;
                            let prev = game.sound_prev_pos;
                            let horizontal =
                                ((pos.x - prev.x).powi(2) + (pos.z - prev.z).powi(2)).sqrt();
                            let dy = pos.y - prev.y;
                            let crouch_still = game.player.crouching && dy == 0.0;
                            // Supporting block (getOnPos subset:
                            // floor(pos.y - 0.2)).
                            let support_pos = BlockPos::new(
                                pos.x.floor() as i32,
                                (pos.y - 0.2).floor() as i32,
                                pos.z.floor() as i32,
                            );
                            let support_state = prepared.world.block_state(
                                support_pos.get_x(),
                                support_pos.get_y(),
                                support_pos.get_z(),
                            );
                            let support_set = {
                                let name = prepared
                                    .world
                                    .registries
                                    .block
                                    .by_id_value(support_state.get_block_id())
                                    .and_then(|b| b.properties().block_sound_set.clone());
                                block_sound_sets::by_name(name.as_ref().map(|id| id.get_path()))
                            };
                            let fall_set = if support_state.is_air() {
                                None
                            } else {
                                Some(support_set)
                            };
                            let mut events = game.player.take_sound_events();
                            events.extend(game.game_mode.take_sound_events());
                            for fizz_pos in std::mem::take(&mut prepared.world.fizz_events) {
                                events.push(GameSoundEvent::Fizz { pos: fizz_pos });
                            }
                            let was_in_water = game.sound_was_in_water;
                            sound_mut(|engine| {
                                engine.set_listener((pos.x, eye_y, pos.z), yaw);
                                for event in events {
                                    engine.play_game_event(event, player_pos, fall_set);
                                }
                                // Splash on entering water
                                // (Entity.doWaterSplashEffect).
                                if in_water && !was_in_water {
                                    let speed = ((delta.x * delta.x * 0.2
                                        + delta.y * delta.y
                                        + delta.z * delta.z * 0.2)
                                        .sqrt()
                                        * 0.2)
                                        .min(1.0)
                                        as f32;
                                    let event = if speed < 0.25 {
                                        sound_events::PLAYER_SPLASH
                                    } else {
                                        sound_events::PLAYER_SPLASH_HIGH_SPEED
                                    };
                                    let pitch = engine.jitter(1.0, 0.4);
                                    engine.player_sound(event, speed, pitch, player_pos);
                                }
                                // Step / swim tracker.
                                let swim_speed = ((delta.x * delta.x * 0.2
                                    + delta.y * delta.y
                                    + delta.z * delta.z * 0.2)
                                    .sqrt()
                                    * 0.35)
                                    .min(1.0)
                                    as f32;
                                match engine.tick_step_tracker(
                                    horizontal,
                                    support_state.is_air(),
                                    on_ground || crouch_still,
                                    swimming,
                                    in_water,
                                ) {
                                    StepOutcome::Step => {
                                        engine.block_step(support_set, player_pos);
                                    }
                                    StepOutcome::Swim => {
                                        let pitch = engine.jitter(1.0, 0.4);
                                        engine.player_sound(
                                            sound_events::PLAYER_SWIM,
                                            swim_speed,
                                            pitch,
                                            player_pos,
                                        );
                                    }
                                    StepOutcome::SwimStep => {
                                        // Player.playStepSound in
                                        // swimmable liquid: swim
                                        // sound + muffled step.
                                        let pitch = engine.jitter(1.0, 0.4);
                                        engine.player_sound(
                                            sound_events::PLAYER_SWIM,
                                            swim_speed,
                                            pitch,
                                            player_pos,
                                        );
                                        engine.block_step_muffled(support_set, player_pos);
                                    }
                                    StepOutcome::None => {}
                                }
                                engine.tick_underwater(eye_in_water, player_pos);
                                // Cave mood sample (extent 8).
                                let span = 17;
                                let sample = (
                                    (pos.x + engine.next_int(span) as f64 - 8.0).floor() as i32,
                                    (eye_y + engine.next_int(span) as f64 - 8.0).floor() as i32,
                                    (pos.z + engine.next_int(span) as f64 - 8.0).floor() as i32,
                                );
                                let sky = prepared.world.sky_light(sample.0, sample.1, sample.2);
                                let block =
                                    prepared.world.block_light(sample.0, sample.1, sample.2);
                                engine.tick_cave_mood(player_pos, eye_y, sample, sky, block);
                                // Fluid animateTick sampling:
                                // 667 x (r=16, r=32) triangular.
                                let (xt, yt, zt) = (
                                    pos.x.floor() as i32,
                                    pos.y.floor() as i32,
                                    pos.z.floor() as i32,
                                );
                                for _ in 0..667 {
                                    for r in [16, 32] {
                                        let x = xt + engine.next_int(r) - engine.next_int(r);
                                        let y = yt + engine.next_int(r) - engine.next_int(r);
                                        let z = zt + engine.next_int(r) - engine.next_int(r);
                                        let state = prepared.world.block_state(x, y, z);
                                        let fluid = state.get_fluid_state();
                                        if fluid.is(Fluid::Water)
                                            && !fluid.is_source()
                                            && !fluid.is_falling()
                                            && engine.next_int(64) == 0
                                        {
                                            let volume = engine.next_float() * 0.25 + 0.75;
                                            let pitch = engine.next_float() + 0.5;
                                            engine.local_sound(
                                                sound_events::WATER_AMBIENT,
                                                SoundSource::Ambient,
                                                volume,
                                                pitch,
                                                (x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5),
                                            );
                                        } else if fluid.is(Fluid::Lava) {
                                            let above = prepared.world.block_state(x, y + 1, z);
                                            if above.is_air() {
                                                if engine.next_int(100) == 0 {
                                                    let xx = x as f64 + engine.next_float() as f64;
                                                    let zz = z as f64 + engine.next_float() as f64;
                                                    let volume = 0.2 + engine.next_float() * 0.2;
                                                    let pitch = 0.9 + engine.next_float() * 0.15;
                                                    engine.local_sound(
                                                        sound_events::LAVA_POP,
                                                        SoundSource::Ambient,
                                                        volume,
                                                        pitch,
                                                        (xx, y as f64 + 1.0, zz),
                                                    );
                                                }
                                                if engine.next_int(200) == 0 {
                                                    let volume = 0.2 + engine.next_float() * 0.2;
                                                    let pitch = 0.9 + engine.next_float() * 0.15;
                                                    engine.local_sound(
                                                        sound_events::LAVA_AMBIENT,
                                                        SoundSource::Ambient,
                                                        volume,
                                                        pitch,
                                                        (x as f64, y as f64, z as f64),
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                            });
                            game.sound_prev_pos = pos;
                            game.sound_was_in_water = in_water;
                        }
                        // G7 equip-height tick (swap scale
                        // delay 5 at starter attack speed 4).
                        let swap_scale = game.player.living.get_item_swap_scale(1.0, 5.0);
                        game.hands.tick(
                            game.player.inventory.get_selected_item(),
                            game.player.inventory.get_item(40),
                            false,
                            swap_scale,
                        );
                        // G11 Camera.tick: eyeHeight +
                        // fovModifier smoothing toward the
                        // pose eye / field-of-view modifier
                        // (sprint 1.15, flying x1.1; bow/
                        // spyglass unreachable, stated).
                        {
                            let living = &game.player.living;
                            let movement_speed = living
                                .get_speed(crate::net::minecraft::world::entity::player::player::MOVEMENT_SPEED)
                                as f64;
                            let target = crate::net::minecraft::client::player::abstract_client_player::field_of_view_modifier(
                                game.player.abilities.flying,
                                movement_speed,
                                game.player.abilities.get_walking_speed(),
                                camera_type.is_first_person(),
                                fov_effect_scale,
                                None,
                                false,
                            );
                            let eye = living.entity.eye_height;
                            game.camera_anim.tick(eye, target);
                        }
                        let selected = game.player.inventory.get_selected_item();
                        game.hud.tick(
                            if selected.is_empty() {
                                -1
                            } else {
                                selected.get_item_id()
                            },
                            game.player.living.get_health(),
                            game.player.living.damage_cooldown_time,
                            now_ms,
                        );
                        if game.player.living.is_dead_or_dying() {
                            // H death drops scatter into the
                            // world item entities (OG
                            // dropAllDeathLoot addFreshEntity;
                            // XP orbs pending renderer wiring).
                            let drops = game.player.take_pending_death_drops();
                            game.item_entities.extend(drops);
                            let (score, cause) = (game.player.score, game.player.death_message_key);
                            menu_mut(|m| m.on_player_death(score, cause));
                            break;
                        }
                    }
                    // G4 item entities: tick, merge, pickup.
                    for _ in 0..ticks {
                        let mut i = 0;
                        while i < game.item_entities.len() {
                            if !game.item_entities[i].tick(&prepared.world) {
                                game.item_entities.remove(i);
                            } else {
                                i += 1;
                            }
                        }
                        // OG mergeWithNeighbours: only on
                        // merge_due ticks, bbox.inflate
                        // (0.5,0,0.5) search, smaller stack
                        // into larger (either may empty).
                        {
                            use crate::net::minecraft::world::entity::item::item_entity::MergeOutcome;
                            let mut a = 0;
                            while a < game.item_entities.len() {
                                if !game.item_entities[a].merge_due {
                                    a += 1;
                                    continue;
                                }
                                let mut self_removed = false;
                                let mut b = 0;
                                while b < game.item_entities.len() {
                                    if b == a
                                        || !game.item_entities[a]
                                            .in_merge_range(&game.item_entities[b])
                                    {
                                        b += 1;
                                        continue;
                                    }
                                    let outcome = if a < b {
                                        let (left, right) = game.item_entities.split_at_mut(b);
                                        left[a].try_to_merge(&mut right[0])
                                    } else {
                                        let (left, right) = game.item_entities.split_at_mut(a);
                                        right[0].try_to_merge(&mut left[b])
                                    };
                                    match outcome {
                                        MergeOutcome::OtherRemoved => {
                                            game.item_entities.remove(b);
                                            if b < a {
                                                a -= 1;
                                            }
                                        }
                                        MergeOutcome::SelfRemoved => {
                                            self_removed = true;
                                            break;
                                        }
                                        MergeOutcome::None => b += 1,
                                    }
                                }
                                if self_removed {
                                    game.item_entities.remove(a);
                                } else {
                                    a += 1;
                                }
                            }
                        }
                        // OG Player.aiStep pickup area:
                        // playerBox.inflate(1,0.5,1), bbox
                        // intersect; no magnet motion.
                        let player_box = game.player.living.entity.get_bounding_box();
                        let mut i = 0;
                        while i < game.item_entities.len() {
                            let epos = game.item_entities[i].position;
                            let near = game.item_entities[i].in_player_pickup_area(player_box);
                            if near {
                                let before = game.item_entities[i].get_item().get_count();
                                game.item_entities[i].player_touch(&mut game.player.inventory);
                                let picked = game.item_entities[i].get_item().get_count() < before;
                                if picked {
                                    // G12 take-item packet sound.
                                    let p = game.player.living.entity.position;
                                    sound_mut(|engine| {
                                        engine.play_game_event(
                                            GameSoundEvent::ItemPickup {
                                                pos: (epos.x, epos.y, epos.z),
                                            },
                                            (p.x, p.y, p.z),
                                            None,
                                        )
                                    });
                                }
                                if game.item_entities[i].removed {
                                    game.item_entities.remove(i);
                                    continue;
                                }
                            }
                            i += 1;
                        }
                    }
                    menu_mut(|m| {
                        m.maybe_queue_autosave();
                    });
                    if !prepared.world.dirty_sections.is_empty() {
                        // Mesh budget: nearest chunk first,
                        // then section height nearest the
                        // player (I2 priority — surface/water
                        // before deep underground), rest stays
                        // queued. I4: prioritize only the 16
                        // sections this frame can drain instead
                        // of full-sorting the whole queue.
                        let ppos = game.player.living.entity.position;
                        let player_chunk =
                            crate::net::minecraft::world::level::chunk_pos::ChunkPos::containing(
                                BlockPos::new(
                                    ppos.x.floor() as i32,
                                    ppos.y.floor() as i32,
                                    ppos.z.floor() as i32,
                                ),
                            );
                        prepared.world.prioritize_dirty_sections(
                            player_chunk,
                            (ppos.y.floor() as i32).div_euclid(16),
                            16,
                        );
                        // Perf (stream D): time-budgeted mesh
                        // drain — at least one section, then
                        // keep going while under ~4ms (cap 16),
                        // instead of a fixed count that either
                        // stalls on dense sections or wastes
                        // the frame on empty ones. Nearest
                        // first (sort above). Meshes are moved
                        // into storage, not cloned.
                        let mesh_deadline = std::time::Instant::now()
                            + std::time::Duration::from_millis(
                                crate::platform::world::STREAM_MESH_BUDGET_MS,
                            );
                        let candidates: Vec<(i32, i32, i32)> = prepared
                            .world
                            .dirty_sections
                            .iter()
                            .take(16)
                            .copied()
                            .collect();
                        let mut remeshed = Vec::new();
                        for key in candidates {
                            if !remeshed.is_empty() && std::time::Instant::now() >= mesh_deadline {
                                break;
                            }
                            let mesh = prepared.compiler.compile_section(
                                &prepared.world,
                                key.0,
                                key.1,
                                key.2,
                            );
                            remeshed.push((key, mesh));
                        }
                        prepared.world.drain_dirty_front(remeshed.len());
                        for (key, mesh) in remeshed {
                            r.replace_section(key, &mesh);
                            if let Some(slot) = prepared.meshes.iter_mut().find(|(k, _)| *k == key)
                            {
                                slot.1 = mesh;
                            } else if !mesh.quads.is_empty() {
                                prepared.meshes.push((key, mesh));
                            }
                        }
                    }
                } else {
                    // Paused/dead: discard accumulated time/look
                    // so resume does not jump (pause semantics).
                    // DeathScreen is not a pause screen in OG;
                    // its delay ticker still advances per tick.
                    let now_ms = game.start.elapsed().as_millis() as i64;
                    let ticks = game.timer.advance_game_time(now_ms).min(5);
                    if matches!(screen, AppScreen::Death | AppScreen::ConfirmDeathTitle) {
                        for _ in 0..ticks {
                            menu_mut(|m| m.tick_death());
                            // G11 death animation behind the
                            // DeathScreen (OG world keeps
                            // ticking; ours stays frozen
                            // except deathTime/hurt decay +
                            // camera smoothing, stated).
                            // H: tick_death queues the
                            // deathTime-20 POOF burst; drain
                            // + tick particles so it plays
                            // behind the DeathScreen.
                            game.player.tick_death();
                            {
                                use crate::net::minecraft::client::particle::particle_engine::ParticleEvent;
                                use crate::net::minecraft::world::entity::entity::CollisionWorld;
                                let camera_pos = game.player.living.entity.get_eye_position();
                                for event in game.player.take_particle_events() {
                                    if let ParticleEvent::Poof { spawns } = event {
                                        game.particle_engine.add_poof_particles(
                                            particle_status,
                                            camera_pos,
                                            &spawns,
                                        );
                                    }
                                }
                                let world = &prepared.world;
                                game.particle_engine
                                    .tick(&|x, y, z| world.is_solid(x, y, z));
                            }
                            if game.player.living.hurt_time > 0 {
                                game.player.living.hurt_time -= 1;
                            }
                            let eye = game.player.living.entity.eye_height;
                            game.camera_anim.tick(eye, 1.0);
                        }
                    }
                    game.touch.take_look_delta();
                }
                let partial = game.timer.get_game_time_delta_partial_tick(false);
                // G11 smoothed eye height (sneak/swim glide).
                let eye = game.player.interpolated_eye_with_height(
                    partial,
                    game.camera_anim.interpolated_eye_height(partial),
                );
                let eye_pos = [eye.x as f32, eye.y as f32, eye.z as f32];
                let (yaw, pitch) = (
                    game.player.living.entity.y_rot,
                    game.player.living.entity.x_rot,
                );
                // G7 camera: first person eye, third person
                // detached with collision-shortened zoom.
                let zoom = crate::net::minecraft::client::camera::Camera::max_zoom(
                    eye_pos,
                    yaw,
                    pitch,
                    camera_type,
                    crate::net::minecraft::client::camera::DETACHED_DISTANCE,
                    &|x, y, z| {
                        use crate::net::minecraft::world::entity::entity::CollisionWorld;
                        prepared.world.is_solid(x, y, z)
                    },
                );
                // G11 calculateFov (sprint/fly modifier,
                // death zoom, water/lava narrowing) +
                // GameRenderer bob stack (bobHurt then
                // bobView when options.bobView).
                let living_ref = &game.player.living;
                let death_time_opt = if living_ref.is_dead_or_dying() {
                    Some(living_ref.death_time)
                } else {
                    None
                };
                let in_fluid_fog = living_ref.entity.eye_in_water || living_ref.entity.eye_in_lava;
                let frame_fov = game.camera_anim.calculate_fov(
                    partial,
                    fov,
                    fov_effect_scale,
                    death_time_opt,
                    in_fluid_fog,
                );
                let bob = crate::net::minecraft::client::renderer::game_renderer::bob_matrix(
                    bob_view,
                    game.player
                        .avatar_state
                        .get_backwards_interpolated_walk_distance(partial),
                    game.player.avatar_state.get_interpolated_bob(partial),
                    living_ref.is_dead_or_dying(),
                    living_ref.death_time as f32 + partial,
                    living_ref.hurt_time as f32 - partial,
                    living_ref.hurt_duration,
                    living_ref.get_hurt_dir(),
                    damage_tilt_strength,
                );
                r.camera = crate::net::minecraft::client::camera::Camera::detached(
                    eye_pos,
                    yaw,
                    pitch,
                    frame_fov,
                    camera_type,
                    zoom,
                );
                r.camera.bob = bob;
                // G7 day/fog/lightmap state for this frame.
                let game_time = menu_mut(|m| m.game_ticks) as i64;
                let day = prepared.day_cycle.state_at(game_time);
                let mut fog_renderer =
                    crate::net::minecraft::client::renderer::fog::fog_renderer::FogRenderer::new();
                // G8: camera-biome sky/fog attribute colours
                // (dimension defaults when no override).
                {
                    let biome_id = prepared.world.biome_at(
                        r.camera.pos[0].floor() as i32,
                        r.camera.pos[1].floor() as i32,
                        r.camera.pos[2].floor() as i32,
                    );
                    if let Some(biome) = prepared.world.biomes().get(biome_id as usize) {
                        let to_rgb = |argb: i32| {
                            [
                                ((argb >> 16) & 0xFF) as f32 / 255.0,
                                ((argb >> 8) & 0xFF) as f32 / 255.0,
                                (argb & 0xFF) as f32 / 255.0,
                            ]
                        };
                        if let Some(sky) = biome.sky_color {
                            fog_renderer.atmospheric.sky_base = to_rgb(sky);
                        }
                        if let Some(fog) = biome.fog_color {
                            fog_renderer.atmospheric.fog_base = to_rgb(fog);
                        }
                    }
                }
                r.fog = fog_renderer.compute_fog(
                    render_distance,
                    cloud_range,
                    &day,
                    r.camera.forward(),
                );
                r.sky_color = fog_renderer.atmospheric.sky_color(&day);
                // G9 water fog when the eye is in water.
                if game.player.living.entity.eye_in_water {
                    use crate::net::minecraft::client::renderer::fog::environment::water_fog_environment::WaterFogEnvironment;
                    let mut water_fog = WaterFogEnvironment::default();
                    let biome_id = prepared.world.biome_at(
                        r.camera.pos[0].floor() as i32,
                        r.camera.pos[1].floor() as i32,
                        r.camera.pos[2].floor() as i32,
                    );
                    if let Some(biome) = prepared.world.biomes().get(biome_id as usize) {
                        if let Some(argb) = biome.water_fog_color {
                            water_fog.base_color = [
                                ((argb >> 16) & 0xFF) as f32 / 255.0,
                                ((argb >> 8) & 0xFF) as f32 / 255.0,
                                (argb & 0xFF) as f32 / 255.0,
                            ];
                        }
                        if let Some(mult) = biome.water_fog_end_multiplier {
                            water_fog.end_multiplier = mult as f32;
                        }
                    }
                    water_fog.setup_fog(&mut r.fog, game.player.get_water_vision());
                    r.sky_color = water_fog.base_color;
                }
                // G10 lava fog when the eye is in lava
                // (LavaFogEnvironment #991900, 0.25..1.0;
                // spectator -8..renderDistance*0.5).
                if game.player.living.entity.eye_in_lava {
                    use crate::net::minecraft::client::renderer::fog::environment::lava_fog_environment::LavaFogEnvironment;
                    let lava_fog = LavaFogEnvironment;
                    let spectator = game.player.game_type
                        == crate::net::minecraft::world::level::game_type::GameType::Spectator;
                    lava_fog.setup_fog(&mut r.fog, spectator, render_distance as f32 * 16.0);
                    r.sky_color =
                        crate::net::minecraft::client::renderer::fog::environment::lava_fog_environment::LAVA_FOG_COLOR;
                }
                r.tick_animation(game_time);
                // OG depthFar subset: max(renderBlocks*4,
                // cloudRange*16), floored so sky geometry
                // (scaled distance 80) stays inside far.
                r.far_plane = ((render_distance as f32 * 16.0 * 4.0)
                    .max(cloud_range as f32 * 16.0))
                .max(256.0);
                game.lightmap_extractor
                    .extract(&mut game.lightmap_state, &day, gamma as f32);
                r.lightmap = game.lightmap_state;
                // I2: celestial sky drawn inside r.draw in
                // OG order (disc, sunrise, sun/moon/stars,
                // occluder, terrain).
                r.sky_quads = crate::net::minecraft::client::renderer::sky_renderer::sky_quads(
                    r.camera.pos,
                    &day,
                    game_time,
                );
                r.draw(width, height);
                // G9 underwater overlay (ScreenEffectRenderer
                // .submitWater): fullscreen quad, uv repeat 4,
                // offsets -yaw/64, pitch/64, alpha 0.1 grey.
                if in_game && game.player.living.entity.eye_in_water {
                    use crate::platform::render_math::{DynamicQuad, DynamicVertex};
                    let yaw = game.player.living.entity.y_rot;
                    let pitch = game.player.living.entity.x_rot;
                    let u0 = -yaw / 64.0;
                    let v0 = pitch / 64.0;
                    let grey = 0.6f32;
                    let color = [grey, grey, grey, 0.1];
                    let mk = |x: f32, y: f32, u: f32, v: f32| {
                        DynamicVertex::new([x, y, 0.0], [u, v], color, [1.0, 1.0])
                    };
                    let mut quad = DynamicQuad::new(
                        "misc/underwater",
                        [
                            mk(-1.0, -1.0, u0, v0 + 4.0),
                            mk(1.0, -1.0, u0 + 4.0, v0 + 4.0),
                            mk(1.0, 1.0, u0 + 4.0, v0),
                            mk(-1.0, 1.0, u0, v0),
                        ],
                    );
                    quad.blend = true;
                    quad.depth_test = false;
                    quad.depth_write = false;
                    quad.cull = false;
                    quad.apply_fog = false;
                    quad.apply_lightmap = false;
                    let identity: [f32; 16] = [
                        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
                        1.0,
                    ];
                    r.draw_dynamic(width, height, &[quad], identity, false);
                }
                // G10 fire overlay (ScreenEffectRenderer
                // .submitFire): two fire_1 quads offset
                // (+-0.24, -0.3), size 1, colour alpha
                // 0xE5 white, in identity NDC (the OG
                // rotateY(-+pi/18) pose tilt is stated
                // simplified to flat quads).
                if in_game && game.player.living.entity.is_on_fire() {
                    use crate::platform::render_math::{DynamicQuad, DynamicVertex};
                    let color = [1.0f32, 1.0, 1.0, 0xE5 as f32 / 255.0];
                    let mk = |x: f32, y: f32, u: f32, v: f32| {
                        DynamicVertex::new([x, y, 0.0], [u, v], color, [1.0, 1.0])
                    };
                    let mut quads = Vec::new();
                    for cx in [0.24f32, -0.24] {
                        let mut quad = DynamicQuad::new(
                            "block/fire_1",
                            [
                                mk(cx - 0.5, -0.8, 1.0, 1.0),
                                mk(cx + 0.5, -0.8, 0.0, 1.0),
                                mk(cx + 0.5, 0.2, 0.0, 0.0),
                                mk(cx - 0.5, 0.2, 1.0, 0.0),
                            ],
                        );
                        quad.blend = true;
                        quad.depth_test = false;
                        quad.depth_write = false;
                        quad.cull = false;
                        quad.apply_fog = false;
                        quad.apply_lightmap = false;
                        quads.push(quad);
                    }
                    let identity: [f32; 16] = [
                        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
                        1.0,
                    ];
                    r.draw_dynamic(width, height, &quads, identity, false);
                }
                if in_game {
                    let aspect = width as f32 / height.max(1) as f32;
                    let vp = r.camera.view_projection(aspect, 0.05, r.far_plane);
                    // Interpolated player position/rotations.
                    let e = &game.player.living.entity;
                    let t = partial as f64;
                    let player_pos = [
                        (e.position_o.x + (e.position.x - e.position_o.x) * t) as f32,
                        (e.position_o.y + (e.position.y - e.position_o.y) * t) as f32,
                        (e.position_o.z + (e.position.z - e.position_o.z) * t) as f32,
                    ];
                    let living = &game.player.living;
                    let lerp_deg = |old: f32, current: f32| old + (current - old) * partial;
                    let body_rot = lerp_deg(living.y_body_rot_o, living.y_body_rot);
                    let head_rot = lerp_deg(living.y_head_rot_o, living.y_head_rot);
                    let light = player_light(prepared, player_pos);
                    // H terrain particles (billboard quads,
                    // world pass before hand/HUD).
                    {
                        let world = &prepared.world;
                        let quads = game.particle_engine.extract_quads(
                            partial,
                            r.camera.right(),
                            r.camera.up(),
                            &|pos| {
                                crate::platform::render_math::light_coords(
                                    world.block_light(pos.get_x(), pos.get_y(), pos.get_z()),
                                    world.sky_light(pos.get_x(), pos.get_y(), pos.get_z()),
                                )
                            },
                        );
                        r.draw_dynamic_atlas(width, height, &quads, vp, false);
                    }
                    // G7 shadow blob (entityShadows option).
                    // H: OG LevelExtractor extracts the
                    // camera entity (model + shadow) only
                    // when detached or sleeping, so no blob
                    // shadow in first person looking down.
                    if entity_shadows
                        && crate::net::minecraft::client::renderer::level_renderer::camera_entity_extracted(
                            true,
                            !camera_type.is_first_person(),
                            false,
                        )
                    {
                        let adapter = ShadowAdapter {
                            prepared,
                            sky_darken: day.sky_darken,
                        };
                        let shadow = crate::net::minecraft::client::renderer::feature::shadow_feature_renderer::shadow_quads(
                            &adapter,
                            player_pos,
                            r.camera.pos,
                            0.5,
                            1.0,
                        );
                        r.draw_dynamic(width, height, &shadow, vp, false);
                    }
                    if camera_type.is_first_person() {
                        // G7 first-person hand: separate 70
                        // degree projection, depth cleared.
                        // Hand space forward is -Z (yaw 180).
                        let hand_camera = crate::net::minecraft::client::camera::Camera::new(
                            [0.0, 0.0, 0.0],
                            180.0,
                            0.0,
                        );
                        let mut hand_camera = hand_camera;
                        // G11 hudFov: 70 with death/fluid
                        // modify; hand bobs with the world
                        // (renderItemInHand bobHurt/bobView).
                        hand_camera.fov_deg = game.camera_anim.calculate_hud_fov(
                            partial,
                            fov_effect_scale,
                            if living.is_dead_or_dying() {
                                Some(living.death_time)
                            } else {
                                None
                            },
                            living.entity.eye_in_water || living.entity.eye_in_lava,
                        );
                        hand_camera.bob = bob;
                        let hand_vp = hand_camera.view_projection(aspect, 0.05, r.far_plane);
                        let main_stack = game.hands.main_hand_item;
                        let off_stack = game.hands.off_hand_item;
                        let state = crate::net::minecraft::client::renderer::first_person_hands_and_items_renderer::HandRenderState {
                            attack: living.get_swing_animation(partial),
                            attack_off_hand: living.swing_left_hand,
                            view_x_rot: pitch,
                            view_y_rot: yaw,
                            x_bob: game.player.x_bob_o
                                + (game.player.x_bob - game.player.x_bob_o) * partial,
                            y_bob: game.player.y_bob_o
                                + (game.player.y_bob - game.player.y_bob_o) * partial,
                            main_inverse_height: game.hands.main_inverse_arm_height(partial),
                            off_inverse_height: game.hands.off_inverse_arm_height(partial),
                            main_empty: main_stack.is_empty(),
                            off_empty: off_stack.is_empty(),
                            // model_parts order: cape, jacket,
                            // left sleeve, right sleeve, ...
                            show_sleeves: [model_parts[2], model_parts[3]],
                        };
                        let mut arm_quads = Vec::new();
                        let skin_texture = game.avatar.skin_texture();
                        crate::net::minecraft::client::renderer::first_person_hands_and_items_renderer::empty_arm_quads(
                            &mut game.avatar.model,
                            &state,
                            skin_texture,
                            light,
                            &mut arm_quads,
                        );
                        r.draw_dynamic(width, height, &arm_quads, hand_vp, true);
                        let mut item_quads = Vec::new();
                        if !main_stack.is_empty() {
                            let pose = crate::net::minecraft::client::renderer::first_person_hands_and_items_renderer::held_item_pose(&state, false);
                            item_quads.extend(held_item_quads(
                                prepared,
                                main_stack,
                                "firstperson_righthand",
                                false,
                                pose,
                                light,
                            ));
                        }
                        if !off_stack.is_empty() {
                            let pose = crate::net::minecraft::client::renderer::first_person_hands_and_items_renderer::held_item_pose(&state, true);
                            item_quads.extend(held_item_quads(
                                prepared,
                                off_stack,
                                "firstperson_lefthand",
                                true,
                                pose,
                                light,
                            ));
                        }
                        // Depth already cleared by arm pass;
                        // clear again only if no arm drawn.
                        r.draw_dynamic_atlas(
                            width,
                            height,
                            &item_quads,
                            hand_vp,
                            arm_quads.is_empty(),
                        );
                    } else {
                        // G7 third-person player model + held
                        // items in hand.
                        let main_stack = game.player.inventory.get_selected_item();
                        let off_stack = game.player.inventory.get_item(40);
                        let avatar_state = crate::net::minecraft::client::renderer::entity::player::avatar_renderer::AvatarRenderState {
                            position: player_pos,
                            body_rot_deg: body_rot,
                            head_yaw_deg: crate::net::minecraft::world::entity::living_entity::wrap_degrees(
                                head_rot - body_rot,
                            ),
                            head_pitch_deg: pitch,
                            walk_pos: living.walk_animation.position_partial(partial),
                            walk_speed: living.walk_animation.speed_partial(partial),
                            crouching: game.player.crouching,
                            age_in_ticks: e.tick_count as f32 + partial,
                            swing_animation: living.get_swing_animation(partial),
                            swing_left_arm: living.swing_left_hand,
                            main_hand_empty: main_stack.is_empty(),
                            off_hand_empty: off_stack.is_empty(),
                            spectator: game.player.game_type
                                == crate::net::minecraft::world::level::game_type::GameType::Spectator,
                            model_parts,
                            swim_amount: living.get_swim_amount(partial),
                            in_water: living.entity.in_water,
                            visually_swimming: living.entity.is_visually_swimming(),
                            death_time: if living.death_time > 0 {
                                living.death_time as f32 + partial
                            } else {
                                0.0
                            },
                            has_red_overlay:
                                crate::net::minecraft::client::renderer::entity::living_entity_renderer::has_red_overlay(
                                    living.hurt_time,
                                    living.death_time,
                                ),
                        };
                        let mut quads = Vec::new();
                        let entity_pose =
                            game.avatar.render_quads(&avatar_state, light, &mut quads);
                        r.draw_dynamic(width, height, &quads, vp, false);
                        let mut item_quads = Vec::new();
                        if !main_stack.is_empty() {
                            let pose = crate::net::minecraft::client::renderer::entity::layers::item_in_hand_layer::item_in_hand_pose(
                                &mut game.avatar.model,
                                &entity_pose,
                                false,
                            );
                            item_quads.extend(held_item_quads(
                                prepared,
                                main_stack,
                                "thirdperson_righthand",
                                false,
                                pose,
                                light,
                            ));
                        }
                        if !off_stack.is_empty() {
                            let pose = crate::net::minecraft::client::renderer::entity::layers::item_in_hand_layer::item_in_hand_pose(
                                &mut game.avatar.model,
                                &entity_pose,
                                true,
                            );
                            item_quads.extend(held_item_quads(
                                prepared,
                                off_stack,
                                "thirdperson_lefthand",
                                true,
                                pose,
                                light,
                            ));
                        }
                        r.draw_dynamic_atlas(width, height, &item_quads, vp, false);
                    }
                    let pick_eye = game.player.entity().get_eye_position();
                    let hit = game.game_mode.pick(
                        &prepared.world,
                        pick_eye,
                        game.player.living.entity.y_rot,
                        game.player.living.entity.x_rot,
                    );
                    if !hit.is_miss() {
                        let pos = hit.get_block_pos();
                        let state =
                            prepared
                                .world
                                .block_state(pos.get_x(), pos.get_y(), pos.get_z());
                        if !state.is_air() {
                            r.draw_target(
                                width,
                                height,
                                (pos.get_x(), pos.get_y(), pos.get_z()),
                                state.outline_boxes(),
                                high_contrast_outline,
                                game.game_mode.destroy_stage(),
                                light,
                            );
                        }
                    }
                    let falling_lights: Vec<[f32; 2]> = game
                        .game_mode
                        .falling_entities
                        .iter()
                        .map(|e| {
                            entity_light(
                                prepared,
                                [
                                    e.position.x as f32,
                                    e.position.y as f32,
                                    e.position.z as f32,
                                ],
                            )
                        })
                        .collect();
                    r.draw_falling(
                        width,
                        height,
                        &game.game_mode.falling_entities,
                        &falling_lights,
                    );
                    let item_lights: Vec<[f32; 2]> = game
                        .item_entities
                        .iter()
                        .map(|e| {
                            entity_light(
                                prepared,
                                [
                                    e.position.x as f32,
                                    e.position.y as f32,
                                    e.position.z as f32,
                                ],
                            )
                        })
                        .collect();
                    r.draw_items(width, height, &game.item_entities, &item_lights);
                    // World icon capture: first pause frame,
                    // world drawn, before touch/GUI overlay
                    // (save & quit then shows a real icon).
                    if screen == AppScreen::Pause {
                        let mut captured = ICON_CAPTURED_FOR_PAUSE
                            .lock()
                            .unwrap_or_else(|e| e.into_inner());
                        if !*captured {
                            *captured = true;
                            let dir = ACTIVE_WORLD
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .as_ref()
                                .map(|a| a.dir.clone());
                            if let Some(dir) = dir {
                                if let Err(e) = capture_world_icon(width, height, &dir) {
                                    crate::log_warn!(
                                        "android.gui",
                                        "world icon capture failed: {e}"
                                    );
                                }
                            }
                        }
                    } else if in_game {
                        *ICON_CAPTURED_FOR_PAUSE
                            .lock()
                            .unwrap_or_else(|e| e.into_inner()) = false;
                    }
                    r.draw_overlay(width, height, &game.touch, &game.player.inventory);
                }
                // GUI overlay: HUD in game, pause/options menu
                // over the frozen world.
                let gui = GUI_RENDERER.lock().unwrap_or_else(|e| e.into_inner());
                let assets = GUI_ASSETS.lock().unwrap_or_else(|e| e.into_inner());
                if let (Some(gui), Some(assets)) = (gui.as_ref(), assets.as_ref()) {
                    if in_game {
                        let selected = game.player.inventory.get_selected_item();
                        let name = if selected.is_empty() {
                            None
                        } else {
                            // block.minecraft.<name> lang key via
                            // registry name lookup by item id.
                            prepared
                                .world
                                .registries
                                .item
                                .get_key_by_id(selected.get_item_id())
                                .map(|id| {
                                    assets.text(&format!("block.minecraft.{}", id.get_path()))
                                })
                        };
                        gui.draw_hud(
                            assets,
                            width,
                            height,
                            gui_scale_option,
                            &game.player,
                            &game.hud,
                            name.as_deref(),
                        );
                        gui.draw_touch_labels(
                            assets,
                            width,
                            height,
                            &game.touch,
                            game.player.abilities.flying,
                        );
                    } else if screen == AppScreen::CreativeInventory {
                        let menu = MENU.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(menu) = menu.as_ref() {
                            let registries = prepared.world.registries.clone();
                            let (avatar, player) = (&mut game.avatar, &game.player);
                            gui.draw_creative(
                                menu,
                                assets,
                                width,
                                height,
                                &player.inventory,
                                &|item_id| {
                                    registries.item.get_key_by_id(item_id).map(|id| {
                                        assets.text(&format!("block.minecraft.{}", id.get_path()))
                                    })
                                },
                                avatar,
                                player,
                                model_parts,
                            );
                        }
                    } else if screen == AppScreen::Inventory {
                        let menu = MENU.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(menu) = menu.as_ref() {
                            let registries = prepared.world.registries.clone();
                            let (avatar, player) = (&mut game.avatar, &game.player);
                            gui.draw_inventory(
                                menu,
                                assets,
                                width,
                                height,
                                &player.inventory,
                                &|item_id| {
                                    registries.item.get_key_by_id(item_id).map(|id| {
                                        assets.text(&format!("block.minecraft.{}", id.get_path()))
                                    })
                                },
                                avatar,
                                player,
                                model_parts,
                            );
                        }
                    } else if matches!(screen, AppScreen::Death | AppScreen::ConfirmDeathTitle) {
                        let menu = MENU.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(menu) = menu.as_ref() {
                            gui.draw_death_overlay(menu, assets, width, height);
                        }
                    } else {
                        let menu = MENU.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(menu) = menu.as_ref() {
                            gui.draw_pause_overlay(menu, assets, width, height);
                        }
                    }
                }
                frames as i64
            }
        }
    }

    unsafe fn jni_string(env: *mut c_void, value: *mut c_void) -> String {
        if env.is_null() || value.is_null() {
            return String::new();
        }
        let table = *(env as *const *const *const c_void);
        type GetChars = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut u8) -> *const c_char;
        type ReleaseChars = unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char);
        let get: GetChars = std::mem::transmute(*table.add(169));
        let release: ReleaseChars = std::mem::transmute(*table.add(170));
        let chars = get(env, value, std::ptr::null_mut());
        if chars.is_null() {
            return String::new();
        }
        let text = CStr::from_ptr(chars).to_string_lossy().into_owned();
        release(env, value, chars);
        text
    }

    unsafe fn jni_new_string(env: *mut c_void, text: &str) -> *mut c_void {
        if env.is_null() {
            return std::ptr::null_mut();
        }
        let table = *(env as *const *const *const c_void);
        type NewString = unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void;
        let new_string: NewString = std::mem::transmute(*table.add(167));
        let ctext = CString::new(text).unwrap_or_else(|_| CString::new("ERROR: status").unwrap());
        new_string(env, ctext.as_ptr())
    }

    /// nativeBootstrapCache(cacheDir): G6 early cached-
    /// assets probe. If a previous launch already
    /// extracted OG data, load GUI assets now so the
    /// download screen uses OG menu_background + font
    /// while Java re-verifies manifest/JAR. First launch
    /// (nothing cached) keeps the procedural fallback
    /// and says so in the log. Returns a status string.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeBootstrapCache(
        env: *mut c_void,
        _this: *mut c_void,
        cache_dir: *mut c_void,
    ) -> *mut c_void {
        let cache_dir = unsafe { jni_string(env, cache_dir) };
        // G12: cached sounds.json loads early so menu
        // music/clicks work before re-verification ends.
        let sound_note = load_sounds(Path::new(&cache_dir));
        download_mut(|d| d.log(time_ms(), LineKind::Info, sound_note));
        let data_root = Path::new(&cache_dir).join("client-data");
        let marker = data_root.join(".mcrust-client-sha1");
        let text = if marker.exists() {
            let panorama = Path::new(&cache_dir)
                .join("panorama")
                .join("panorama_0.png");
            match load_gui_assets(
                &data_root,
                if panorama.exists() {
                    Some(panorama.as_path())
                } else {
                    None
                },
            ) {
                Ok(assets) => {
                    *GUI_ASSETS.lock().unwrap_or_else(|e| e.into_inner()) = Some(assets);
                    *GUI_RENDERER.lock().unwrap_or_else(|e| e.into_inner()) = None;
                    download_mut(|d| {
                        d.log(
                            time_ms(),
                            LineKind::Ok,
                            "cached OG assets found - menu background + font loaded",
                        )
                    });
                    "cached OG assets loaded".to_string()
                }
                Err(e) => {
                    download_mut(|d| {
                        d.log(
                            time_ms(),
                            LineKind::Warn,
                            format!(
                                "cached assets unusable ({e}); procedural fallback until re-extract"
                            ),
                        )
                    });
                    format!("cached assets unusable: {e}")
                }
            }
        } else {
            download_mut(|d| {
                d.log(
                    time_ms(),
                    LineKind::Info,
                    "first launch: no OG assets on device yet (procedural dirt fallback)",
                )
            });
            "no cached assets (first launch)".to_string()
        };
        unsafe { jni_new_string(env, &text) }
    }

    /// nativeDownloadEvent(kind, text, done, total): G6
    /// real downloader events from Java. Kinds: begin,
    /// log, ok, warn, bytes, fail, done, and
    /// phase:<manifest|metadata|jar|verify|panorama|
    /// extract|loading>. Unknown kinds are logged as-is
    /// rather than dropped silently.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeDownloadEvent(
        env: *mut c_void,
        _this: *mut c_void,
        kind: *mut c_void,
        text: *mut c_void,
        done: i64,
        total: i64,
    ) {
        let (kind, text) = unsafe { (jni_string(env, kind), jni_string(env, text)) };
        let now = time_ms();
        download_mut(|d| match kind.as_str() {
            "begin" => {
                d.begin_attempt(now);
                if !text.is_empty() {
                    d.log(now, LineKind::Info, text);
                }
            }
            "log" => d.log(now, LineKind::Info, text),
            "ok" => d.log(now, LineKind::Ok, text),
            "warn" => d.log(now, LineKind::Warn, text),
            "bytes" => d.progress_bytes(now, done.max(0) as u64, total.max(0) as u64),
            "fail" => d.fail(now, text),
            "done" => d.finish(now, text),
            other => {
                if let Some(name) = other.strip_prefix("phase:") {
                    let phase = match name {
                        "manifest" => Phase::Manifest,
                        "metadata" => Phase::Metadata,
                        "jar" => Phase::JarDownload,
                        "verify" => Phase::JarVerify,
                        "panorama" => Phase::Panorama,
                        "sounds" => Phase::Sounds,
                        "extract" => Phase::Extract,
                        "loading" => Phase::Loading,
                        _ => Phase::Idle,
                    };
                    d.set_phase(now, phase, text);
                } else {
                    d.log(
                        now,
                        LineKind::Warn,
                        format!("unknown event {other}: {text}"),
                    );
                }
            }
        });
    }

    /// nativePrepare: verify/extract OG data + load GUI
    /// assets -> title screen. No world is generated yet.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativePrepare(
        env: *mut c_void,
        _this: *mut c_void,
        cache_dir: *mut c_void,
        jar_path: *mut c_void,
        jar_sha1: *mut c_void,
        jar_size: i64,
    ) -> *mut c_void {
        let (cache_dir, jar_path, jar_sha1) = unsafe {
            (
                jni_string(env, cache_dir),
                jni_string(env, jar_path),
                jni_string(env, jar_sha1),
            )
        };
        let size = jar_size.max(0) as u64;
        let result = (|| -> Result<String, String> {
            download_mut(|d| {
                d.set_phase(
                    time_ms(),
                    Phase::Extract,
                    "extracting game data (Rust, whitelist only)",
                )
            });
            let data_root = ensure_extracted(
                Path::new(&cache_dir),
                Path::new(&jar_path),
                &jar_sha1,
                size,
                &mut |line| download_mut(|d| d.log(time_ms(), LineKind::Info, line.to_string())),
            )?;
            let panorama = PathBuf::from(&cache_dir)
                .join("panorama")
                .join("panorama_0.png");
            let assets = load_gui_assets(
                &data_root,
                if panorama.exists() {
                    Some(panorama.as_path())
                } else {
                    None
                },
            )?;
            let splash_count = assets.splashes.len();
            let panorama_note = if assets.panorama.is_some() {
                "panorama downloaded"
            } else {
                "panorama unavailable, menu background fallback"
            };
            *GUI_ASSETS.lock().unwrap_or_else(|e| e.into_inner()) = Some(assets);
            *GUI_RENDERER.lock().unwrap_or_else(|e| e.into_inner()) = None;
            *CACHE_INFO.lock().unwrap_or_else(|e| e.into_inner()) =
                Some((cache_dir.clone(), jar_path.clone(), jar_sha1.clone(), size));
            if let Some(dir) = game_dir() {
                let (options, unknown) = save::load_options(&dir.join("options.txt"));
                menu_mut(|m| {
                    m.options = options;
                    m.options_unknown = unknown;
                });
            }
            refresh_saved_worlds();
            let sound_note = load_sounds(Path::new(&cache_dir));
            download_mut(|d| {
                d.log(time_ms(), LineKind::Ok, sound_note);
                d.set_phase(time_ms(), Phase::Loading, "loading menus and GUI assets");
                d.finish(time_ms(), "ready - opening title screen");
            });
            menu_mut(|m| {
                m.splash_index = (time_ms() / 1000) as usize;
                m.on_data_ready(splash_count);
            });
            Ok(format!("title ready ({panorama_note})"))
        })();
        let text = match result {
            Ok(status) => format!("OK {status}"),
            Err(e) => {
                crate::log_error!("android.c8", "prepare failed: {e}");
                format!("ERROR: {e}")
            }
        };
        unsafe { jni_new_string(env, &text) }
    }

    /// nativeCreateWorld(seed): worker-thread world build,
    /// initial save on entry, then install. Name comes from
    /// MenuState.world_name (keyboard dialog state).
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeCreateWorld(
        env: *mut c_void,
        _this: *mut c_void,
        seed: i64,
    ) -> *mut c_void {
        let info = CACHE_INFO.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let text = match info {
            None => "ERROR: create world before prepare".to_string(),
            Some((cache_dir, jar_path, jar_sha1, size)) => {
                // G6: fresh generating log per world entry.
                *GEN_LOG.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(ProgressLog::new("Generating world"));
                gen_mut(|g| {
                    g.begin_attempt(time_ms());
                    g.set_phase(
                        time_ms(),
                        Phase::Generating,
                        "generating world from seed (real chunk counts below)",
                    );
                });
                let mut progress = |f: f32, s: &str| {
                    gen_mut(|g| g.progress_fraction(time_ms(), f, s));
                };
                let result = (|| -> Result<String, String> {
                    let (radius, ao) = menu_mut(|m| {
                        (
                            m.options.effective_render_distance(),
                            m.options.ambient_occlusion(),
                        )
                    });
                    let mut prepared = prepare_world_with_saved(
                        Path::new(&cache_dir),
                        Path::new(&jar_path),
                        &jar_sha1,
                        size,
                        seed,
                        None,
                        radius,
                        None,
                        ao,
                        &mut progress,
                    )?;
                    let status = prepared.status.clone();
                    let create_state = menu_mut(|m| m.effective_create_state());
                    let name = create_state.name.trim().to_string();
                    let dir = game_dir().ok_or("game dir unavailable")?;
                    let source = LevelStorageSource::create_default(dir.join("saves"));
                    let id = source.unique_level_id(&name);
                    let world_dir = dir.join("saves").join(&id);
                    let (sx, sy, sz) = prepared.spawn;
                    let mut player =
                        crate::net::minecraft::client::player::local_player::LocalPlayer::new(
                            crate::net::minecraft::world::phys::vec3::Vec3::new(
                                sx as f64 + 0.5,
                                sy as f64,
                                sz as f64 + 0.5,
                            ),
                        );
                    player.grant_starter_loadout();
                    let mut level =
                        PrimaryLevelData::new(name, BlockPos::new(sx, sy, sz), now_millis());
                    level.initialized = true;
                    // G1 create settings persist in level.dat
                    // (GameType incl. Creative, difficulty,
                    // allowCommands) + world_gen_settings.
                    // G5: player gamemode + abilities apply
                    // before the initial save.
                    level.game_type = create_state.game_mode.game_type().get_id();
                    player.set_game_type(create_state.game_mode.game_type());
                    player.has_saved_game_type = true;
                    level.difficulty = create_state
                        .effective_difficulty()
                        .get_serialized_name()
                        .to_string();
                    level.allow_commands = create_state.effective_allow_commands();
                    let gen = save::WorldGenSettings {
                        seed,
                        generate_structures: create_state.effective_generate_structures(),
                        bonus_chest: create_state.effective_bonus_chest(),
                    };
                    progress(0.98, "saving new world");
                    save::save_world_with_settings(
                        &world_dir,
                        &level,
                        gen,
                        &prepared.world,
                        &player,
                        0,
                    )?;
                    save::write_session_lock(&world_dir)?;
                    // G7: streamed chunks overlay saved data.
                    save::install_saved_chunk_loader(&mut prepared.world, &world_dir);
                    install_world(
                        prepared,
                        player,
                        ActiveWorld {
                            id,
                            dir: world_dir,
                            level,
                            gen,
                        },
                        0,
                    );
                    refresh_saved_worlds();
                    Ok(status)
                })();
                match result {
                    Ok(status) => format!("OK {status}; saved"),
                    Err(e) => {
                        menu_mut(|m| m.on_world_failed(e.clone()));
                        format!("ERROR: {e}")
                    }
                }
            }
        };
        unsafe { jni_new_string(env, &text) }
    }

    /// nativeLoadWorld(id): read meta, generate from seed,
    /// overlay saved chunks before meshing, restore player
    /// and game time. Corrupt data errors; nothing is
    /// overwritten on failure.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeLoadWorld(
        env: *mut c_void,
        _this: *mut c_void,
        id: *mut c_void,
    ) -> *mut c_void {
        let id = unsafe { jni_string(env, id) };
        let info = CACHE_INFO.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let text = match info {
            None => "ERROR: load world before prepare".to_string(),
            Some((cache_dir, jar_path, jar_sha1, size)) => {
                // G6: fresh generating log per world entry.
                *GEN_LOG.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(ProgressLog::new("Generating world"));
                gen_mut(|g| {
                    g.begin_attempt(time_ms());
                    g.set_phase(
                        time_ms(),
                        Phase::Generating,
                        "generating world from seed (real chunk counts below)",
                    );
                });
                let mut progress = |f: f32, s: &str| {
                    gen_mut(|g| g.progress_fraction(time_ms(), f, s));
                };
                let result = (|| -> Result<String, String> {
                    if id.is_empty()
                        || id.contains('/')
                        || id.contains('\\')
                        || id == "."
                        || id == ".."
                    {
                        return Err(format!("invalid world id {id:?}"));
                    }
                    let dir = game_dir().ok_or("game dir unavailable")?;
                    let world_dir = dir.join("saves").join(&id);
                    let meta = save::read_world_meta(&world_dir)?;
                    // G7: centre initial prepare on the saved
                    // player chunk (far-from-spawn saves).
                    let player_save = save::read_player_save(&world_dir)?;
                    let center = player_save.as_ref().map(|save| {
                        crate::net::minecraft::world::level::chunk_pos::ChunkPos::containing(
                            BlockPos::new(
                                save.pos[0].floor() as i32,
                                save.pos[1].floor() as i32,
                                save.pos[2].floor() as i32,
                            ),
                        )
                    });
                    let (radius, ao) = menu_mut(|m| {
                        (
                            m.options.effective_render_distance(),
                            m.options.ambient_occlusion(),
                        )
                    });
                    let prepared = prepare_world_with_saved(
                        Path::new(&cache_dir),
                        Path::new(&jar_path),
                        &jar_sha1,
                        size,
                        meta.seed,
                        Some(&world_dir),
                        radius,
                        center,
                        ao,
                        &mut progress,
                    )?;
                    let status = prepared.status.clone();
                    let (sx, sy, sz) = prepared.spawn;
                    let mut player =
                        crate::net::minecraft::client::player::local_player::LocalPlayer::new(
                            crate::net::minecraft::world::phys::vec3::Vec3::new(
                                sx as f64 + 0.5,
                                sy as f64,
                                sz as f64 + 0.5,
                            ),
                        );
                    match player_save {
                        Some(player_save) => {
                            player_save.apply(&mut player, &prepared.world.registries)
                        }
                        None => player.grant_starter_loadout(),
                    }
                    save::write_session_lock(&world_dir)?;
                    let ticks = meta.level.game_time.max(0) as u64;
                    let name = meta.level.level_name.clone();
                    install_world(
                        prepared,
                        player,
                        ActiveWorld {
                            id,
                            dir: world_dir,
                            level: meta.level,
                            gen: meta.gen,
                        },
                        ticks,
                    );
                    Ok(format!("loaded {name}; {status}"))
                })();
                match result {
                    Ok(status) => format!("OK {status}"),
                    Err(e) => {
                        menu_mut(|m| m.on_load_failed(e.clone()));
                        refresh_saved_worlds();
                        format!("ERROR: {e}")
                    }
                }
            }
        };
        unsafe { jni_new_string(env, &text) }
    }

    /// nativeSaveWorld: autosave; stay in game either way.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeSaveWorld(
        env: *mut c_void,
        _this: *mut c_void,
    ) -> *mut c_void {
        let text = match save_current_world() {
            Ok(status) => {
                menu_mut(|m| {
                    m.on_autosaved();
                    m.status = status.clone();
                });
                format!("OK {status}")
            }
            Err(e) => {
                menu_mut(|m| m.on_save_failed(e.clone()));
                format!("ERROR: {e}")
            }
        };
        unsafe { jni_new_string(env, &text) }
    }

    /// nativeSaveAndQuit: save first; only discard the world
    /// and return to title after success.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeSaveAndQuit(
        env: *mut c_void,
        _this: *mut c_void,
    ) -> *mut c_void {
        let text = match save_current_world() {
            Ok(status) => {
                if let Some(active) = ACTIVE_WORLD
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .take()
                {
                    save::clear_session_lock(&active.dir);
                }
                *PREPARED.lock().unwrap_or_else(|e| e.into_inner()) = None;
                *GAME.lock().unwrap_or_else(|e| e.into_inner()) = None;
                *RENDERER.lock().unwrap_or_else(|e| e.into_inner()) = None;
                menu_mut(|m| m.on_save_and_quit());
                refresh_saved_worlds();
                format!("OK {status}")
            }
            Err(e) => {
                menu_mut(|m| m.on_save_failed(e.clone()));
                format!("ERROR: {e}")
            }
        };
        unsafe { jni_new_string(env, &text) }
    }

    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeSaveOptions(
        env: *mut c_void,
        _this: *mut c_void,
    ) -> *mut c_void {
        let text = match save_options_now() {
            Ok(()) => "OK options saved".to_string(),
            Err(e) => {
                menu_mut(|m| m.status = format!("options save failed: {e}"));
                format!("ERROR: {e}")
            }
        };
        unsafe { jni_new_string(env, &text) }
    }

    /// nativePollAction: "", "QUIT", "INPUT:name",
    /// "INPUT:seed", "CREATE:<seed>", "LOAD:<id>",
    /// "SAVE_QUIT", "AUTOSAVE", "SAVE_OPTIONS".
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativePollAction(
        env: *mut c_void,
        _this: *mut c_void,
    ) -> *mut c_void {
        let action = menu_mut(|m| m.take_pending());
        let text = match action {
            None => String::new(),
            Some(PendingAction::Quit) => "QUIT".to_string(),
            Some(PendingAction::TextInput(kind)) => format!("INPUT:{kind}"),
            Some(PendingAction::CreateWorld { seed, .. }) => format!("CREATE:{seed}"),
            Some(PendingAction::LoadWorld { id }) => format!("LOAD:{id}"),
            Some(PendingAction::SaveAndQuit) => "SAVE_QUIT".to_string(),
            Some(PendingAction::Autosave) => "AUTOSAVE".to_string(),
            Some(PendingAction::SaveOptions) => "SAVE_OPTIONS".to_string(),
            Some(PendingAction::DeleteWorld { id }) => format!("DELETE:{id}"),
            Some(PendingAction::RenameWorld { id, name }) => {
                format!("RENAME:{id}\n{name}")
            }
            // Handled in nativeTouch on release; poll is a
            // fallback marker only.
            Some(PendingAction::ApplyWorldOptions { .. }) => "APPLY_WORLD_OPTIONS".to_string(),
            Some(PendingAction::Respawn) => {
                do_respawn();
                String::new()
            }
            Some(action @ (PendingAction::DropSelected { .. } | PendingAction::SwapOffhand)) => {
                execute_drop_or_swap(&action);
                String::new()
            }
        };
        unsafe { jni_new_string(env, &text) }
    }

    /// nativePollSoundCommands: newline-joined G12
    /// playback commands for the Java player:
    /// PLAY id path volume pitch pan looping stream source
    /// STOP id / SETVOL id volume / PAUSE_EXCEPT / RESUME
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativePollSoundCommands(
        env: *mut c_void,
        _this: *mut c_void,
    ) -> *mut c_void {
        let commands = sound_mut(|engine| engine.take_commands());
        let mut lines = Vec::new();
        for command in commands {
            match command {
                SoundCommand::Play(play) => lines.push(format!(
                    "PLAY {} {} {:.5} {:.5} {:.5} {} {} {}",
                    play.id,
                    play.path,
                    play.volume,
                    play.pitch,
                    play.pan,
                    if play.looping { 1 } else { 0 },
                    if play.stream { 1 } else { 0 },
                    play.source.get_name()
                )),
                SoundCommand::Stop { id } => lines.push(format!("STOP {id}")),
                SoundCommand::SetVolume { id, volume } => {
                    lines.push(format!("SETVOL {id} {volume:.5}"))
                }
                SoundCommand::PauseAllExceptMusicUi => lines.push("PAUSE_EXCEPT".to_string()),
                SoundCommand::ResumeAll => lines.push("RESUME".to_string()),
            }
        }
        unsafe { jni_new_string(env, &lines.join("\n")) }
    }

    /// nativeSoundFinished(id): Java MediaPlayer
    /// completion (music track end) -> MusicManager
    /// isActive input.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeSoundFinished(
        _env: *mut c_void,
        _this: *mut c_void,
        id: i64,
    ) {
        if id > 0 {
            sound_mut(|engine| engine.on_finished(id as u64));
        }
    }

    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeSetInput(
        env: *mut c_void,
        _this: *mut c_void,
        kind: *mut c_void,
        text: *mut c_void,
    ) {
        let (kind, text) = unsafe { (jni_string(env, kind), jni_string(env, text)) };
        menu_mut(|m| m.on_text_input(&kind, text));
    }

    /// nativeDeleteWorld(id): delete confirmed world folder,
    /// refresh list, report back to the menu state machine.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeDeleteWorld(
        env: *mut c_void,
        _this: *mut c_void,
        id: *mut c_void,
    ) -> *mut c_void {
        let id = unsafe { jni_string(env, id) };
        let result = (|| -> Result<String, String> {
            let dir = game_dir().ok_or("game dir unavailable")?;
            let source = LevelStorageSource::create_default(dir.join("saves"));
            source.delete_level(&id)?;
            Ok(format!("deleted {id}"))
        })();
        let text = match result {
            Ok(status) => {
                refresh_saved_worlds();
                menu_mut(|m| m.on_world_deleted());
                format!("OK {status}")
            }
            Err(e) => {
                menu_mut(|m| m.on_world_delete_failed(e.clone()));
                format!("ERROR: {e}")
            }
        };
        unsafe { jni_new_string(env, &text) }
    }

    /// nativeRenameWorld(id, name): rewrite level.dat
    /// LevelName, refresh list, report to menu.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeRenameWorld(
        env: *mut c_void,
        _this: *mut c_void,
        id: *mut c_void,
        name: *mut c_void,
    ) -> *mut c_void {
        let id = unsafe { jni_string(env, id) };
        let name = unsafe { jni_string(env, name) };
        let result = (|| -> Result<String, String> {
            let dir = game_dir().ok_or("game dir unavailable")?;
            let source = LevelStorageSource::create_default(dir.join("saves"));
            source.rename_level(&id, &name)?;
            Ok(format!("renamed {id}"))
        })();
        let text = match result {
            Ok(status) => {
                refresh_saved_worlds();
                menu_mut(|m| m.on_world_renamed());
                format!("OK {status}")
            }
            Err(e) => {
                menu_mut(|m| m.on_world_rename_failed(e.clone()));
                format!("ERROR: {e}")
            }
        };
        unsafe { jni_new_string(env, &text) }
    }

    /// nativeInputInitial(kind): current field value so the
    /// keyboard dialog opens prefilled (EditBox value).
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeInputInitial(
        env: *mut c_void,
        _this: *mut c_void,
        kind: *mut c_void,
    ) -> *mut c_void {
        let kind = unsafe { jni_string(env, kind) };
        let text = menu_mut(|m| match kind.as_str() {
            "name" => m.world_name.clone(),
            "seed" => m.seed_text.clone(),
            "search" => m.search_text.clone(),
            "edit_name" => m.edit_world_name.clone(),
            _ => String::new(),
        });
        unsafe { jni_new_string(env, &text) }
    }

    /// nativeBack: 1 handled, 0 = Activity should finish.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeBack(
        _env: *mut c_void,
        _this: *mut c_void,
    ) -> i64 {
        let handled = menu_mut(|m| m.on_back());
        execute_inventory_actions();
        if handled {
            1
        } else {
            0
        }
    }

    /// nativeKey(keycode, ctrl): hardware keyboard
    /// (E inventory, Q drop, F offhand, 1-9 swap,
    /// Esc back). 1 handled.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeKey(
        _env: *mut c_void,
        _this: *mut c_void,
        keycode: c_int,
        ctrl: c_int,
    ) -> i64 {
        let handled = menu_mut(|m| m.on_key(keycode, ctrl != 0));
        execute_inventory_actions();
        let pending = menu_mut(|m| match m.pending.take() {
            Some(action @ (PendingAction::DropSelected { .. } | PendingAction::SwapOffhand)) => {
                Some(action)
            }
            other => {
                m.pending = other;
                None
            }
        });
        if let Some(action) = pending {
            execute_drop_or_swap(&action);
        }
        if handled {
            1
        } else {
            0
        }
    }

    /// nativeStatus: screen + generation status for overlay.
    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeStatus(
        env: *mut c_void,
        _this: *mut c_void,
    ) -> *mut c_void {
        let screen = menu_mut(|m| format!("{:?}", m.screen));
        let gen = gen_mut(|g| g.status_line());
        let download = download_mut(|d| d.status_line());
        unsafe { jni_new_string(env, &format!("{screen} {download} {gen}")) }
    }

    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativePause(
        _env: *mut c_void,
        _this: *mut c_void,
    ) {
        with_state(|s| s.on_pause());
        // G12: backgrounding pauses non-music/UI sounds
        // (Java also pauses its players in onPause).
        sound_mut(|engine| engine.pause_all_except_music_ui());
        // Crash protection on backgrounding: persist options
        // and the active world (stated platform policy).
        if let Err(e) = save_options_now() {
            crate::log_warn!("android.c9", "options save on pause failed: {e}");
        }
        let screen = menu_mut(|m| m.screen);
        if matches!(
            screen,
            AppScreen::InGame
                | AppScreen::Pause
                | AppScreen::Inventory
                | AppScreen::CreativeInventory
                | AppScreen::Options
                | AppScreen::Death
                | AppScreen::ConfirmDeathTitle
        ) {
            match save_current_world() {
                Ok(status) => menu_mut(|m| {
                    m.on_autosaved();
                    m.status = status;
                }),
                Err(e) => crate::log_warn!("android.c9", "world save on pause failed: {e}"),
            }
        }
    }

    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeResume(
        _env: *mut c_void,
        _this: *mut c_void,
    ) {
        with_state(|s| s.on_resume());
        sound_mut(|engine| engine.resume_all());
    }

    #[no_mangle]
    pub extern "C" fn Java_dev_mcrust_McRustActivity_nativeTouch(
        _env: *mut c_void,
        _this: *mut c_void,
        action: c_int,
        pointer_id: c_int,
        x: f32,
        y: f32,
    ) -> i64 {
        let touches = with_state(|s| s.on_touch(action));
        let (width, height) = with_state(|s| (s.width, s.height));
        let screen = menu_mut(|m| m.screen);
        let is_menu = !matches!(screen, AppScreen::InGame | AppScreen::Loading);
        if is_menu {
            // G1 touch: tap (release over same widget),
            // world-list drag scroll, double-tap/icon join —
            // all in the menu layer, gui units.
            let scale = menu_mut(|m| gui_scale_factor(width, height, m.options.gui_scale));
            let (gx, gy) = (x / scale, y / scale);
            let gw = (width as f32 / scale) as i32;
            let gh = (height as f32 / scale) as i32;
            let now = time_ms();
            menu_mut(|m| m.on_menu_touch(action, gw, gh, gx as f64, gy as f64, now, random_seed()));
            if action == 1 {
                execute_inventory_actions();
            }
            if action == 1 {
                // Refresh the list when landing on SelectWorld
                // (OG reloadWorldList on returnToScreen).
                if menu_mut(|m| m.screen) == AppScreen::SelectWorld {
                    refresh_saved_worlds();
                }
                let apply_world = menu_mut(|m| match m.pending.take() {
                    Some(PendingAction::ApplyWorldOptions {
                        game_type,
                        personal_game_type,
                        difficulty,
                        difficulty_locked,
                        allow_commands,
                    }) => Some((
                        game_type,
                        personal_game_type,
                        difficulty,
                        difficulty_locked,
                        allow_commands,
                    )),
                    other => {
                        m.pending = other;
                        None
                    }
                });
                if let Some((game_type, personal, difficulty, locked, allow)) = apply_world {
                    // G5: personal gamemode applies live
                    // (abilities); default persists in
                    // level.dat. Menu mirror syncs so INV
                    // opens the right inventory.
                    if let Some(game) = GAME.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                        game.player.set_game_type(
                            crate::net::minecraft::world::level::game_type::GameType::by_id(
                                personal,
                            ),
                        );
                        game.player.has_saved_game_type = true;
                    }
                    menu_mut(|m| {
                        m.player_game_type =
                            crate::net::minecraft::world::level::game_type::GameType::by_id(
                                personal,
                            );
                    });
                    {
                        let mut active = ACTIVE_WORLD.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(active) = active.as_mut() {
                            active.level.game_type = game_type;
                            active.level.difficulty = difficulty;
                            active.level.difficulty_locked = locked;
                            active.level.allow_commands = allow;
                        }
                    }
                    if let Err(e) = save_current_world() {
                        menu_mut(|m| {
                            m.status = format!("world options save failed: {e}");
                        });
                    }
                }
                let save_options = menu_mut(|m| {
                    if m.pending == Some(PendingAction::SaveOptions) {
                        m.pending = None;
                        true
                    } else {
                        false
                    }
                });
                if save_options {
                    if let Err(e) = save_options_now() {
                        menu_mut(|m| {
                            m.status = format!("options save failed: {e}");
                        });
                    }
                }
            }
            return touches as i64;
        }
        if screen == AppScreen::InGame && (action == 0 || action == 5) {
            // Touch pause button (top-right, gui units).
            let scale = menu_mut(|m| gui_scale_factor(width, height, m.options.gui_scale));
            let gw = width as f32 / scale;
            let (gx, gy) = (x / scale, y / scale);
            if (gw - 52.0..=gw - 32.0).contains(&gx) && (6.0..=26.0).contains(&gy) {
                menu_mut(|m| m.open_inventory());
                return touches as i64;
            }
            if (gw - 26.0..=gw - 6.0).contains(&gx) && (6.0..=26.0).contains(&gy) {
                menu_mut(|m| {
                    m.on_back();
                });
                return touches as i64;
            }
        }
        if let Some(game) = GAME.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            game.touch.on_touch(action, pointer_id, x, y);
        }
        touches as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_created_changed_frames() {
        let mut s = ShellState::new();
        assert_eq!(s.draw_frame(), None, "no surface yet");
        s.on_surface_created();
        assert_eq!(s.surface_generation, 1);
        assert_eq!(s.draw_frame(), None, "surface not sized yet");
        assert!(s.on_surface_changed(2400, 1080));
        assert!(s.draw_frame().is_some());
        assert!(s.draw_frame().is_some());
        assert_eq!(s.frames_drawn, 2);
    }

    #[test]
    fn pause_blocks_frames_and_resume_restores() {
        let mut s = ShellState::new();
        s.on_surface_created();
        assert!(s.on_surface_changed(1080, 2400));
        s.on_pause();
        assert_eq!(s.draw_frame(), None);
        assert_eq!(s.frames_drawn, 0, "paused frames are not counted");
        s.on_resume();
        assert!(s.draw_frame().is_some());
    }

    #[test]
    fn context_recreation_resets_size_and_bumps_generation() {
        let mut s = ShellState::new();
        s.on_surface_created();
        assert!(s.on_surface_changed(800, 600));
        assert!(s.draw_frame().is_some());
        // Context loss (preserveEGLContextOnPause=false): created again.
        s.on_surface_created();
        assert_eq!(s.surface_generation, 2);
        assert_eq!(s.draw_frame(), None, "must wait for new size");
        assert!(s.on_surface_changed(800, 600));
        assert!(s.draw_frame().is_some());
    }

    #[test]
    fn non_positive_surface_size_rejected() {
        let mut s = ShellState::new();
        s.on_surface_created();
        assert!(!s.on_surface_changed(0, 600));
        assert!(!s.on_surface_changed(800, -1));
        assert!(!s.drawable());
    }

    #[test]
    fn clear_colour_is_deterministic_bounded_and_pulses() {
        assert_eq!(clear_colour(0), clear_colour(240));
        assert_ne!(clear_colour(0), clear_colour(120));
        for frame in [0, 1, 59, 120, 239, 10_000] {
            let (r, g, b, a) = clear_colour(frame);
            for v in [r, g, b, a] {
                assert!((0.0..=1.0).contains(&v), "frame {frame} channel {v}");
            }
            assert_eq!(a, 1.0);
        }
    }

    #[test]
    fn touch_events_counted_with_last_action() {
        let mut s = ShellState::new();
        assert_eq!(s.on_touch(0), 1); // ACTION_DOWN
        assert_eq!(s.on_touch(2), 2); // ACTION_MOVE
        assert_eq!(s.last_touch_action, 2);
    }
}
