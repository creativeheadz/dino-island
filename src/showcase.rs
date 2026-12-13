use crate::audio::DinoSound;
use crate::dinos::PlayerDino;
use crate::learning::LearningState;
use crate::state::{CameraMode, CameraRig, GameState, PlayableDino};
use crate::volcano::{VolcanoPhase, VolcanoState};
use crate::world::IslandWorld;
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use std::path::PathBuf;

#[derive(Resource)]
pub struct ShowcaseRunner {
    pub out_dir: PathBuf,
    pub frame: u32,
}

impl ShowcaseRunner {
    pub fn from_env() -> Option<Self> {
        let dir = std::env::var_os("DINO_SCREENSHOT_DIR")?;
        let out_dir = PathBuf::from(dir);
        let _ = std::fs::create_dir_all(&out_dir);
        Some(Self { out_dir, frame: 0 })
    }
}

#[allow(clippy::too_many_arguments)]
pub fn tick_showcase(
    mut commands: Commands,
    runner: Option<ResMut<ShowcaseRunner>>,
    world: Res<IslandWorld>,
    mut rig: ResMut<CameraRig>,
    mut state: ResMut<GameState>,
    mut volcano: ResMut<VolcanoState>,
    mut learning: ResMut<LearningState>,
    mut sound: ResMut<DinoSound>,
    mut player_q: Query<(&mut Transform, &mut PlayerDino)>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(mut r) = runner else {
        return;
    };
    r.frame += 1;

    let clearing = world.party_clearing;
    let cy = world.walk_y(clearing.x, clearing.y);

    // Wait until frame 55+ so Vulkan PBR terrain & shadow pipelines are 100% warm!
    // Shot 1 (Frame 66): Hero T-Rex in sunlit clearing with Mount Boom & dino friends behind!
    if r.frame == 55 {
        if let Ok((mut ptf, mut p)) = player_q.single_mut() {
            ptf.translation = Vec3::new(clearing.x, cy, clearing.y);
            p.yaw = -0.55; // Angled hero pose showing T-Rex's chomping jaw, tiny arms & Leaf Crown!
        }
        state.roar_anim = 0.72;
        state.say("T-Rex", "ROOOAAR! Welcome to Dino Island! Let's explore Mount Boom!", 6.0);
        rig.mode = CameraMode::IslandOverview;
        rig.showcase_override = Some((
            Vec3::new(clearing.x + 6.5, cy + 5.6, clearing.y + 8.8),
            Vec3::new(clearing.x - 1.2, cy + 3.0, clearing.y - 6.0),
        ));
    }
    if r.frame == 68 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(r.out_dir.join("01_trex_overview.png")));
    }

    // Shot 2 (Frame 104): Mount Boom ERUPTING with glowing lava fissures & arcing lava boulders!
    if r.frame == 78 {
        volcano.phase = VolcanoPhase::Rumbling;
        volcano.timer = 0.01;
        state.say("Mount Boom", "KABOOM!! Glowing volcano rocks are flying across Dino Island!", 6.0);
        rig.showcase_override = Some((
            Vec3::new(world.volcano_center.x + 18.0, world.volcano_peak_y + 10.5, world.volcano_center.y + 34.0),
            Vec3::new(world.volcano_center.x, world.volcano_peak_y - 3.5, world.volcano_center.y),
        ));
    }
    if r.frame == 104 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(r.out_dir.join("02_volcano_eruption.png")));
    }

    // Shot 3 (Frame 132): Flying Pterodactyl soaring right over erupting Mount Boom!
    if r.frame == 112 {
        state.trigger_switch_dino = Some(PlayableDino::Pterodactyl);
    }
    if r.frame == 118 {
        if let Ok((mut ptf, mut p)) = player_q.single_mut() {
            let fx = world.volcano_center.x + 13.0;
            let fz = world.volcano_center.y + 22.0;
            p.altitude = 15.0;
            p.target_alt = 15.0;
            p.yaw = 0.50;
            ptf.translation = Vec3::new(fx, world.walk_y(fx, fz) + 15.0, fz);
            rig.showcase_override = Some((
                Vec3::new(fx + 5.8, ptf.translation.y + 2.8, fz + 8.5),
                Vec3::new(world.volcano_center.x, world.volcano_peak_y - 1.5, world.volcano_center.y),
            ));
        }
    }
    if r.frame == 132 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(r.out_dir.join("03_flying_pterodactyl.png")));
    }

    // Shot 4 (Frame 158): T-Rex First-Person "Dino Eyes!" POV overlooking the valley & Mount Boom!
    if r.frame == 140 {
        state.trigger_switch_dino = Some(PlayableDino::TRex);
    }
    if r.frame == 146 {
        if let Ok((mut ptf, mut p)) = player_q.single_mut() {
            ptf.translation = Vec3::new(clearing.x, cy, clearing.y);
            p.yaw = 0.16;
        }
        rig.showcase_override = None;
        rig.mode = CameraMode::DinoEyesPov;
        state.roar_anim = 0.0;
        state.bite_anim = 0.35;
        state.say("T-Rex", "DINO EYES VIEW! Look at Mount Boom right over my snout!", 5.0);
    }
    if r.frame == 158 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(r.out_dir.join("04_dino_eyes_pov.png")));
    }

    // Shot 5 (Frame 176): "Teach T-Rex!" UK Year 1 Maths Check-in Overlay!
    if r.frame == 165 {
        rig.mode = CameraMode::IslandOverview;
        rig.showcase_override = Some((
            Vec3::new(clearing.x + 6.5, cy + 5.6, clearing.y + 8.8),
            Vec3::new(clearing.x - 1.2, cy + 3.0, clearing.y - 6.0),
        ));
        learning.start_new_challenge(&mut state, &mut sound);
    }
    if r.frame == 176 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(r.out_dir.join("05_teach_trex_maths.png")));
    }

    if r.frame >= 186 {
        exit.write(AppExit::Success);
    }
}
