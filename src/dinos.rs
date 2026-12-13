use crate::audio::{DinoSound, SoundFx, VoiceClip};
use crate::learning::LearningState;
use crate::state::{AssetBank, CameraMode, CameraRig, DinoHat, GameState, PlayableDino};
use crate::textures::DinoTextures;
use crate::world::{IslandWorld, MAP_SIZE};
use crate::world_render::{
    PickupKind, SimpleParticle, SmashableBoulder, SwayPalm, WorldPickup, spawn_burst_particles,
    spawn_pickup,
};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use rand::Rng;

#[derive(Component)]
pub struct PlayerDino {
    pub species: PlayableDino,
    pub yaw: f32,
    pub speed: f32,
    pub altitude: f32,       // Used for Pterodactyl flying height above terrain!
    pub target_alt: f32,
    pub walk_phase: f32,
    pub visual_root: Entity,
    pub jaw_ent: Option<Entity>,
    pub tail_ent: Option<Entity>,
    pub left_leg: Option<Entity>,
    pub right_leg: Option<Entity>,
    pub left_wing: Option<Entity>,
    pub right_wing: Option<Entity>,
    pub neck_ent: Option<Entity>,
    pub head_ent: Option<Entity>,
    pub hat_mount: Option<Entity>,
    pub mud_overlay: Option<Entity>,
    pub current_hat: DinoHat,
    pub pov_hidden_head: Vec<Entity>,
    pub was_pov: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcDinoKind {
    Triceratops,
    Brachiosaurus,
    Stegosaurus,
    Compy,
    WildPterodactyl,
}

impl NpcDinoKind {
    pub fn display_name(self) -> &'static str {
        match self {
            NpcDinoKind::Triceratops => "Trixie the Triceratops",
            NpcDinoKind::Brachiosaurus => "Barnaby the Brachiosaurus",
            NpcDinoKind::Stegosaurus => "Spike the Stegosaurus",
            NpcDinoKind::Compy => "Little Compy",
            NpcDinoKind::WildPterodactyl => "Sky Pterodactyl",
        }
    }
}

#[derive(Component)]
pub struct NpcDino {
    pub kind: NpcDinoKind,
    pub home: Vec2,
    pub target: Vec2,
    pub yaw: f32,
    pub phase: f32,
    pub wait_timer: f32,
    pub panic_timer: f32,
    pub happy_timer: f32,
    pub befriended: bool,
    pub fly_alt: f32,
    pub tail_ent: Option<Entity>,
    pub left_wing: Option<Entity>,
    pub right_wing: Option<Entity>,
    pub head_ent: Option<Entity>,
}

#[derive(Component)]
pub struct ActiveHatVisual;

#[derive(Resource)]
pub struct DinoMaterials {
    pub trex_body: Handle<StandardMaterial>,
    pub trex_belly: Handle<StandardMaterial>,
    pub trex_stripe: Handle<StandardMaterial>,
    pub ptero_body: Handle<StandardMaterial>,
    pub ptero_wing: Handle<StandardMaterial>,
    pub ptero_beak: Handle<StandardMaterial>,
    pub tricera_body: Handle<StandardMaterial>,
    pub tricera_frill: Handle<StandardMaterial>,
    pub brachio_body: Handle<StandardMaterial>,
    pub brachio_belly: Handle<StandardMaterial>,
    pub stego_body: Handle<StandardMaterial>,
    pub stego_plate: Handle<StandardMaterial>,
    pub compy_body: Handle<StandardMaterial>,
    pub eye_white: Handle<StandardMaterial>,
    pub eye_pupil: Handle<StandardMaterial>,
    pub ivory: Handle<StandardMaterial>,
    pub mud_spots: Handle<StandardMaterial>,
    pub hat_gold: Handle<StandardMaterial>,
    pub hat_party: Handle<StandardMaterial>,
    pub hat_leaf: Handle<StandardMaterial>,
    pub hat_shades: Handle<StandardMaterial>,
}

pub fn setup_dinosaurs(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    bank: Res<AssetBank>,
    tex: Res<DinoTextures>,
    world: Res<IslandWorld>,
    state: Res<GameState>,
) {
    let mats = DinoMaterials {
        trex_body: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.66, 0.25),
            base_color_texture: Some(tex.scale_albedo.clone()),
            normal_map_texture: Some(tex.scale_normal.clone()),
            perceptual_roughness: 0.72,
            ..default()
        }),
        trex_belly: materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.88, 0.52),
            perceptual_roughness: 0.78,
            ..default()
        }),
        trex_stripe: materials.add(StandardMaterial {
            base_color: Color::srgb(0.11, 0.40, 0.14),
            perceptual_roughness: 0.75,
            ..default()
        }),
        ptero_body: materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.42, 0.16),
            base_color_texture: Some(tex.scale_albedo.clone()),
            perceptual_roughness: 0.65,
            ..default()
        }),
        ptero_wing: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.62, 0.22),
            perceptual_roughness: 0.62,
            ..default()
        }),
        ptero_beak: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.82, 0.24),
            perceptual_roughness: 0.45,
            ..default()
        }),
        tricera_body: materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.54, 0.78),
            base_color_texture: Some(tex.scale_albedo.clone()),
            normal_map_texture: Some(tex.scale_normal.clone()),
            perceptual_roughness: 0.75,
            ..default()
        }),
        tricera_frill: materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.40, 0.66),
            perceptual_roughness: 0.72,
            ..default()
        }),
        brachio_body: materials.add(StandardMaterial {
            base_color: Color::srgb(0.54, 0.38, 0.76),
            base_color_texture: Some(tex.scale_albedo.clone()),
            perceptual_roughness: 0.75,
            ..default()
        }),
        brachio_belly: materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.78, 0.94),
            perceptual_roughness: 0.80,
            ..default()
        }),
        stego_body: materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.64, 0.20),
            base_color_texture: Some(tex.scale_albedo.clone()),
            perceptual_roughness: 0.76,
            ..default()
        }),
        stego_plate: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.62, 0.42),
            perceptual_roughness: 0.58,
            ..default()
        }),
        compy_body: materials.add(StandardMaterial {
            base_color: Color::srgb(0.68, 0.86, 0.18),
            perceptual_roughness: 0.68,
            ..default()
        }),
        eye_white: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.98, 0.98),
            perceptual_roughness: 0.25,
            ..default()
        }),
        eye_pupil: materials.add(StandardMaterial {
            base_color: Color::srgb(0.05, 0.05, 0.08),
            perceptual_roughness: 0.15,
            ..default()
        }),
        ivory: materials.add(StandardMaterial {
            base_color: Color::srgb(0.97, 0.94, 0.84),
            perceptual_roughness: 0.35,
            ..default()
        }),
        mud_spots: materials.add(StandardMaterial {
            base_color: Color::srgb(0.38, 0.24, 0.12),
            perceptual_roughness: 0.65,
            ..default()
        }),
        hat_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.18),
            emissive: LinearRgba::rgb(0.45, 0.32, 0.04),
            metallic: 0.65,
            perceptual_roughness: 0.22,
            ..default()
        }),
        hat_party: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.24, 0.62),
            perceptual_roughness: 0.42,
            ..default()
        }),
        hat_leaf: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.78, 0.28),
            perceptual_roughness: 0.65,
            ..default()
        }),
        hat_shades: materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.10, 0.18),
            metallic: 0.55,
            perceptual_roughness: 0.18,
            ..default()
        }),
    };

    // Spawn the Player Dinosaur in Dino Party Clearing facing Mount Boom!
    let start_pos = world.party_clearing;
    let start_y = world.walk_y(start_pos.x, start_pos.y);
    let root = commands
        .spawn((
            Transform::from_xyz(start_pos.x, start_y, start_pos.y),
            Visibility::default(),
        ))
        .id();

    let rig = spawn_playable_visual(
        &mut commands,
        root,
        state.active_dino,
        state.hat,
        &bank,
        &mats,
    );
    commands.entity(root).insert(rig);

    // Spawn lively friendly AI dinosaurs all around the island!
    let npc_spawns = [
        // Visible right near the starting clearing so the world feels immediately ALIVE!
        (NpcDinoKind::Triceratops, world.party_clearing + Vec2::new(-11.0, -7.0)),
        (NpcDinoKind::Brachiosaurus, world.party_clearing + Vec2::new(14.5, -13.0)),
        (NpcDinoKind::Stegosaurus, world.party_clearing + Vec2::new(11.0, 9.5)),
        // Around the island biomes
        (NpcDinoKind::Triceratops, Vec2::new(56.0, 74.0)),
        (NpcDinoKind::Triceratops, Vec2::new(116.0, 92.0)),
        (NpcDinoKind::Brachiosaurus, Vec2::new(102.0, 118.0)),
        (NpcDinoKind::Brachiosaurus, Vec2::new(62.0, 114.0)),
        (NpcDinoKind::Stegosaurus, Vec2::new(52.0, 102.0)),
        (NpcDinoKind::Stegosaurus, Vec2::new(114.0, 68.0)),
        (NpcDinoKind::Stegosaurus, Vec2::new(82.0, 136.0)),
        // Packs of silly little Compsognathus (they scatter when T-Rex roars!)
        (NpcDinoKind::Compy, world.party_clearing + Vec2::new(-5.5, 5.0)),
        (NpcDinoKind::Compy, world.party_clearing + Vec2::new(-4.0, 6.2)),
        (NpcDinoKind::Compy, world.party_clearing + Vec2::new(-6.8, 6.4)),
        (NpcDinoKind::Compy, Vec2::new(92.0, 92.0)),
        (NpcDinoKind::Compy, Vec2::new(94.0, 90.5)),
        (NpcDinoKind::Compy, Vec2::new(66.0, 88.0)),
        (NpcDinoKind::Compy, Vec2::new(68.5, 89.5)),
        (NpcDinoKind::Compy, Vec2::new(108.0, 106.0)),
        // Wild soaring Pterodactyls circling high over the island & volcano!
        (NpcDinoKind::WildPterodactyl, world.volcano_center + Vec2::new(14.0, 10.0)),
        (NpcDinoKind::WildPterodactyl, world.volcano_center + Vec2::new(-16.0, -8.0)),
        (NpcDinoKind::WildPterodactyl, world.party_clearing + Vec2::new(8.0, -18.0)),
    ];

    for (i, (kind, pos2)) in npc_spawns.into_iter().enumerate() {
        spawn_npc_dino(&mut commands, kind, pos2, &world, &bank, &mats, i as f32 * 1.37);
    }

    commands.insert_resource(mats);
}

