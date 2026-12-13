use crate::audio::{DinoSound, SoundFx, VoiceClip};
use crate::dinos::PlayerDino;
use crate::state::{AssetBank, CameraRig, GameState};
use crate::world::IslandWorld;
use crate::world_render::{PickupKind, SimpleParticle, spawn_burst_particles, spawn_pickup};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolcanoPhase {
    Calm,
    Rumbling,
    Erupting,
}

#[derive(Resource)]
pub struct VolcanoState {
    pub phase: VolcanoPhase,
    pub timer: f32,
    pub smoke_timer: f32,
    pub boulder_timer: f32,
    pub boulders_spawned: u32,
}

impl Default for VolcanoState {
    fn default() -> Self {
        Self {
            phase: VolcanoPhase::Calm,
            timer: 26.0, // First dramatic eruption happens quickly so kids see fireworks right away!
            smoke_timer: 0.0,
            boulder_timer: 0.0,
            boulders_spawned: 0,
        }
    }
}

#[derive(Component)]
pub struct LavaBoulder {
    pub vel: Vec3,
    pub bounces: u8,
    pub spark_timer: f32,
    pub is_math_geode: bool,
}

pub fn tick_volcano_system(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<IslandWorld>,
    bank: Res<AssetBank>,
    mut volcano: ResMut<VolcanoState>,
    mut state: ResMut<GameState>,
    mut rig: ResMut<CameraRig>,
    sound: Res<DinoSound>,
    player_q: Query<&Transform, With<PlayerDino>>,
    mut boulders_q: Query<(Entity, &mut Transform, &mut LavaBoulder), Without<PlayerDino>>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let vc = Vec3::new(
        world.volcano_center.x,
        world.volcano_peak_y + 0.6,
        world.volcano_center.y,
    );

    // Kid pressed the giant red "ERUPT VOLCANO!" button (or keyboard B)!
    if state.trigger_erupt_now {
        state.trigger_erupt_now = false;
        if volcano.phase == VolcanoPhase::Calm {
            volcano.phase = VolcanoPhase::Rumbling;
            volcano.timer = 2.6;
            state.say(
                "Mount Boom",
                "RUMBLE! Mount Boom is waking up! Watch the glowing rocks!",
                3.5,
            );
            sound.play_sfx(SoundFx::VolcanoRumble);
            sound.play_voice(VoiceClip::VolcanoRumble);
            rig.shake_intensity = 0.25;
        }
    }

    // Continuous atmospheric volcano smoke plume
    volcano.smoke_timer -= dt;
    let smoke_interval = match volcano.phase {
        VolcanoPhase::Calm => 0.45,
        VolcanoPhase::Rumbling => 0.16,
        VolcanoPhase::Erupting => 0.11,
    };
    if volcano.smoke_timer <= 0.0 {
        volcano.smoke_timer = smoke_interval;
        let ox = (t * 2.7).sin() * 2.4;
        let oz = (t * 3.3).cos() * 2.4;
        commands.spawn((
            Mesh3d(bank.sphere.clone()),
            MeshMaterial3d(bank.mat_smoke.clone()),
            Transform::from_translation(vc + Vec3::new(ox, 0.5, oz)).with_scale(Vec3::splat(2.4)),
            NotShadowCaster,
            SimpleParticle {
                vel: Vec3::new(0.8 + (t * 1.1).sin() * 0.5, 4.2, 0.4),
                gravity: -0.35,
                age: 0.0,
                lifetime: 4.8,
                start_scale: 2.2,
                end_scale: 8.5,
            },
        ));
    }

    // Volcano state machine
    volcano.timer -= dt;
    match volcano.phase {
        VolcanoPhase::Calm => {
            if volcano.timer <= 0.0 {
                volcano.phase = VolcanoPhase::Rumbling;
                volcano.timer = 4.0;
                rig.shake_intensity = 0.28;
                state.say(
                    "T-Rex",
                    "Listen! Mount Boom is rumbling! Get ready for lava fireworks!",
                    4.0,
                );
                sound.play_sfx(SoundFx::VolcanoRumble);
                sound.play_voice(VoiceClip::VolcanoRumble);
            }
        }
        VolcanoPhase::Rumbling => {
            rig.shake_intensity = rig.shake_intensity.max(0.22);
            if volcano.timer <= 0.0 {
                volcano.phase = VolcanoPhase::Erupting;
                volcano.timer = 8.5;
                volcano.boulder_timer = 0.05;
                volcano.boulders_spawned = 0;
                state.eruptions_witnessed += 1;
                rig.shake_intensity = 0.72;
                state.say(
                    "Mount Boom",
                    "KABOOM!! Glowing volcano rocks are flying across Dino Island!",
                    4.5,
                );
                sound.play_sfx(SoundFx::VolcanoBoom);
                sound.play_voice(VoiceClip::VolcanoBoom);

                // Dramatic fireburst fountain right from the crater!
                spawn_burst_particles(
                    &mut commands,
                    bank.sphere.clone(),
                    &[bank.mat_spark.clone(), bank.mat_lava_glow.clone()],
                    vc + Vec3::Y * 1.0,
                    22,
                    9.5,
                    18.0,
                    11.0,
                    1.2,
                    0.2,
                    1.6,
                );
            }
        }
        VolcanoPhase::Erupting => {
            volcano.boulder_timer -= dt;
            if volcano.boulder_timer <= 0.0 && volcano.boulders_spawned < 11 {
                volcano.boulder_timer = 0.62;
                volcano.boulders_spawned += 1;

                let mut rng = rand::thread_rng();
                // Aim some glowing rocks toward the sunny clearing side so the player gets a great show!
                let angle = if volcano.boulders_spawned % 3 == 0 {
                    rng.gen_range(0.6..2.5)
                } else {
                    rng.gen_range(0.0..std::f32::consts::TAU)
                };
                let horiz = rng.gen_range(12.0..26.0);
                let up = rng.gen_range(17.5..24.5);
                let vel = Vec3::new(angle.cos() * horiz, up, angle.sin() * horiz);
                let is_math = volcano.boulders_spawned == 5;

                commands.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(if is_math {
                        bank.mat_math_geode.clone()
                    } else {
                        bank.mat_lava_glow.clone()
                    }),
                    Transform::from_translation(vc + Vec3::Y * 1.4)
                        .with_scale(Vec3::new(1.55, 1.35, 1.55)),
                    LavaBoulder {
                        vel,
                        bounces: 0,
                        spark_timer: 0.0,
                        is_math_geode: is_math,
                    },
                ));
            }

            if volcano.timer <= 0.0 {
                volcano.phase = VolcanoPhase::Calm;
                volcano.timer = 52.0;
            }
        }
    }

    // Update arcing & bouncing volcano rocks!
    let player_pos = player_q.single().map(|t| t.translation).ok();
    for (ent, mut tf, mut b) in &mut boulders_q {
        b.vel.y -= 16.5 * dt;
        tf.translation += b.vel * dt;
        tf.rotate_x(dt * 3.5);
        tf.rotate_z(dt * 2.8);

        // Trailing ember sparks!
        b.spark_timer -= dt;
        if b.spark_timer <= 0.0 {
            b.spark_timer = 0.08;
            commands.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(bank.mat_spark.clone()),
                Transform::from_translation(tf.translation).with_scale(Vec3::splat(0.42)),
                NotShadowCaster,
                SimpleParticle {
                    vel: Vec3::new(0.0, 1.4, 0.0),
                    gravity: 0.5,
                    age: 0.0,
                    lifetime: 0.45,
                    start_scale: 0.42,
                    end_scale: 0.05,
                },
            ));
        }

        // Harmless comical BOING if a bouncing rock bonks the player's dino!
        if let Some(ppos) = player_pos {
            if tf.translation.distance(ppos + Vec3::Y * 1.4) < 2.6 && state.bonk_giggle <= 0.0 {
                b.vel.y = 12.0;
                b.vel.x = -b.vel.x * 0.7;
                b.vel.z = -b.vel.z * 0.7;
                state.bonk_giggle = 2.6;
                state.popup(ppos + Vec3::Y * 3.0, "BOING!! Haha!", [255, 196, 48]);
                let speaker = state.active_dino.name();
                state.say(
                    speaker,
                    "BOING! Haha, a bouncy lava rock bonked my nose!",
                    3.2,
                );
                sound.play_sfx(SoundFx::Boing);
                sound.play_voice(VoiceClip::BonkBoing);
            }
        }

        let ground_y = world.height_at(tf.translation.x, tf.translation.z);
        if tf.translation.y <= ground_y + 0.65 {
            tf.translation.y = ground_y + 0.65;
            if b.bounces < 2 && ground_y > 0.1 {
                b.bounces += 1;
                b.vel.y = b.vel.y.abs() * 0.52;
                b.vel.x *= 0.62;
                b.vel.z *= 0.62;
                sound.play_sfx(SoundFx::Stomp);
                spawn_burst_particles(
                    &mut commands,
                    bank.sphere.clone(),
                    &[bank.mat_spark.clone(), bank.mat_smoke.clone()],
                    tf.translation,
                    7,
                    4.2,
                    5.0,
                    8.0,
                    0.45,
                    0.15,
                    0.55,
                );
            } else {
                // Cool down into a sparkly Volcano Geode or Rainbow Math Geode on walkable ground!
                let land_p = Vec2::new(tf.translation.x, tf.translation.z);
                if world.is_walkable(land_p.x, land_p.y) && ground_y > 0.25 {
                    let kind = if b.is_math_geode {
                        PickupKind::MathGeode
                    } else {
                        PickupKind::VolcanoGeode
                    };
                    spawn_pickup(&mut commands, &world, &bank, land_p, kind, t);
                } else {
                    // Splash into ocean with steam!
                    spawn_burst_particles(
                        &mut commands,
                        bank.sphere.clone(),
                        &[bank.mat_water_splash.clone(), bank.mat_smoke.clone()],
                        Vec3::new(tf.translation.x, 0.3, tf.translation.z),
                        10,
                        4.8,
                        7.5,
                        9.0,
                        0.65,
                        1.4,
                        0.85,
                    );
                }
                commands.entity(ent).despawn();
            }
        }
    }
}
