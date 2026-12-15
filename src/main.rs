mod audio;
mod camera;
mod dinos;
mod hud;
mod learning;
mod showcase;
mod state;
mod textures;
mod volcano;
mod world;
mod world_render;

use audio::{DinoSound, VoiceClip};
use bevy::camera::{CameraOutputMode, visibility::RenderLayers};
use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::render_resource::BlendState;
use bevy_egui::{EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext};
use camera::update_camera_and_clicks;
use dinos::{setup_dinosaurs, update_npc_dinosaurs, update_player_dino};
use hud::draw_dino_hud;
use learning::{LearningState, tick_learning_checkin};
use showcase::{ShowcaseRunner, tick_showcase};
use state::{CameraRig, GameSettings, GameState};
use std::path::PathBuf;
use volcano::{VolcanoState, tick_volcano_system};
use world::IslandWorld;
use world_render::{animate_world_props, follow_sky_dome, horizon_color, setup_world_scene};

fn resolve_assets_dir() -> PathBuf {
    if let Ok(env_dir) = std::env::var("DINO_ISLAND_ASSETS_DIR") {
        let p = PathBuf::from(env_dir);
        if p.exists() {
            return p;
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let local = cwd.join("assets");
    if local.exists() {
        return local;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            let portable = exe_dir.join("assets");
            if portable.exists() {
                return portable;
            }
            let appimage = exe_dir
                .join("..")
                .join("share")
                .join("dino-island")
                .join("assets");
            if appimage.exists() {
                return appimage;
            }
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets")
}

fn main() {
    let assets_dir = resolve_assets_dir();
    let sound = DinoSound::initialize(&assets_dir);
    let game_state = GameState::new(assets_dir.clone());
    let island = IslandWorld::generate(game_state.world_seed);

    let showcase = ShowcaseRunner::from_env();
    // Showcase screenshots always use the default look, whatever this machine has saved.
    let mut settings = if showcase.is_some() {
        GameSettings::default()
    } else {
        GameSettings::load()
    };
    // `DINO_ISLAND_GLOW=0` (or `=1`) overrides the saved choice for this run.
    if let Ok(glow) = std::env::var("DINO_ISLAND_GLOW") {
        settings.glow_effects = glow != "0";
    }
    if showcase.is_none() {
        // Warm welcome roar & spoken greeting right on launch!
        sound.play_voice(VoiceClip::Welcome);
    } else {
        sound.set_muted(true);
    }

    let mut app = App::new();
    if let Some(runner) = showcase {
        app.insert_resource(runner);
    }

    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Dino Island — Prehistoric Playground".into(),
                    // Crisp 1280×760 fits both older 1366×768 ThinkPads and 1080p/4K displays cleanly!
                    resolution: (1280, 760).into(),
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: assets_dir.to_string_lossy().into_owned(),
                ..default()
            }),
    )
    .add_plugins(EguiPlugin::default())
    // Bright sunny prehistoric sky!
    .insert_resource(ClearColor(Color::srgb(0.42, 0.76, 0.96)))
    .insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.84, 0.92, 1.0),
        brightness: 760.0,
        ..default()
    })
    .insert_resource(island)
    .insert_resource(game_state)
    .insert_resource(settings)
    .insert_resource(CameraRig::default())
    .insert_resource(VolcanoState::default())
    .insert_resource(LearningState::default())
    .insert_resource(sound)
    .add_systems(
        Startup,
        (setup_scene_lights, setup_world_scene, setup_dinosaurs).chain(),
    )
    .add_systems(
        Update,
        (
            update_player_dino,
            update_npc_dinosaurs,
            tick_volcano_system,
            animate_world_props,
            tick_learning_checkin,
            update_camera_and_clicks,
            follow_sky_dome,
            tick_showcase,
        )
            .chain(),
    )
    .add_systems(Update, apply_glow_setting)
    .add_systems(EguiPrimaryContextPass, draw_dino_hud)
    .run();
}

fn setup_scene_lights(
    mut commands: Commands,
    mut egui_global_settings: ResMut<EguiGlobalSettings>,
) {
    egui_global_settings.auto_create_primary_context = false;

    commands.spawn((
        Camera3d::default(),
        // Shows colours as they were picked: a sunlit meadow comes out the green it was
        // given, and the sky stays a clear blue instead of being greyed down.
        Tonemapping::KhronosPbrNeutral,
        Transform::from_xyz(92.0, 14.0, 120.0).looking_at(Vec3::new(82.0, 3.0, 102.0), Vec3::Y),
        // Far-off sea and hills fade into exactly the colour the sky has at the horizon.
        DistanceFog {
            color: horizon_color(),
            falloff: FogFalloff::Linear {
                start: 75.0,
                end: 215.0,
            },
            ..default()
        },
    ));

    // Dedicated egui overlay camera (clean alpha blending on top of 3D!)
    commands.spawn((
        PrimaryEguiContext,
        Camera2d,
        RenderLayers::none(),
        Camera {
            order: 1,
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
    ));

    // Warm tropical sunlight (shadow_maps_enabled works nicely; crisp & lightweight!)
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.82),
            // With the ambient light above, sunlit ground comes out a touch brighter than
            // the colour it was given and shadows at about half of it.
            illuminance: 4_600.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.65, -0.74, 0.0)),
    ));
}

/// The soft halo around anything brighter than what is next to it: lava, sparks, treasure.
fn glow_bloom() -> Bloom {
    Bloom {
        intensity: 0.17,
        ..Bloom::NATURAL
    }
}

/// Switch the glow on or off to match the setting, at startup and whenever it changes.
/// Off also drops the high-dynamic-range render target, which is what an old laptop
/// GPU would otherwise pay for.
fn apply_glow_setting(
    mut commands: Commands,
    settings: Res<GameSettings>,
    camera: Query<Entity, With<Camera3d>>,
) {
    if !settings.is_changed() {
        return;
    }
    for entity in &camera {
        if settings.glow_effects {
            commands.entity(entity).insert((Hdr, glow_bloom()));
        } else {
            commands.entity(entity).remove::<(Bloom, Hdr)>();
        }
    }
}