fn spawn_playable_visual(
    commands: &mut Commands,
    parent: Entity,
    species: PlayableDino,
    hat: DinoHat,
    bank: &AssetBank,
    mats: &DinoMaterials,
) -> PlayerDino {
    let visual_root = commands
        .spawn((Transform::IDENTITY, Visibility::default()))
        .id();
    commands.entity(parent).add_child(visual_root);

    let mut jaw_ent = None;
    let mut tail_ent = None;
    let mut left_leg = None;
    let mut right_leg = None;
    let mut left_wing = None;
    let mut right_wing = None;
    let mut neck_ent = None;
    let head_ent;
    let hat_mount;
    let mut mud_overlay = None;
    let mut pov_hidden_head = Vec::new();

    match species {
        PlayableDino::TRex => {
            // Chunky muscular horizontal-tilted T-Rex torso
            commands.entity(visual_root).with_children(|p| {
                // Main torso
                p.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.trex_body.clone()),
                    Transform::from_xyz(0.0, 1.85, 0.05)
                        .with_rotation(Quat::from_rotation_x(-0.22))
                        .with_scale(Vec3::new(1.55, 1.42, 2.55)),
                ));
                // Cream belly
                p.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.trex_belly.clone()),
                    Transform::from_xyz(0.0, 1.56, -0.15)
                        .with_rotation(Quat::from_rotation_x(-0.20))
                        .with_scale(Vec3::new(1.24, 0.98, 2.05)),
                ));
                // Dark emerald back stripes (classic playful T-Rex look!)
                for si in 0..4 {
                    let sz = -0.75 + si as f32 * 0.55;
                    p.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(mats.trex_stripe.clone()),
                        Transform::from_xyz(0.0, 2.48 - si as f32 * 0.08, sz)
                            .with_scale(Vec3::new(0.75, 0.24, 0.26)),
                    ));
                }
                // Hilariously TINY wiggly T-Rex arms!
                for side in [-1.0_f32, 1.0] {
                    p.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(mats.trex_body.clone()),
                        Transform::from_xyz(side * 0.68, 1.72, -1.08)
                            .with_rotation(Quat::from_euler(EulerRot::YXZ, side * 0.2, 0.45, 0.0))
                            .with_scale(Vec3::new(0.18, 0.16, 0.48)),
                    ));
                    // Two cute little ivory claws per tiny arm
                    p.spawn((
                        Mesh3d(bank.cone.clone()),
                        MeshMaterial3d(mats.ivory.clone()),
                        Transform::from_xyz(side * 0.68, 1.56, -1.28)
                            .with_rotation(Quat::from_rotation_x(2.2))
                            .with_scale(Vec3::new(0.10, 0.16, 0.10)),
                    ));
                }
            });

            // Muddy spots overlay (hidden until Rex rolls in Mud-Bath Marsh!)
            let mud = commands
                .spawn((
                    Transform::IDENTITY,
                    Visibility::Hidden,
                ))
                .with_children(|m| {
                    for &(mx, my, mz, ms) in &[
                        (0.62, 1.85, 0.15, 0.48),
                        (-0.62, 1.75, -0.25, 0.52),
                        (0.35, 2.38, 0.42, 0.45),
                        (-0.45, 1.05, 0.22, 0.44),
                        (0.45, 1.05, 0.10, 0.44),
                    ] {
                        m.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.mud_spots.clone()),
                            Transform::from_xyz(mx, my, mz).with_scale(Vec3::splat(ms)),
                            NotShadowCaster,
                        ));
                    }
                })
                .id();
            commands.entity(visual_root).add_child(mud);
            mud_overlay = Some(mud);

            // Articulated swinging Tail
            let tail = commands
                .spawn((Transform::from_xyz(0.0, 1.85, 1.15), Visibility::default()))
                .with_children(|t| {
                    t.spawn((
                        Mesh3d(bank.cone.clone()),
                        MeshMaterial3d(mats.trex_body.clone()),
                        Transform::from_xyz(0.0, -0.05, 1.45)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.92, 3.1, 0.92)),
                    ));
                })
                .id();
            commands.entity(visual_root).add_child(tail);
            tail_ent = Some(tail);

            // Powerful striding Hind Legs
            for (is_left, sx) in [(true, -0.58_f32), (false, 0.58_f32)] {
                let leg = commands
                    .spawn((Transform::from_xyz(sx, 1.35, 0.15), Visibility::default()))
                    .with_children(|l| {
                        // Muscular thigh
                        l.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.trex_body.clone()),
                            Transform::from_xyz(0.0, -0.25, 0.05)
                                .with_scale(Vec3::new(0.62, 0.98, 0.82)),
                        ));
                        // Lower shin
                        l.spawn((
                            Mesh3d(bank.cylinder.clone()),
                            MeshMaterial3d(mats.trex_body.clone()),
                            Transform::from_xyz(0.0, -0.88, 0.08)
                                .with_scale(Vec3::new(0.36, 0.85, 0.42)),
                        ));
                        // Big stomping 3-toed foot!
                        l.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(mats.trex_body.clone()),
                            Transform::from_xyz(0.0, -1.24, -0.14)
                                .with_scale(Vec3::new(0.56, 0.22, 0.84)),
                        ));
                        for toe in [-0.18_f32, 0.0, 0.18] {
                            l.spawn((
                                Mesh3d(bank.cone.clone()),
                                MeshMaterial3d(mats.ivory.clone()),
                                Transform::from_xyz(toe, -1.26, -0.58)
                                    .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
                                    .with_scale(Vec3::new(0.11, 0.24, 0.11)),
                            ));
                        }
                    })
                    .id();
                commands.entity(visual_root).add_child(leg);
                if is_left {
                    left_leg = Some(leg);
                } else {
                    right_leg = Some(leg);
                }
            }

            // Big expressive T-Rex Head + Articulated Chomping Jaw + Teeth + Hat Mount!
            let head = commands
                .spawn((Transform::from_xyz(0.0, 2.75, -1.32), Visibility::default()))
                .id();
            commands.entity(visual_root).add_child(head);

            // Skull (hidden in first-person Dino Eyes POV so it never clips the camera, while snout stays visible!)
            let skull = commands
                .spawn((
                    Mesh3d(bank.cube.clone()),
                    MeshMaterial3d(mats.trex_body.clone()),
                    Transform::from_xyz(0.0, 0.22, 0.0).with_scale(Vec3::new(1.18, 0.96, 1.15)),
                ))
                .id();
            commands.entity(head).add_child(skull);
            pov_hidden_head.push(skull);

            // Upper snout (positioned low enough to frame the bottom of Dino Eyes POV!)
            commands.entity(head).with_children(|h| {
                h.spawn((
                    Mesh3d(bank.cube.clone()),
                    MeshMaterial3d(mats.trex_body.clone()),
                    Transform::from_xyz(0.0, 0.12, -0.92).with_scale(Vec3::new(0.88, 0.48, 1.18)),
                ));
                // Cute rounded nostril bumps
                for sx in [-0.26_f32, 0.26] {
                    h.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(mats.trex_stripe.clone()),
                        Transform::from_xyz(sx, 0.36, -1.26).with_scale(Vec3::splat(0.16)),
                    ));
                }
                // Upper chunky white teeth!
                for tx in [-0.36_f32, -0.18, 0.0, 0.18, 0.36] {
                    h.spawn((
                        Mesh3d(bank.cone.clone()),
                        MeshMaterial3d(mats.ivory.clone()),
                        Transform::from_xyz(tx, -0.18, -1.22)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::PI))
                            .with_scale(Vec3::new(0.11, 0.22, 0.11)),
                    ));
                }
            });

            // Friendly Cartoon Eyes (hidden in POV)
            let eyes = commands
                .spawn((Transform::IDENTITY, Visibility::default()))
                .with_children(|e| {
                    for sx in [-0.55_f32, 0.55] {
                        e.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.eye_white.clone()),
                            Transform::from_xyz(sx, 0.44, -0.35).with_scale(Vec3::splat(0.32)),
                        ));
                        e.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.eye_pupil.clone()),
                            Transform::from_xyz(sx * 1.07, 0.45, -0.48).with_scale(Vec3::splat(0.16)),
                        ));
                    }
                })
                .id();
            commands.entity(head).add_child(eyes);
            pov_hidden_head.push(eyes);

            // Articulated Lower Jaw!
            let jaw = commands
                .spawn((Transform::from_xyz(0.0, -0.18, -0.18), Visibility::default()))
                .with_children(|j| {
                    j.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(mats.trex_belly.clone()),
                        Transform::from_xyz(0.0, -0.12, -0.62)
                            .with_scale(Vec3::new(0.84, 0.30, 1.18)),
                    ));
                    for tx in [-0.30_f32, -0.10, 0.10, 0.30] {
                        j.spawn((
                            Mesh3d(bank.cone.clone()),
                            MeshMaterial3d(mats.ivory.clone()),
                            Transform::from_xyz(tx, 0.10, -1.02)
                                .with_scale(Vec3::new(0.10, 0.18, 0.10)),
                        ));
                    }
                })
                .id();
            commands.entity(head).add_child(jaw);
            jaw_ent = Some(jaw);

            let hm = commands
                .spawn((Transform::from_xyz(0.0, 0.72, -0.05), Visibility::default()))
                .id();
            commands.entity(head).add_child(hm);
            pov_hidden_head.push(hm);
            hat_mount = Some(hm);
            head_ent = Some(head);
        }

        PlayableDino::Pterodactyl => {
            commands.entity(visual_root).with_children(|p| {
                // Sleek aerodynamic body
                p.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.ptero_body.clone()),
                    Transform::from_xyz(0.0, 0.75, 0.0).with_scale(Vec3::new(0.82, 0.74, 1.85)),
                ));
                // Tail rudder
                p.spawn((
                    Mesh3d(bank.cone.clone()),
                    MeshMaterial3d(mats.ptero_body.clone()),
                    Transform::from_xyz(0.0, 0.75, 1.25)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.36, 1.1, 0.28)),
                ));
            });

            // Wide articulated flapping wings!
            let lw = commands
                .spawn((Transform::from_xyz(-0.36, 0.85, -0.08), Visibility::default()))
                .with_children(|w| {
                    w.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(mats.ptero_wing.clone()),
                        Transform::from_xyz(-1.75, 0.0, 0.12).with_scale(Vec3::new(3.5, 0.10, 1.28)),
                    ));
                    w.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(mats.ptero_body.clone()),
                        Transform::from_xyz(-1.65, 0.05, -0.48)
                            .with_scale(Vec3::new(3.35, 0.14, 0.18)),
                    ));
                })
                .id();
            let rw = commands
                .spawn((Transform::from_xyz(0.36, 0.85, -0.08), Visibility::default()))
                .with_children(|w| {
                    w.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(mats.ptero_wing.clone()),
                        Transform::from_xyz(1.75, 0.0, 0.12).with_scale(Vec3::new(3.5, 0.10, 1.28)),
                    ));
                    w.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(mats.ptero_body.clone()),
                        Transform::from_xyz(1.65, 0.05, -0.48)
                            .with_scale(Vec3::new(3.35, 0.14, 0.18)),
                    ));
                })
                .id();
            commands.entity(visual_root).add_child(lw);
            commands.entity(visual_root).add_child(rw);
            left_wing = Some(lw);
            right_wing = Some(rw);

            // Crested Pterodactyl Head + Long Yellow Beak!
            let head = commands
                .spawn((Transform::from_xyz(0.0, 0.98, -0.95), Visibility::default()))
                .id();
            commands.entity(visual_root).add_child(head);

            let skull = commands
                .spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.ptero_body.clone()),
                    Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(0.62, 0.56, 0.78)),
                ))
                .id();
            commands.entity(head).add_child(skull);
            pov_hidden_head.push(skull);

            let crest = commands
                .spawn((
                    Mesh3d(bank.cone.clone()),
                    MeshMaterial3d(mats.ptero_body.clone()),
                    Transform::from_xyz(0.0, 0.28, 0.62)
                        .with_rotation(Quat::from_rotation_x(1.18))
                        .with_scale(Vec3::new(0.24, 1.25, 0.42)),
                ))
                .id();
            commands.entity(head).add_child(crest);
            pov_hidden_head.push(crest);

            commands.entity(head).with_children(|h| {
                // Iconic long beak (visible at bottom of Dino-Eyes POV while soaring!)
                h.spawn((
                    Mesh3d(bank.cone.clone()),
                    MeshMaterial3d(mats.ptero_beak.clone()),
                    Transform::from_xyz(0.0, -0.02, -0.95)
                        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.36, 1.55, 0.28)),
                ));
            });

            let eyes = commands
                .spawn((Transform::IDENTITY, Visibility::default()))
                .with_children(|e| {
                    for sx in [-0.28_f32, 0.28] {
                        e.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.eye_white.clone()),
                            Transform::from_xyz(sx, 0.14, -0.16).with_scale(Vec3::splat(0.22)),
                        ));
                        e.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.eye_pupil.clone()),
                            Transform::from_xyz(sx * 1.12, 0.14, -0.24).with_scale(Vec3::splat(0.11)),
                        ));
                    }
                })
                .id();
            commands.entity(head).add_child(eyes);
            pov_hidden_head.push(eyes);

            let hm = commands
                .spawn((Transform::from_xyz(0.0, 0.36, 0.0), Visibility::default()))
                .id();
            commands.entity(head).add_child(hm);
            pov_hidden_head.push(hm);
            hat_mount = Some(hm);
            head_ent = Some(head);
        }

        PlayableDino::Triceratops => {
            commands.entity(visual_root).with_children(|p| {
                // Chunky sturdy armored torso
                p.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.tricera_body.clone()),
                    Transform::from_xyz(0.0, 1.32, 0.15).with_scale(Vec3::new(1.75, 1.48, 2.75)),
                ));
            });

            // 4 sturdy animated legs (grouped front/back for cheerful gait)
            let ll = commands
                .spawn((Transform::from_xyz(-0.68, 0.95, 0.0), Visibility::default()))
                .with_children(|l| {
                    for lz in [-0.72_f32, 0.82] {
                        l.spawn((
                            Mesh3d(bank.cylinder.clone()),
                            MeshMaterial3d(mats.tricera_body.clone()),
                            Transform::from_xyz(0.0, -0.45, lz).with_scale(Vec3::new(0.48, 1.0, 0.48)),
                        ));
                    }
                })
                .id();
            let rl = commands
                .spawn((Transform::from_xyz(0.68, 0.95, 0.0), Visibility::default()))
                .with_children(|l| {
                    for lz in [-0.72_f32, 0.82] {
                        l.spawn((
                            Mesh3d(bank.cylinder.clone()),
                            MeshMaterial3d(mats.tricera_body.clone()),
                            Transform::from_xyz(0.0, -0.45, lz).with_scale(Vec3::new(0.48, 1.0, 0.48)),
                        ));
                    }
                })
                .id();
            commands.entity(visual_root).add_child(ll);
            commands.entity(visual_root).add_child(rl);
            left_leg = Some(ll);
            right_leg = Some(rl);

            let tail = commands
                .spawn((Transform::from_xyz(0.0, 1.25, 1.35), Visibility::default()))
                .with_children(|t| {
                    t.spawn((
                        Mesh3d(bank.cone.clone()),
                        MeshMaterial3d(mats.tricera_body.clone()),
                        Transform::from_xyz(0.0, -0.1, 0.85)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.75, 1.85, 0.72)),
                    ));
                })
                .id();
            commands.entity(visual_root).add_child(tail);
            tail_ent = Some(tail);

            // Iconic 3-Horned Frilled Head!
            let head = commands
                .spawn((Transform::from_xyz(0.0, 1.45, -1.35), Visibility::default()))
                .id();
            commands.entity(visual_root).add_child(head);

            let frill = commands
                .spawn((
                    Mesh3d(bank.cylinder.clone()),
                    MeshMaterial3d(mats.tricera_frill.clone()),
                    Transform::from_xyz(0.0, 0.42, 0.25)
                        .with_rotation(Quat::from_rotation_x(1.25))
                        .with_scale(Vec3::new(2.15, 0.24, 1.85)),
                ))
                .id();
            commands.entity(head).add_child(frill);
            pov_hidden_head.push(frill);

            let skull = commands
                .spawn((
                    Mesh3d(bank.cube.clone()),
                    MeshMaterial3d(mats.tricera_body.clone()),
                    Transform::from_xyz(0.0, 0.05, -0.25).with_scale(Vec3::new(1.05, 0.82, 1.15)),
                ))
                .id();
            commands.entity(head).add_child(skull);
            pov_hidden_head.push(skull);

            commands.entity(head).with_children(|h| {
                // Beak snout
                h.spawn((
                    Mesh3d(bank.cube.clone()),
                    MeshMaterial3d(mats.tricera_body.clone()),
                    Transform::from_xyz(0.0, -0.10, -0.95).with_scale(Vec3::new(0.68, 0.48, 0.65)),
                ));
                // 2 long ivory brow horns!
                for sx in [-0.42_f32, 0.42] {
                    h.spawn((
                        Mesh3d(bank.cone.clone()),
                        MeshMaterial3d(mats.ivory.clone()),
                        Transform::from_xyz(sx, 0.34, -0.92)
                            .with_rotation(Quat::from_rotation_x(-1.25))
                            .with_scale(Vec3::new(0.20, 1.35, 0.20)),
                    ));
                }
                // 1 ivory nose horn!
                h.spawn((
                    Mesh3d(bank.cone.clone()),
                    MeshMaterial3d(mats.ivory.clone()),
                    Transform::from_xyz(0.0, 0.26, -1.16)
                        .with_rotation(Quat::from_rotation_x(-0.42))
                        .with_scale(Vec3::new(0.18, 0.62, 0.18)),
                ));
            });

            let eyes = commands
                .spawn((Transform::IDENTITY, Visibility::default()))
                .with_children(|e| {
                    for sx in [-0.52_f32, 0.52] {
                        e.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.eye_white.clone()),
                            Transform::from_xyz(sx, 0.20, -0.40).with_scale(Vec3::splat(0.26)),
                        ));
                        e.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.eye_pupil.clone()),
                            Transform::from_xyz(sx * 1.08, 0.20, -0.50).with_scale(Vec3::splat(0.13)),
                        ));
                    }
                })
                .id();
            commands.entity(head).add_child(eyes);
            pov_hidden_head.push(eyes);

            let hm = commands
                .spawn((Transform::from_xyz(0.0, 0.72, -0.10), Visibility::default()))
                .id();
            commands.entity(head).add_child(hm);
            pov_hidden_head.push(hm);
            hat_mount = Some(hm);
            head_ent = Some(head);
        }

        PlayableDino::Brachiosaurus => {
            commands.entity(visual_root).with_children(|p| {
                // Sloped giant torso (tall front shoulders!)
                p.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.brachio_body.clone()),
                    Transform::from_xyz(0.0, 2.35, 0.25)
                        .with_rotation(Quat::from_rotation_x(-0.24))
                        .with_scale(Vec3::new(2.05, 1.95, 3.35)),
                ));
                p.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.brachio_belly.clone()),
                    Transform::from_xyz(0.0, 1.90, 0.15).with_scale(Vec3::new(1.55, 1.22, 2.65)),
                ));
            });

            // 4 tall pillar legs
            let ll = commands
                .spawn((Transform::from_xyz(-0.78, 1.75, 0.0), Visibility::default()))
                .with_children(|l| {
                    l.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(mats.brachio_body.clone()),
                        Transform::from_xyz(0.0, -0.78, -0.88).with_scale(Vec3::new(0.58, 1.95, 0.58)),
                    ));
                    l.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(mats.brachio_body.clone()),
                        Transform::from_xyz(0.0, -0.92, 1.05).with_scale(Vec3::new(0.54, 1.65, 0.54)),
                    ));
                })
                .id();
            let rl = commands
                .spawn((Transform::from_xyz(0.78, 1.75, 0.0), Visibility::default()))
                .with_children(|l| {
                    l.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(mats.brachio_body.clone()),
                        Transform::from_xyz(0.0, -0.78, -0.88).with_scale(Vec3::new(0.58, 1.95, 0.58)),
                    ));
                    l.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(mats.brachio_body.clone()),
                        Transform::from_xyz(0.0, -0.92, 1.05).with_scale(Vec3::new(0.54, 1.65, 0.54)),
                    ));
                })
                .id();
            commands.entity(visual_root).add_child(ll);
            commands.entity(visual_root).add_child(rl);
            left_leg = Some(ll);
            right_leg = Some(rl);

            // Sweeping long tail
            let tail = commands
                .spawn((Transform::from_xyz(0.0, 2.05, 1.65), Visibility::default()))
                .with_children(|t| {
                    t.spawn((
                        Mesh3d(bank.cone.clone()),
                        MeshMaterial3d(mats.brachio_body.clone()),
                        Transform::from_xyz(0.0, -0.35, 1.75)
                            .with_rotation(Quat::from_rotation_x(1.78))
                            .with_scale(Vec3::new(0.88, 3.85, 0.88)),
                    ));
                })
                .id();
            commands.entity(visual_root).add_child(tail);
            tail_ent = Some(tail);

            // Towering graceful Neck + Gentle Domed Head!
            let neck = commands
                .spawn((Transform::from_xyz(0.0, 2.65, -1.15), Visibility::default()))
                .with_children(|n| {
                    n.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(mats.brachio_body.clone()),
                        Transform::from_xyz(0.0, 1.55, -0.58)
                            .with_rotation(Quat::from_rotation_x(0.36))
                            .with_scale(Vec3::new(0.76, 3.65, 0.76)),
                    ));
                })
                .id();
            commands.entity(visual_root).add_child(neck);

            let head = commands
                .spawn((Transform::from_xyz(0.0, 3.15, -1.22), Visibility::default()))
                .id();
            commands.entity(neck).add_child(head);

            let skull = commands
                .spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.brachio_body.clone()),
                    Transform::from_xyz(0.0, 0.08, -0.15).with_scale(Vec3::new(0.78, 0.72, 1.08)),
                ))
                .id();
            commands.entity(head).add_child(skull);
            pov_hidden_head.push(skull);

            commands.entity(head).with_children(|h| {
                h.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.brachio_belly.clone()),
                    Transform::from_xyz(0.0, -0.04, -0.68).with_scale(Vec3::new(0.58, 0.42, 0.62)),
                ));
            });

            let eyes = commands
                .spawn((Transform::IDENTITY, Visibility::default()))
                .with_children(|e| {
                    for sx in [-0.36_f32, 0.36] {
                        e.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.eye_white.clone()),
                            Transform::from_xyz(sx, 0.16, -0.32).with_scale(Vec3::splat(0.24)),
                        ));
                        e.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.eye_pupil.clone()),
                            Transform::from_xyz(sx * 1.1, 0.16, -0.40).with_scale(Vec3::splat(0.12)),
                        ));
                    }
                })
                .id();
            commands.entity(head).add_child(eyes);
            pov_hidden_head.push(eyes);

            let hm = commands
                .spawn((Transform::from_xyz(0.0, 0.48, -0.12), Visibility::default()))
                .id();
            commands.entity(head).add_child(hm);
            pov_hidden_head.push(hm);
            hat_mount = Some(hm);
            neck_ent = Some(neck);
            head_ent = Some(head);
        }
    }

    if let Some(hm) = hat_mount {
        spawn_hat_mesh(commands, hm, hat, bank, mats);
    }

    PlayerDino {
        species,
        yaw: 0.0,
        speed: 0.0,
        altitude: if species.can_fly() { 6.5 } else { 0.0 },
        target_alt: if species.can_fly() { 6.5 } else { 0.0 },
        walk_phase: 0.0,
        visual_root,
        jaw_ent,
        tail_ent,
        left_leg,
        right_leg,
        left_wing,
        right_wing,
        neck_ent,
        head_ent,
        hat_mount,
        mud_overlay,
        current_hat: hat,
        pov_hidden_head,
        was_pov: false,
    }
}

