use crate::dinos::PlayerDino;
use crate::learning::LearningState;
use crate::state::{CameraMode, CameraRig, GameState};
use crate::world::{IslandWorld, MAP_SIZE};
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;

#[allow(clippy::too_many_arguments)]
pub fn update_camera_and_clicks(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    windows: Query<&Window>,
    world: Res<IslandWorld>,
    learning: Res<LearningState>,
    mut state: ResMut<GameState>,
    mut rig: ResMut<CameraRig>,
    player_q: Query<(&Transform, &PlayerDino), Without<Camera3d>>,
    mut cam_q: Query<(&mut Transform, &Camera, &GlobalTransform), With<Camera3d>>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    let Ok((mut cam_tf, camera, cam_gt)) = cam_q.single_mut() else {
        return;
    };

    // Showcase automated screenshot camera override
    if let Some((pos, look_at)) = rig.showcase_override {
        *cam_tf = Transform::from_translation(pos).looking_at(look_at, Vec3::Y);
        return;
    }

    let Ok((p_tf, player)) = player_q.single() else {
        return;
    };

    let ui_busy = state.pointer_over_ui || learning.active_challenge.is_some();

    // Toggle POV cleanly with V key (Island Overview -> Chase Cam -> Dino Eyes POV)
    if !learning.active_challenge.is_some() && keys.just_pressed(KeyCode::KeyV) {
        rig.mode = rig.mode.next();
        match rig.mode {
            CameraMode::IslandOverview => {
                rig.target_distance = 22.0;
                rig.target_pitch = 0.56;
            }
            CameraMode::ChaseCam => {
                rig.target_distance = 10.5;
                rig.target_pitch = 0.28;
            }
            CameraMode::DinoEyesPov => {
                rig.target_distance = 4.0;
            }
        }
    }

    // Manual Volcano Eruption shortcut (B for BOOM!)
    if learning.active_challenge.is_none() && keys.just_pressed(KeyCode::KeyB) {
        state.trigger_erupt_now = true;
    }

    // Gentle orbit rotation with Q/E or Right-Mouse drag in Overview
    if learning.active_challenge.is_none() && rig.mode == CameraMode::IslandOverview {
        if keys.pressed(KeyCode::KeyQ) {
            rig.target_yaw -= 1.35 * dt;
        }
        if keys.pressed(KeyCode::KeyE) && !keys.just_pressed(KeyCode::KeyE) {
            // Keep E free for eat/drink tap; right-drag rotates smoothly too
        }
        if keys.pressed(KeyCode::BracketLeft) {
            rig.target_yaw -= 1.35 * dt;
        }
        if keys.pressed(KeyCode::BracketRight) {
            rig.target_yaw += 1.35 * dt;
        }
    }

    let cursor = windows.single().ok().and_then(|w| w.cursor_position());
    if !ui_busy && mouse.pressed(MouseButton::Right) {
        if let (Some(prev), Some(cur)) = (rig.last_cursor, cursor) {
            let delta = cur - prev;
            rig.target_yaw -= delta.x * 0.0055;
            rig.target_pitch = (rig.target_pitch + delta.y * 0.0045).clamp(0.20, 1.05);
        }
    }
    rig.last_cursor = cursor;

    // Smooth Scroll-Wheel Zoom: scrolling all the way in enters Dino Eyes POV, scrolling back out leaves POV!
    if !ui_busy {
        for ev in wheel.read() {
            if rig.mode == CameraMode::DinoEyesPov {
                if ev.y < -0.1 {
                    rig.mode = CameraMode::ChaseCam;
                    rig.target_distance = 9.5;
                    rig.target_pitch = 0.28;
                }
            } else {
                rig.target_distance = (rig.target_distance - ev.y * 2.2).clamp(3.6, 52.0);
                if rig.target_distance < 4.5 {
                    rig.mode = CameraMode::DinoEyesPov;
                } else if rig.target_distance < 13.0 {
                    rig.mode = CameraMode::ChaseCam;
                    rig.target_pitch = 0.28;
                } else {
                    rig.mode = CameraMode::IslandOverview;
                    rig.target_pitch = (0.38 + (rig.target_distance - 13.0) * 0.012).clamp(0.40, 0.85);
                }
            }
        }
    } else {
        wheel.clear();
    }

    // Left-Click on the terrain/water sends your dinosaur trotting or flying right there!
    if !ui_busy && mouse.just_pressed(MouseButton::Left) {
        if let Some(cpos) = cursor {
            if let Ok(ray) = camera.viewport_to_world(cam_gt, cpos) {
                if let Some(hit) = intersect_island_ray(ray, &world) {
                    state.click_move_target = Some(Vec2::new(hit.x, hit.z));
                    state.popup(hit + Vec3::Y * 0.8, "GO!", [135, 245, 165]);
                }
            }
        }
    }

    // Decay camera rumble shake smoothly
    rig.shake_intensity = (rig.shake_intensity - dt * 1.15).max(0.0);
    let shake = if rig.shake_intensity > 0.005 {
        Vec3::new(
            (t * 47.0).sin() * rig.shake_intensity * 0.45,
            (t * 53.0).cos() * rig.shake_intensity * 0.45,
            (t * 41.0).sin() * rig.shake_intensity * 0.35,
        )
    } else {
        Vec3::ZERO
    };

    // Apply selected Camera Mode!
    match rig.mode {
        CameraMode::IslandOverview => {
            let target_focus = p_tf.translation + Vec3::Y * (player.species.eye_height() * 0.65);
            rig.focus = rig.focus.lerp(target_focus, (dt * 6.5).min(1.0));
            rig.distance += (rig.target_distance - rig.distance) * (dt * 7.0).min(1.0);
            rig.yaw += (rig.target_yaw - rig.yaw) * (dt * 8.0).min(1.0);
            rig.pitch += (rig.target_pitch - rig.pitch) * (dt * 7.0).min(1.0);

            let horiz = rig.distance * rig.pitch.cos();
            let vert = rig.distance * rig.pitch.sin();
            let desired_pos = rig.focus
                + Vec3::new(rig.yaw.sin() * horiz, vert, rig.yaw.cos() * horiz)
                + shake;
            let ground = world.height_at(desired_pos.x, desired_pos.z).max(0.0);
            let safe_pos = Vec3::new(desired_pos.x, desired_pos.y.max(ground + 2.2), desired_pos.z);

            *cam_tf = Transform::from_translation(safe_pos).looking_at(rig.focus, Vec3::Y);
        }

        CameraMode::ChaseCam => {
            // Smoothly follow behind the dinosaur's tail or soaring wings!
            let back = Vec3::new(player.yaw.sin(), 0.0, player.yaw.cos());
            let look_target = p_tf.translation + Vec3::Y * (player.species.eye_height() * 0.85) - back * 3.5;
            rig.focus = rig.focus.lerp(look_target, (dt * 8.0).min(1.0));
            let dist = rig.target_distance.clamp(7.5, 14.0);
            let height_off = if player.species.can_fly() { 3.4 } else { 4.2 };
            let desired_pos = p_tf.translation + back * dist + Vec3::Y * height_off + shake;
            let ground = world.height_at(desired_pos.x, desired_pos.z).max(0.0);
            let safe_pos = Vec3::new(desired_pos.x, desired_pos.y.max(ground + 1.6), desired_pos.z);

            cam_tf.translation = cam_tf.translation.lerp(safe_pos, (dt * 7.5).min(1.0));
            cam_tf.look_at(rig.focus, Vec3::Y);
        }

        CameraMode::DinoEyesPov => {
            // RIGHT FROM THE DINOSAUR'S BROW! Wide panoramic island view with snout peeking cleanly below!
            let fwd = Vec3::new(-player.yaw.sin(), 0.0, -player.yaw.cos());
            let (eye_y, eye_fwd) = match player.species {
                crate::state::PlayableDino::TRex => (3.58, 1.82),
                crate::state::PlayableDino::Pterodactyl => (1.35, 1.15),
                crate::state::PlayableDino::Triceratops => (2.05, 1.85),
                crate::state::PlayableDino::Brachiosaurus => (6.35, 2.55),
            };
            let bob = if player.speed > 0.5 && !player.species.can_fly() {
                (player.walk_phase * 2.0).sin() * 0.10
            } else {
                0.0
            };
            let eye_pos = p_tf.translation + Vec3::Y * (eye_y + bob) + fwd * eye_fwd + shake * 0.45;
            let look_down = if player.species.can_fly() { -0.14 } else { -0.06 };
            let look_target = eye_pos + fwd * 16.0 + Vec3::Y * (look_down * 16.0);

            *cam_tf = Transform::from_translation(eye_pos).looking_at(look_target, Vec3::Y);
        }
    }
}

fn intersect_island_ray(ray: Ray3d, world: &IslandWorld) -> Option<Vec3> {
    let dir = *ray.direction;
    let orig = ray.origin;
    let mut t = 1.0_f32;
    let step = 0.75_f32;
    while t < 180.0 {
        let p = orig + dir * t;
        if p.x >= 2.0 && p.z >= 2.0 && p.x <= (MAP_SIZE - 3) as f32 && p.z <= (MAP_SIZE - 3) as f32 {
            let h = world.height_at(p.x, p.z).max(0.0);
            if p.y <= h {
                return Some(Vec3::new(p.x, h, p.z));
            }
        }
        t += step;
    }
    None
}