fn spawn_hat_mesh(
    commands: &mut Commands,
    mount: Entity,
    hat: DinoHat,
    bank: &AssetBank,
    mats: &DinoMaterials,
) {
    if hat == DinoHat::None {
        return;
    }
    let holder = commands
        .spawn((Transform::IDENTITY, Visibility::default(), ActiveHatVisual))
        .with_children(|h| match hat {
            DinoHat::None => {}
            DinoHat::LeafCrown => {
                for i in 0..6 {
                    let a = i as f32 * std::f32::consts::TAU / 6.0;
                    h.spawn((
                        Mesh3d(bank.cone.clone()),
                        MeshMaterial3d(mats.hat_leaf.clone()),
                        Transform::from_xyz(a.cos() * 0.42, 0.16, a.sin() * 0.42)
                            .with_rotation(Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.28))
                            .with_scale(Vec3::new(0.28, 0.45, 0.18)),
                        NotShadowCaster,
                    ));
                }
            }
            DinoHat::PartyHat => {
                h.spawn((
                    Mesh3d(bank.cone.clone()),
                    MeshMaterial3d(mats.hat_party.clone()),
                    Transform::from_xyz(0.0, 0.42, 0.0).with_scale(Vec3::new(0.68, 0.96, 0.68)),
                    NotShadowCaster,
                ));
                h.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.hat_gold.clone()),
                    Transform::from_xyz(0.0, 0.92, 0.0).with_scale(Vec3::splat(0.26)),
                    NotShadowCaster,
                ));
            }
            DinoHat::GoldCrown => {
                h.spawn((
                    Mesh3d(bank.cylinder.clone()),
                    MeshMaterial3d(mats.hat_gold.clone()),
                    Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::new(0.84, 0.24, 0.84)),
                    NotShadowCaster,
                ));
                for i in 0..5 {
                    let a = i as f32 * std::f32::consts::TAU / 5.0;
                    h.spawn((
                        Mesh3d(bank.cone.clone()),
                        MeshMaterial3d(mats.hat_gold.clone()),
                        Transform::from_xyz(a.cos() * 0.34, 0.38, a.sin() * 0.34)
                            .with_scale(Vec3::new(0.20, 0.42, 0.20)),
                        NotShadowCaster,
                    ));
                }
            }
            DinoHat::VolcanoHelmet => {
                h.spawn((
                    Mesh3d(bank.cone.clone()),
                    MeshMaterial3d(bank.mat_volcanic_rock.clone()),
                    Transform::from_xyz(0.0, 0.28, 0.0).with_scale(Vec3::new(0.95, 0.62, 0.95)),
                    NotShadowCaster,
                ));
                h.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(bank.mat_lava_glow.clone()),
                    Transform::from_xyz(0.0, 0.58, 0.0).with_scale(Vec3::splat(0.32)),
                    NotShadowCaster,
                ));
            }
            DinoHat::StarShades => {
                for sx in [-0.36_f32, 0.36] {
                    h.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(mats.hat_shades.clone()),
                        Transform::from_xyz(sx, -0.26, -0.58).with_scale(Vec3::new(0.42, 0.24, 0.12)),
                        NotShadowCaster,
                    ));
                }
                h.spawn((
                    Mesh3d(bank.cube.clone()),
                    MeshMaterial3d(mats.hat_gold.clone()),
                    Transform::from_xyz(0.0, -0.24, -0.58).with_scale(Vec3::new(0.32, 0.08, 0.10)),
                    NotShadowCaster,
                ));
            }
        })
        .id();
    commands.entity(mount).add_child(holder);
}

fn spawn_npc_dino(
    commands: &mut Commands,
    kind: NpcDinoKind,
    pos2: Vec2,
    world: &IslandWorld,
    bank: &AssetBank,
    mats: &DinoMaterials,
    phase: f32,
) {
    let fly_alt = if kind == NpcDinoKind::WildPterodactyl {
        13.5 + (phase * 2.1).sin().abs() * 5.0
    } else {
        0.0
    };
    let y = world.walk_y(pos2.x, pos2.y) + fly_alt;
    let root = commands
        .spawn((Transform::from_xyz(pos2.x, y, pos2.y), Visibility::default()))
        .id();

    let mut tail_ent = None;
    let mut left_wing = None;
    let mut right_wing = None;
    let mut head_ent = None;

    match kind {
        NpcDinoKind::Stegosaurus => {
            commands.entity(root).with_children(|p| {
                // Arched golden torso
                p.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.stego_body.clone()),
                    Transform::from_xyz(0.0, 1.25, 0.0).with_scale(Vec3::new(1.55, 1.48, 2.65)),
                ));
                // 4 legs
                for (lx, lz) in [(-0.58, -0.68), (0.58, -0.68), (-0.58, 0.72), (0.58, 0.72)] {
                    p.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(mats.stego_body.clone()),
                        Transform::from_xyz(lx, 0.52, lz).with_scale(Vec3::new(0.42, 1.04, 0.42)),
                    ));
                }
                // Iconic double row of emerald diamond back plates!
                for pi in 0..6 {
                    let pz = -0.95 + pi as f32 * 0.42;
                    let arch = 1.0 - ((pi as f32 - 2.5) / 3.2).powi(2);
                    for sx in [-0.20_f32, 0.20] {
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(mats.stego_plate.clone()),
                            Transform::from_xyz(sx, 1.98 + arch * 0.36, pz)
                                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_4))
                                .with_scale(Vec3::new(0.12, 0.54, 0.54)),
                        ));
                    }
                }
            });
            let head = commands
                .spawn((Transform::from_xyz(0.0, 1.12, -1.48), Visibility::default()))
                .with_children(|h| {
                    h.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(mats.stego_body.clone()),
                        Transform::from_scale(Vec3::new(0.65, 0.52, 0.92)),
                    ));
                    for sx in [-0.28_f32, 0.28] {
                        h.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.eye_white.clone()),
                            Transform::from_xyz(sx, 0.12, -0.20).with_scale(Vec3::splat(0.18)),
                        ));
                        h.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(mats.eye_pupil.clone()),
                            Transform::from_xyz(sx * 1.12, 0.12, -0.26).with_scale(Vec3::splat(0.09)),
                        ));
                    }
                })
                .id();
            commands.entity(root).add_child(head);
            head_ent = Some(head);

            let tail = commands
                .spawn((Transform::from_xyz(0.0, 1.15, 1.25), Visibility::default()))
                .with_children(|t| {
                    t.spawn((
                        Mesh3d(bank.cone.clone()),
                        MeshMaterial3d(mats.stego_body.clone()),
                        Transform::from_xyz(0.0, -0.05, 0.95)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.62, 2.0, 0.62)),
                    ));
                    // 4 iconic ivory tail spikes (thagomizer!)
                    for &(sx, sz) in &[(-0.35, 1.35), (0.35, 1.35), (-0.28, 1.65), (0.28, 1.65)] {
                        t.spawn((
                            Mesh3d(bank.cone.clone()),
                            MeshMaterial3d(mats.ivory.clone()),
                            Transform::from_xyz(sx, 0.15, sz)
                                .with_rotation(Quat::from_rotation_z(if sx < 0.0 { 0.7 } else { -0.7 }))
                                .with_scale(Vec3::new(0.12, 0.56, 0.12)),
                        ));
                    }
                })
                .id();
            commands.entity(root).add_child(tail);
            tail_ent = Some(tail);
        }

        NpcDinoKind::Compy => {
            commands.entity(root).with_children(|p| {
                // Cute tiny zippy lime-yellow dino!
                p.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.compy_body.clone()),
                    Transform::from_xyz(0.0, 0.48, 0.0).with_scale(Vec3::new(0.38, 0.36, 0.68)),
                ));
                for sx in [-0.14_f32, 0.14] {
                    p.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(mats.compy_body.clone()),
                        Transform::from_xyz(sx, 0.22, 0.0).with_scale(Vec3::new(0.11, 0.44, 0.11)),
                    ));
                }
                p.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(mats.compy_body.clone()),
                    Transform::from_xyz(0.0, 0.74, -0.36).with_scale(Vec3::new(0.32, 0.28, 0.42)),
                ));
                for sx in [-0.14_f32, 0.14] {
                    p.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(mats.eye_white.clone()),
                        Transform::from_xyz(sx, 0.78, -0.44).with_scale(Vec3::splat(0.12)),
                    ));
                    p.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(mats.eye_pupil.clone()),
                        Transform::from_xyz(sx * 1.1, 0.78, -0.49).with_scale(Vec3::splat(0.06)),
                    ));
                }
                p.spawn((
                    Mesh3d(bank.cone.clone()),
                    MeshMaterial3d(mats.compy_body.clone()),
                    Transform::from_xyz(0.0, 0.50, 0.62)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.16, 0.92, 0.16)),
                ));
            });
        }

        NpcDinoKind::Triceratops => {
            let tmp = spawn_playable_visual(
                commands,
                root,
                PlayableDino::Triceratops,
                DinoHat::None,
                bank,
                mats,
            );
            tail_ent = tmp.tail_ent;
            head_ent = tmp.head_ent;
        }
        NpcDinoKind::Brachiosaurus => {
            let tmp = spawn_playable_visual(
                commands,
                root,
                PlayableDino::Brachiosaurus,
                DinoHat::None,
                bank,
                mats,
            );
            tail_ent = tmp.tail_ent;
            head_ent = tmp.head_ent;
        }
        NpcDinoKind::WildPterodactyl => {
            let tmp = spawn_playable_visual(
                commands,
                root,
                PlayableDino::Pterodactyl,
                DinoHat::None,
                bank,
                mats,
            );
            left_wing = tmp.left_wing;
            right_wing = tmp.right_wing;
            head_ent = tmp.head_ent;
        }
    }

    commands.entity(root).insert(NpcDino {
        kind,
        home: pos2,
        target: pos2,
        yaw: phase,
        phase,
        wait_timer: 1.5,
        panic_timer: 0.0,
        happy_timer: 0.0,
        befriended: false,
        fly_alt,
        tail_ent,
        left_wing,
        right_wing,
        head_ent,
    });
}

#[derive(SystemParam)]
pub struct WorldInteractQueries<'w, 's> {
    pub child_tf_q: Query<'w, 's, &'static mut Transform, (Without<PlayerDino>, Without<NpcDino>)>,
    pub vis_q: Query<'w, 's, &'static mut Visibility, Without<WorldPickup>>,
    pub hat_visuals: Query<'w, 's, Entity, With<ActiveHatVisual>>,
    pub palms: Query<'w, 's, &'static mut SwayPalm>,
    pub pickups: Query<'w, 's, (&'static mut WorldPickup, &'static mut Visibility), Without<PlayerDino>>,
    pub boulders: Query<'w, 's, &'static mut SmashableBoulder>,
    pub npcs: Query<'w, 's, (&'static Transform, &'static mut NpcDino), Without<PlayerDino>>,
}

#[allow(clippy::too_many_arguments)]
pub fn update_player_dino(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    world: Res<IslandWorld>,
    bank: Res<AssetBank>,
    mats: Res<DinoMaterials>,
    mut state: ResMut<GameState>,
    mut rig: ResMut<CameraRig>,
    mut sound: ResMut<DinoSound>,
    mut learning: ResMut<LearningState>,
    mut player_q: Query<(Entity, &mut Transform, &mut PlayerDino)>,
    mut wq: WorldInteractQueries,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    let Ok((player_ent, mut p_tf, mut player)) = player_q.single_mut() else {
        return;
    };

    // Pause movement smoothly while "Teach Rex!" math card is open
    if learning.active_challenge.is_some() {
        return;
    }

    // 1. Handle Switching Playable Dinosaur (1-4 keys or bottom HUD buttons!)
    if keys.just_pressed(KeyCode::Digit1) {
        state.trigger_switch_dino = Some(PlayableDino::TRex);
    } else if keys.just_pressed(KeyCode::Digit2) {
        state.trigger_switch_dino = Some(PlayableDino::Pterodactyl);
    } else if keys.just_pressed(KeyCode::Digit3) {
        state.trigger_switch_dino = Some(PlayableDino::Triceratops);
    } else if keys.just_pressed(KeyCode::Digit4) {
        state.trigger_switch_dino = Some(PlayableDino::Brachiosaurus);
    }

    if let Some(next_species) = state.trigger_switch_dino.take() {
        if next_species != player.species {
            let old_vis = player.visual_root;
            commands.entity(old_vis).despawn();
            let old_yaw = player.yaw;
            let new_rig = spawn_playable_visual(
                &mut commands,
                player_ent,
                next_species,
                state.hat,
                &bank,
                &mats,
            );
            *player = new_rig;
            player.yaw = old_yaw;
            state.active_dino = next_species;
            state.charge_timer = 0.0;

            // Confetti sparkle burst when transforming into another dinosaur!
            spawn_burst_particles(
                &mut commands,
                bank.sphere.clone(),
                &bank.mat_confetti,
                p_tf.translation + Vec3::Y * 1.8,
                16,
                5.8,
                6.5,
                8.5,
                0.35,
                0.10,
                0.85,
            );
            sound.play_sfx(SoundFx::Sparkle);
            let (line, clip) = match next_species {
                PlayableDino::TRex => (
                    "ROOAAR! I am T-Rex! The loudest roarer on the island!",
                    VoiceClip::SwitchTrex,
                ),
                PlayableDino::Pterodactyl => (
                    "WHEEE! I am Pterodactyl! Press SPACE to flap high over Mount Boom!",
                    VoiceClip::SwitchPtero,
                ),
                PlayableDino::Triceratops => (
                    "Triceratops ready! Press SPACE to CHARGE and bowl boulders!",
                    VoiceClip::SwitchTricera,
                ),
                PlayableDino::Brachiosaurus => (
                    "Hello down there! I am Brachiosaurus, the tallest tree muncher!",
                    VoiceClip::SwitchBrachio,
                ),
            };
            state.say(next_species.name(), line, 4.2);
            sound.play_voice(clip);
        }
    }

    // Sync wearable 3D Hat whenever kid switches hats!
    if player.current_hat != state.hat {
        player.current_hat = state.hat;
        for he in &wq.hat_visuals {
            commands.entity(he).despawn();
        }
        if let Some(hm) = player.hat_mount {
            spawn_hat_mesh(&mut commands, hm, state.hat, &bank, &mats);
        }
    }

    // Toggle head-skull visibility cleanly for Dino Eyes POV so the camera never clips inside the skull!
    let is_pov = rig.mode == CameraMode::DinoEyesPov;
    if is_pov != player.was_pov {
        player.was_pov = is_pov;
        let vis_val = if is_pov {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        for &he in &player.pov_hidden_head {
            if let Ok(mut v) = wq.vis_q.get_mut(he) {
                *v = vis_val;
            }
        }
    }

    // Show/hide funny mud spots on T-Rex!
    if let Some(mud_e) = player.mud_overlay {
        if let Ok(mut mv) = wq.vis_q.get_mut(mud_e) {
            *mv = if state.muddiness > 0.25 {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }

    // Tick timers & gentle dino needs
    state.action_cooldown = (state.action_cooldown - dt).max(0.0);
    state.stomp_cooldown = (state.stomp_cooldown - dt).max(0.0);
    state.bite_anim = (state.bite_anim - dt).max(0.0);
    state.roar_anim = (state.roar_anim - dt).max(0.0);
    state.stomp_anim = (state.stomp_anim - dt).max(0.0);
    state.charge_timer = (state.charge_timer - dt).max(0.0);
    state.chili_zoomies = (state.chili_zoomies - dt).max(0.0);
    state.bonk_giggle = (state.bonk_giggle - dt).max(0.0);
    state.need_comment_cooldown = (state.need_comment_cooldown - dt).max(0.0);
    state.idle_chat_timer -= dt;

    // Gentle, fun tummy & thirst tick (never stressful — takes ~3 minutes to get hungry!)
    state.tummy = (state.tummy - dt * 0.42).max(12.0);
    state.thirst = (state.thirst - dt * 0.34).max(12.0);

    if state.need_comment_cooldown <= 0.0 {
        if state.tummy < 30.0 {
            state.need_comment_cooldown = 26.0;
            state.say(
                player.species.name(),
                "*Grrrumble!* Uh-oh, my tummy is singing! Let's chomp some juicy melons!",
                4.2,
            );
            sound.play_sfx(SoundFx::TummyRumble);
            sound.play_voice(VoiceClip::TummyRumble);
        } else if state.thirst < 30.0 {
            state.need_comment_cooldown = 26.0;
            state.say(
                player.species.name(),
                "Ooh, I'm super thirsty! Let's find a sparkling pond for a big SLURP!",
                4.2,
            );
            sound.play_voice(VoiceClip::Thirsty);
        }
    }

    if state.idle_chat_timer <= 0.0 && state.speech.is_none() {
        state.idle_chat_timer = 38.0;
        if player.species == PlayableDino::TRex {
            state.say(
                "T-Rex",
                "Hehe! My arms are too tiny to scratch my nose! Good thing I can stomp!",
                4.4,
            );
            sound.play_voice(VoiceClip::TinyArmsJoke);
        }
    }

    // 2. Dual Kid-Proof Movement: Arrow Keys / WASD OR Click-to-Walk!
    let mut move_dir = Vec2::ZERO;
    let cam_forward = if rig.mode == CameraMode::DinoEyesPov || rig.mode == CameraMode::ChaseCam {
        Vec2::new(-player.yaw.sin(), -player.yaw.cos())
    } else {
        Vec2::new(-rig.yaw.sin(), -rig.yaw.cos())
    };
    let cam_right = Vec2::new(-cam_forward.y, cam_forward.x);

    let key_up = keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp);
    let key_down = keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown);
    let key_left = keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft);
    let key_right = keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight);

    if rig.mode == CameraMode::DinoEyesPov || rig.mode == CameraMode::ChaseCam {
        // Intuitive steering in Chase / Dino-Eyes POV: Left/Right turns your dino, Up runs forward!
        let turn_speed = 2.35;
        if key_left {
            player.yaw += turn_speed * dt;
            state.click_move_target = None;
        }
        if key_right {
            player.yaw -= turn_speed * dt;
            state.click_move_target = None;
        }
        if key_up {
            move_dir += Vec2::new(-player.yaw.sin(), -player.yaw.cos());
            state.click_move_target = None;
        }
        if key_down {
            move_dir -= Vec2::new(-player.yaw.sin(), -player.yaw.cos()) * 0.65;
            state.click_move_target = None;
        }
    } else {
        // Intuitive screen-relative steering in Island Overview!
        if key_up {
            move_dir += cam_forward;
        }
        if key_down {
            move_dir -= cam_forward;
        }
        if key_left {
            move_dir -= cam_right;
        }
        if key_right {
            move_dir += cam_right;
        }
        if move_dir.length_squared() > 0.001 {
            state.click_move_target = None;
        }
    }

    // Click-to-move auto-trot/fly!
    if move_dir.length_squared() < 0.001 {
        if let Some(target2) = state.click_move_target {
            let cur2 = Vec2::new(p_tf.translation.x, p_tf.translation.z);
            let diff = target2 - cur2;
            if diff.length() < 1.35 {
                state.click_move_target = None;
            } else {
                move_dir = diff.normalize();
            }
        }
    }

    // Triceratops Charge auto-burst forward!
    if state.charge_timer > 0.0 {
        move_dir = Vec2::new(-player.yaw.sin(), -player.yaw.cos());
    }

    // Calculate speed (with hilarious spicy volcano chili ZOOMIES!)
    let mut base_speed = player.species.speed();
    if state.chili_zoomies > 0.0 {
        base_speed *= 1.82;
        if (t * 25.0) as u32 % 4 == 0 {
            commands.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(bank.mat_spark.clone()),
                Transform::from_translation(p_tf.translation + Vec3::Y * 1.4)
                    .with_scale(Vec3::splat(0.32)),
                NotShadowCaster,
                SimpleParticle {
                    vel: Vec3::new(0.0, 2.5, 0.0),
                    gravity: 2.0,
                    age: 0.0,
                    lifetime: 0.42,
                    start_scale: 0.34,
                    end_scale: 0.04,
                },
            ));
        }
    }
    if state.charge_timer > 0.0 {
        base_speed *= 1.95;
    }

    if move_dir.length_squared() > 0.001 {
        let dir = move_dir.normalize();
        // Smoothly face movement direction (except reverse in POV)
        if !(key_down && (rig.mode == CameraMode::DinoEyesPov || rig.mode == CameraMode::ChaseCam))
        {
            let desired_yaw = (-dir.x).atan2(-dir.y);
            player.yaw = lerp_angle(player.yaw, desired_yaw, (dt * 9.5).min(1.0));
        }

        let next_x = (p_tf.translation.x + dir.x * base_speed * dt).clamp(6.0, (MAP_SIZE - 6) as f32);
        let next_z = (p_tf.translation.z + dir.y * base_speed * dt).clamp(6.0, (MAP_SIZE - 6) as f32);

        if player.species.can_fly() || world.is_walkable(next_x, next_z) {
            p_tf.translation.x = next_x;
            p_tf.translation.z = next_z;
            player.speed = base_speed;
        } else {
            // Slide along shoreline gently so a 6yo never gets stuck on a boundary!
            if world.is_walkable(next_x, p_tf.translation.z) {
                p_tf.translation.x = next_x;
            } else if world.is_walkable(p_tf.translation.x, next_z) {
                p_tf.translation.z = next_z;
            }
            player.speed = base_speed * 0.3;
        }
    } else {
        player.speed *= (1.0 - dt * 10.0).max(0.0);
    }

    // 3. Flying Altitude Control for Pterodactyl!
    if player.species.can_fly() {
        if keys.pressed(KeyCode::Space) || state.trigger_action {
            player.target_alt = (player.target_alt + 14.0 * dt).clamp(1.2, 24.0);
            if keys.just_pressed(KeyCode::Space) || state.trigger_action {
                state.trigger_action = false;
                sound.play_sfx(SoundFx::WingFlap);
                if player.target_alt > 13.0 && state.action_cooldown <= 0.0 {
                    state.action_cooldown = 4.0;
                    state.say(
                        "Pterodactyl",
                        "UP, UP, AND AWAY! Look how tiny the palm trees look!",
                        3.5,
                    );
                    sound.play_voice(VoiceClip::FlyUp);
                }
            }
        }
        if keys.pressed(KeyCode::ShiftLeft)
            || keys.pressed(KeyCode::KeyF)
            || keys.pressed(KeyCode::KeyC)
            || state.trigger_stomp
        {
            state.trigger_stomp = false;
            player.target_alt = (player.target_alt - 13.0 * dt).clamp(0.8, 24.0);
        }
        // Keep safe warm breeze hover when idle so a 6yo never crashes into lava!
        let min_clear = if Vec2::new(p_tf.translation.x, p_tf.translation.z)
            .distance(world.volcano_center)
            < 12.0
        {
            5.5
        } else {
            0.8
        };
        player.target_alt = player.target_alt.max(min_clear);
        player.altitude += (player.target_alt - player.altitude) * (dt * 4.5).min(1.0);
        let ground_y = world.walk_y(p_tf.translation.x, p_tf.translation.z).max(0.4);
        let hover_bob = (t * 2.8).sin() * 0.32;
        p_tf.translation.y = ground_y + player.altitude + hover_bob;
    } else {
        player.altitude = 0.0;
        let ground_y = world.walk_y(p_tf.translation.x, p_tf.translation.z);
        // Cute bounce during stomp or bonk giggle!
        let bounce = if state.stomp_anim > 0.0 {
            (state.stomp_anim / 0.45 * std::f32::consts::PI).sin() * 0.95
        } else if state.bonk_giggle > 2.0 {
            ((state.bonk_giggle - 2.0) / 0.6 * std::f32::consts::PI).sin() * 0.7
        } else {
            0.0
        };
        p_tf.translation.y = ground_y + bounce;
    }

    p_tf.rotation = Quat::from_rotation_y(player.yaw);

    // 4. Environmental Comedy: Mud-Bath Marsh & Water Washing!
    let pos2 = Vec2::new(p_tf.translation.x, p_tf.translation.z);
    if !player.species.can_fly() {
        if world.is_in_mud(pos2) {
            if state.muddiness < 0.3 && player.speed > 1.0 {
                state.muddiness = 1.0;
                state.say(
                    player.species.name(),
                    "SPLISH SPLASH! Haha, now I'm a spotty muddy dinosaur!",
                    3.8,
                );
                state.popup(p_tf.translation + Vec3::Y * 3.0, "MUDDY DINO!", [165, 110, 62]);
                sound.play_sfx(SoundFx::Splash);
                sound.play_voice(VoiceClip::MudBath);
                spawn_burst_particles(
                    &mut commands,
                    bank.sphere.clone(),
                    &[bank.mat_mud_splash.clone()],
                    p_tf.translation + Vec3::Y * 0.5,
                    12,
                    4.5,
                    6.0,
                    12.0,
                    0.35,
                    0.12,
                    0.65,
                );
            }
        } else if world.height_at(pos2.x, pos2.y) < 0.08 && state.muddiness > 0.2 {
            state.muddiness = 0.0;
            state.say(
                player.species.name(),
                "SPLASH! Squeaky clean and shiny again!",
                3.2,
            );
            state.popup(p_tf.translation + Vec3::Y * 3.0, "SQUEAKY CLEAN!", [95, 225, 255]);
            sound.play_sfx(SoundFx::Splash);
            sound.play_voice(VoiceClip::WashClean);
            spawn_burst_particles(
                &mut commands,
                bank.sphere.clone(),
                &[bank.mat_water_splash.clone(), bank.mat_bubble.clone()],
                p_tf.translation + Vec3::Y * 0.6,
                14,
                5.0,
                6.5,
                9.5,
                0.35,
                0.15,
                0.75,
            );
        }
    }

    // 5. Special Actions: SPACE (Roar / Charge / Mega-Stomp) & F (Stomp) & E (Eat/Drink)!
    let pressed_action = (keys.just_pressed(KeyCode::Space) || state.trigger_action)
        && !player.species.can_fly();
    let pressed_stomp = (keys.just_pressed(KeyCode::KeyF) || state.trigger_stomp)
        && !player.species.can_fly();
    let pressed_eat = keys.just_pressed(KeyCode::KeyE) || state.trigger_eat_drink;
    state.trigger_action = false;
    state.trigger_stomp = false;
    state.trigger_eat_drink = false;

    if pressed_action && state.action_cooldown <= 0.0 {
        state.action_cooldown = 1.4;
        state.roar_anim = 0.9;
        state.roars_count += 1;

        match player.species {
            PlayableDino::TRex => {
                rig.shake_intensity = 0.34;
                sound.play_sfx(SoundFx::TrexRoar);

                // Shake nearby palm trees and drop juicy bonus melons!
                let mut dropped_fruit = 0;
                for mut palm in &mut wq.palms {
                    if palm.pos.distance(pos2) < 15.0 {
                        palm.shake_timer = 1.15;
                        if palm.has_fruit && dropped_fruit < 2 {
                            palm.has_fruit = false;
                            dropped_fruit += 1;
                            let drop_p = palm.pos + Vec2::new(1.6, 1.2);
                            spawn_pickup(&mut commands, &world, &bank, drop_p, PickupKind::Melon, t);
                        }
                    }
                }

                // Scatter tiny Compsognathus & cheer up big dino friends!
                for (ntf, mut npc) in &mut wq.npcs {
                    let np2 = Vec2::new(ntf.translation.x, ntf.translation.z);
                    if np2.distance(pos2) < 18.0 {
                        if npc.kind == NpcDinoKind::Compy {
                            npc.panic_timer = 3.5;
                        } else {
                            npc.happy_timer = 3.2;
                            if !npc.befriended {
                                npc.befriended = true;
                                state.friends_cheered += 1;
                                state.stars += 1;
                                state.popup(
                                    ntf.translation + Vec3::Y * 3.0,
                                    format!("{} LOVES YOU!", npc.kind.display_name()),
                                    [255, 224, 72],
                                );
                                sound.play_voice(VoiceClip::FriendHappy);
                            }
                        }
                    }
                }

                if world.is_in_echo_canyon(pos2) {
                    state.popup(p_tf.translation + Vec3::Y * 3.4, "ROOAAAR... roar... roar!", [255, 210, 80]);
                    state.say("T-Rex", "ROOOAAAR! Whoa! Echo Canyon copied my roar!", 3.6);
                    sound.play_voice(VoiceClip::RoarEcho);
                } else {
                    state.popup(p_tf.translation + Vec3::Y * 3.4, "ROOOAAAR!!", [255, 220, 64]);
                    if state.roars_count % 3 == 1 {
                        state.say("T-Rex", "ROOOAAAR! Haha, did you see those little dinos jump?", 3.4);
                        sound.play_voice(VoiceClip::RoarFun);
                    }
                }
            }

            PlayableDino::Triceratops => {
                state.charge_timer = 1.05;
                rig.shake_intensity = 0.25;
                sound.play_sfx(SoundFx::Charge);
                state.popup(p_tf.translation + Vec3::Y * 2.8, "TURBO CHARGE!!", [96, 200, 255]);
                state.say("Triceratops", "CHARGE! KABOOM! Boulders go flying!", 3.2);
                sound.play_voice(VoiceClip::ChargeFun);
            }

            PlayableDino::Brachiosaurus => {
                state.stomp_anim = 0.55;
                rig.shake_intensity = 0.45;
                sound.play_sfx(SoundFx::Stomp);
                // Shake EVERY palm tree in a huge radius and rain melons down!
                let mut rained = 0;
                for mut palm in &mut wq.palms {
                    if palm.pos.distance(pos2) < 22.0 {
                        palm.shake_timer = 1.4;
                        if rained < 3 {
                            rained += 1;
                            let drop_p = palm.pos + Vec2::new(1.8, -1.2);
                            spawn_pickup(&mut commands, &world, &bank, drop_p, PickupKind::Melon, t);
                        }
                    }
                }
                state.popup(p_tf.translation + Vec3::Y * 5.8, "MEGA STOMP!!", [200, 145, 255]);
                state.say("Brachiosaurus", "Mmm, the top leaves are always the tastiest!", 3.6);
                sound.play_voice(VoiceClip::TallSnack);
            }

            PlayableDino::Pterodactyl => {}
        }
    }

    // Ground STOMP (F key or Stomp button) — splashes huge fountains, bowls boulders, shakes ground!
    if pressed_stomp && state.stomp_cooldown <= 0.0 {
        state.stomp_cooldown = 0.9;
        state.stomp_anim = 0.45;
        rig.shake_intensity = 0.36;
        sound.play_sfx(SoundFx::Stomp);
        state.popup(p_tf.translation + Vec3::Y * 3.0, "STOMP!!", [255, 195, 65]);

        let splash_mat = if world.is_in_mud(pos2) {
            bank.mat_mud_splash.clone()
        } else if world.height_at(pos2.x, pos2.y) < 0.25 {
            sound.play_sfx(SoundFx::Splash);
            bank.mat_water_splash.clone()
        } else {
            bank.mat_smoke.clone()
        };
        spawn_burst_particles(
            &mut commands,
            bank.sphere.clone(),
            &[splash_mat],
            p_tf.translation + Vec3::Y * 0.4,
            14,
            6.2,
            7.2,
            13.0,
            0.48,
            0.14,
            0.75,
        );
        // Kick nearby smashable boulders flying!
        for mut b in &mut wq.boulders {
            let d = b.pos - pos2;
            if d.length() < 7.5 && d.length() > 0.05 {
                b.vel = d.normalize() * 14.5;
                sound.play_sfx(SoundFx::Boing);
            }
        }
        if state.roars_count % 4 == 2 {
            sound.play_voice(VoiceClip::StompFun);
        }
    }

    // Triceratops or running bump knocks SmashableBoulders rolling playfully!
    for mut b in &mut wq.boulders {
        let d = b.pos - pos2;
        let hit_dist = b.radius + 1.85;
        if d.length() < hit_dist && d.length() > 0.01 && !player.species.can_fly() {
            let power = if state.charge_timer > 0.0 { 22.0 } else { 9.5 };
            b.vel = d.normalize() * power;
            sound.play_sfx(SoundFx::Boing);
            state.popup(
                Vec3::new(b.pos.x, world.walk_y(b.pos.x, b.pos.y) + 2.0, b.pos.y),
                "BOWLED IT!",
                [255, 224, 96],
            );
        }
    }

    // 6. Auto-Chomp / Collect Pickups (just walk or swoop near them, OR press E!)
    let collect_radius = if player.species.can_fly() { 4.2 } else { 2.85 };
    for (mut pickup, mut pvis) in &mut wq.pickups {
        if !pickup.active {
            continue;
        }
        let dist3 = p_tf.translation.distance(pickup.base_pos);
        let dist2 = pos2.distance(Vec2::new(pickup.base_pos.x, pickup.base_pos.z));
        let hit = if player.species.can_fly() {
            dist3 < collect_radius
        } else {
            dist2 < collect_radius
        };
        if !hit {
            continue;
        }

        pickup.active = false;
        *pvis = Visibility::Hidden;
        state.bite_anim = 0.48;

        match pickup.kind {
            PickupKind::Melon | PickupKind::BerryBush => {
                pickup.respawn_timer = 26.0;
                state.tummy = (state.tummy + 28.0).min(100.0);
                state.melons_eaten += 1;
                sound.play_sfx(SoundFx::Chomp);
                state.popup(pickup.base_pos + Vec3::Y * 1.4, "CHOMP! YUM!", [110, 245, 110]);
                if state.melons_eaten % 3 == 1 {
                    state.say(player.species.name(), "Chomp chomp! Delicious! Best snack ever!", 3.0);
                    sound.play_voice(VoiceClip::ChompYum);
                }
                spawn_burst_particles(
                    &mut commands,
                    bank.sphere.clone(),
                    &[bank.mat_melon.clone(), bank.mat_berry.clone()],
                    pickup.base_pos + Vec3::Y * 0.4,
                    8,
                    4.0,
                    5.0,
                    12.0,
                    0.26,
                    0.06,
                    0.55,
                );
            }
            PickupKind::VolcanoChili => {
                pickup.respawn_timer = 32.0;
                state.tummy = (state.tummy + 18.0).min(100.0);
                state.chili_zoomies = 6.5;
                sound.play_sfx(SoundFx::Chomp);
                sound.play_sfx(SoundFx::Sparkle);
                state.popup(pickup.base_pos + Vec3::Y * 1.6, "SPICY ZOOMIES!!", [255, 92, 36]);
                state.say(
                    player.species.name(),
                    "WHOA!! Spicy volcano pepper! SUPER DINO ZOOMIES!",
                    3.6,
                );
                sound.play_voice(VoiceClip::ChiliSpicy);
            }
            PickupKind::GoldenEgg => {
                pickup.respawn_timer = 180.0;
                state.golden_eggs += 1;
                state.stars += 2;
                sound.play_sfx(SoundFx::Sparkle);
                state.popup(pickup.base_pos + Vec3::Y * 1.8, "GOLDEN DINO EGG!!", [255, 224, 52]);
                spawn_burst_particles(
                    &mut commands,
                    bank.sphere.clone(),
                    &bank.mat_confetti,
                    pickup.base_pos + Vec3::Y * 0.8,
                    18,
                    6.2,
                    8.5,
                    10.0,
                    0.35,
                    0.08,
                    1.0,
                );
                if state.golden_eggs % 2 == 0 {
                    if let Some(new_hat) = state.unlock_next_hat() {
                        state.say(
                            player.species.name(),
                            format!("Woohoo! Golden Egg unlocked a {}!", new_hat.label()),
                            4.2,
                        );
                        sound.play_voice(VoiceClip::NewHat);
                    } else {
                        state.say(player.species.name(), "Woohoo! We found a shiny golden dino egg!", 3.5);
                        sound.play_voice(VoiceClip::EggFound);
                    }
                } else {
                    state.say(player.species.name(), "Woohoo! We found a shiny golden dino egg!", 3.5);
                    sound.play_voice(VoiceClip::EggFound);
                }
            }
            PickupKind::StarGem => {
                pickup.respawn_timer = 60.0;
                state.stars += 1;
                sound.play_sfx(SoundFx::Sparkle);
                state.popup(pickup.base_pos + Vec3::Y * 1.5, "+1 STAR!", [255, 232, 84]);
                if state.stars % 5 == 1 {
                    sound.play_voice(VoiceClip::StarFound);
                }
            }
            PickupKind::VolcanoGeode => {
                pickup.respawn_timer = 9999.0; // Volcano drops fresh ones!
                state.stars += 2;
                sound.play_sfx(SoundFx::Stomp);
                sound.play_sfx(SoundFx::Sparkle);
                state.popup(pickup.base_pos + Vec3::Y * 1.8, "GEODE CRACKED! +2 STARS!", [215, 130, 255]);
                spawn_burst_particles(
                    &mut commands,
                    bank.sphere.clone(),
                    &bank.mat_confetti,
                    pickup.base_pos + Vec3::Y * 0.6,
                    16,
                    6.0,
                    8.0,
                    10.5,
                    0.34,
                    0.08,
                    0.95,
                );
            }
            PickupKind::MathGeode => {
                pickup.respawn_timer = 75.0;
                sound.play_sfx(SoundFx::Sparkle);
                // Launch a cheerful 1-question UK Year 1 "Teach Rex!" check-in!
                learning.start_new_challenge(&mut state, &mut sound);
            }
        }
    }

    // 7. Drinking at Ponds / Watering Holes (press E near water, OR automatically slurp when thirsty at a pond!)
    let near_water = world.is_near_drinkable_water(pos2) && !player.species.can_fly();
    if near_water && (pressed_eat || (state.thirst < 78.0 && player.speed < 2.0 && state.bite_anim <= 0.0)) {
        state.thirst = 100.0;
        state.bite_anim = 0.6;
        sound.play_sfx(SoundFx::SlurpBurp);
        state.popup(p_tf.translation + Vec3::Y * 3.1, "SLUUURP! *BURP!*", [105, 228, 255]);
        state.say(
            player.species.name(),
            "Sluuurp! Excuse me! That was a bubbly dino burp!",
            3.5,
        );
        sound.play_voice(VoiceClip::SlurpBurp);
        spawn_burst_particles(
            &mut commands,
            bank.sphere.clone(),
            &[bank.mat_bubble.clone(), bank.mat_water_splash.clone()],
            p_tf.translation + Vec3::Y * 2.2,
            10,
            2.6,
            5.2,
            -1.2, // Floating bubbles rise upward!
            0.22,
            0.52,
            1.35,
        );
    } else if pressed_eat && !near_water {
        // Playful air-chomp when pressing E anywhere!
        state.bite_anim = 0.45;
        sound.play_sfx(SoundFx::Chomp);
        state.popup(p_tf.translation + Vec3::Y * 2.8, "CHOMP!", [175, 255, 130]);
    }

    // 8. Expressive Procedural Limb, Jaw, Tail, Neck & Wing Animations!
    player.walk_phase += dt * (2.5 + player.speed * 0.95);
    let stride = (player.speed / player.species.speed()).clamp(0.0, 1.5);

    if let Some(tail) = player.tail_ent {
        if let Ok(mut tf) = wq.child_tf_q.get_mut(tail) {
            let wag = (t * (3.2 + stride * 4.5)).sin() * (0.14 + stride * 0.16);
            tf.rotation = Quat::from_rotation_y(wag);
        }
    }
    if let Some(ll) = player.left_leg {
        if let Ok(mut tf) = wq.child_tf_q.get_mut(ll) {
            tf.rotation = Quat::from_rotation_x(player.walk_phase.sin() * 0.52 * stride);
        }
    }
    if let Some(rl) = player.right_leg {
        if let Ok(mut tf) = wq.child_tf_q.get_mut(rl) {
            tf.rotation = Quat::from_rotation_x(-player.walk_phase.sin() * 0.52 * stride);
        }
    }
    if let Some(jaw) = player.jaw_ent {
        if let Ok(mut tf) = wq.child_tf_q.get_mut(jaw) {
            let open = if state.roar_anim > 0.0 {
                0.78 * (state.roar_anim / 0.9).min(1.0)
            } else if state.bite_anim > 0.0 {
                (state.bite_anim * 14.0).sin().abs() * 0.65
            } else {
                0.04 + (t * 2.2).sin().abs() * 0.04
            };
            tf.rotation = Quat::from_rotation_x(-open);
        }
    }
    if let Some(head) = player.head_ent {
        if let Ok(mut tf) = wq.child_tf_q.get_mut(head) {
            let roar_tilt = if state.roar_anim > 0.0 && rig.mode != CameraMode::DinoEyesPov {
                0.32 * (state.roar_anim / 0.9).min(1.0)
            } else if state.bonk_giggle > 0.0 {
                (t * 16.0).sin() * 0.16
            } else {
                0.0
            };
            let bob = (player.walk_phase * 2.0).sin() * 0.05 * stride;
            tf.rotation = Quat::from_rotation_x(roar_tilt + bob);
        }
    }
    if let Some(neck) = player.neck_ent {
        if let Ok(mut tf) = wq.child_tf_q.get_mut(neck) {
            let sway = (t * 1.9).sin() * 0.06;
            let dip = if state.bite_anim > 0.0 { -0.25 } else { 0.0 };
            tf.rotation = Quat::from_euler(EulerRot::YXZ, sway, dip, 0.0);
        }
    }
    if let (Some(lw), Some(rw)) = (player.left_wing, player.right_wing) {
        let flap_freq = if player.altitude > 1.5 { 6.8 } else { 2.4 };
        let flap_amp = if player.altitude > 1.5 { 0.58 } else { 0.14 };
        let flap = (t * flap_freq).sin() * flap_amp;
        if let Ok(mut tf) = wq.child_tf_q.get_mut(lw) {
            tf.rotation = Quat::from_rotation_z(-flap);
        }
        if let Ok(mut tf) = wq.child_tf_q.get_mut(rw) {
            tf.rotation = Quat::from_rotation_z(flap);
        }
    }
}

pub fn update_npc_dinosaurs(
    time: Res<Time>,
    world: Res<IslandWorld>,
    player_q: Query<&Transform, With<PlayerDino>>,
    mut npcs: Query<(&mut Transform, &mut NpcDino), Without<PlayerDino>>,
    mut part_tf: Query<&mut Transform, (Without<PlayerDino>, Without<NpcDino>)>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let player_pos = player_q
        .single()
        .map(|tf| Vec2::new(tf.translation.x, tf.translation.z))
        .unwrap_or(world.party_clearing);

    let mut rng = rand::thread_rng();

    for (mut tf, mut npc) in &mut npcs {
        if npc.kind == NpcDinoKind::WildPterodactyl {
            // Gracefully circle high over the volcano & island!
            npc.phase += dt * 0.42;
            let radius = 19.0 + (npc.home.x as u32 % 9) as f32;
            let cx = npc.home.x + npc.phase.cos() * radius;
            let cz = npc.home.y + npc.phase.sin() * radius;
            let dx = -npc.phase.sin();
            let dz = npc.phase.cos();
            let yaw = (-dx).atan2(-dz);
            let gy = world.walk_y(cx, cz).max(2.0);
            tf.translation = Vec3::new(cx, gy + npc.fly_alt + (t * 1.4 + npc.phase).sin() * 1.1, cz);
            tf.rotation = Quat::from_rotation_y(yaw);

            let flap = (t * 5.2 + npc.phase).sin() * 0.48;
            if let Some(lw) = npc.left_wing {
                if let Ok(mut wtf) = part_tf.get_mut(lw) {
                    wtf.rotation = Quat::from_rotation_z(-flap);
                }
            }
            if let Some(rw) = npc.right_wing {
                if let Ok(mut wtf) = part_tf.get_mut(rw) {
                    wtf.rotation = Quat::from_rotation_z(flap);
                }
            }
            continue;
        }

        let pos2 = Vec2::new(tf.translation.x, tf.translation.z);
        npc.panic_timer = (npc.panic_timer - dt).max(0.0);
        npc.happy_timer = (npc.happy_timer - dt).max(0.0);

        let speed = if npc.panic_timer > 0.0 {
            // Little Compies sprint away hilariously in zig-zags!
            let away = (pos2 - player_pos).normalize_or_zero();
            npc.target = pos2 + away * 10.0;
            8.2
        } else if npc.befriended && pos2.distance(world.party_clearing) > 12.0 {
            // Befriended dinosaurs gradually stroll toward the Dino Party Clearing!
            npc.target = world.party_clearing + Vec2::new(npc.phase.cos() * 7.5, npc.phase.sin() * 7.5);
            3.6
        } else {
            let dist = pos2.distance(npc.target);
            if dist < 1.5 {
                npc.wait_timer -= dt;
                if npc.wait_timer <= 0.0 {
                    npc.wait_timer = rng.gen_range(2.0..5.5);
                    let ang = rng.gen_range(0.0..std::f32::consts::TAU);
                    let rad = rng.gen_range(4.0..12.0);
                    let cand = npc.home + Vec2::new(ang.cos() * rad, ang.sin() * rad);
                    if world.is_walkable(cand.x, cand.y) {
                        npc.target = cand;
                    }
                }
                0.0
            } else {
                match npc.kind {
                    NpcDinoKind::Compy => 4.2,
                    NpcDinoKind::Brachiosaurus => 2.1,
                    _ => 2.9,
                }
            }
        };

        if speed > 0.05 {
            let dir = (npc.target - pos2).normalize_or_zero();
            let nx = (pos2.x + dir.x * speed * dt).clamp(10.0, (MAP_SIZE - 10) as f32);
            let nz = (pos2.y + dir.y * speed * dt).clamp(10.0, (MAP_SIZE - 10) as f32);
            if world.is_walkable(nx, nz) {
                tf.translation.x = nx;
                tf.translation.z = nz;
            }
            let desired_yaw = (-dir.x).atan2(-dir.y);
            npc.yaw = lerp_angle(npc.yaw, desired_yaw, (dt * 5.0).min(1.0));
        }

        let happy_hop = if npc.happy_timer > 0.0 {
            (t * 11.0 + npc.phase).sin().abs() * 0.72
        } else if npc.panic_timer > 0.0 {
            (t * 18.0 + npc.phase).sin().abs() * 0.45
        } else {
            0.0
        };
        let gy = world.walk_y(tf.translation.x, tf.translation.z);
        tf.translation.y = gy + happy_hop;
        tf.rotation = Quat::from_rotation_y(npc.yaw);

        if let Some(tail) = npc.tail_ent {
            if let Ok(mut ttf) = part_tf.get_mut(tail) {
                ttf.rotation = Quat::from_rotation_y((t * 3.0 + npc.phase).sin() * 0.22);
            }
        }
        if let Some(head) = npc.head_ent {
            if let Ok(mut htf) = part_tf.get_mut(head) {
                htf.rotation = Quat::from_rotation_x((t * 1.8 + npc.phase).sin() * 0.12);
            }
        }
    }
}

fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let mut diff = (b - a) % std::f32::consts::TAU;
    if diff > std::f32::consts::PI {
        diff -= std::f32::consts::TAU;
    } else if diff < -std::f32::consts::PI {
        diff += std::f32::consts::TAU;
    }
    a + diff * t
}
