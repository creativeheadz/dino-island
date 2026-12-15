use crate::audio::DinoSound;
use crate::state::{AssetBank, GameState};
use crate::textures::build_textures;
use crate::world::{Biome, IslandWorld, MAP_SIZE, WATER_LEVEL, fbm2, smoothstep};
use bevy::asset::RenderAssetUsages;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

#[derive(Component)]
pub struct TerrainMesh;

#[derive(Component)]
pub struct OceanWater;

#[derive(Component)]
pub struct VolcanoLavaPool;

/// The big gradient sphere the sky is painted on. It stays centred on the camera.
#[derive(Component)]
pub struct SkyDome;

/// How far the sea (and the sea floor under it) reaches from the middle of the map. Well past
/// where the distance fog turns everything into horizon haze, so its edge is never seen.
const SEA_EXTENT: f32 = 2400.0;
/// Radius of the sky dome: outside the whole island, inside the camera's far plane.
const SKY_RADIUS: f32 = 450.0;

/// The pale blue of the sky where it meets the sea. The distance fog uses the same colour,
/// so far-off water melts into the sky instead of ending in a visible line.
pub fn horizon_color() -> Color {
    Color::srgb(0.70, 0.90, 0.99)
}

fn zenith_color() -> Color {
    Color::srgb(0.24, 0.60, 0.97)
}

fn deep_ocean_color() -> Color {
    Color::srgb(0.04, 0.24, 0.38)
}

#[derive(Component)]
pub struct SkyCloud {
    pub speed: f32,
    pub base_y: f32,
    pub seed: f32,
}

#[derive(Component)]
pub struct SwayPalm {
    pub base_rot: Quat,
    pub phase: f32,
    pub shake_timer: f32,
    pub pos: Vec2,
    pub has_fruit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickupKind {
    Melon,
    BerryBush,
    VolcanoChili,
    GoldenEgg,
    StarGem,
    VolcanoGeode,
    MathGeode,
}

#[derive(Component)]
pub struct WorldPickup {
    pub kind: PickupKind,
    pub base_pos: Vec3,
    pub phase: f32,
    pub respawn_timer: f32,
    pub active: bool,
}

#[derive(Component)]
pub struct SmashableBoulder {
    pub pos: Vec2,
    pub vel: Vec2,
    pub rolling_timer: f32,
    pub radius: f32,
}

#[derive(Component)]
pub struct MudGeyser {
    pub pos: Vec3,
    pub timer: f32,
}

#[derive(Component)]
pub struct SimpleParticle {
    pub vel: Vec3,
    pub gravity: f32,
    pub age: f32,
    pub lifetime: f32,
    pub start_scale: f32,
    pub end_scale: f32,
}

pub fn setup_world_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    world: Res<IslandWorld>,
) {
    let tex = build_textures(&mut images);

    let confetti_colors = [
        Color::srgb(1.0, 0.28, 0.36),
        Color::srgb(1.0, 0.82, 0.16),
        Color::srgb(0.22, 0.85, 0.45),
        Color::srgb(0.22, 0.72, 1.0),
        Color::srgb(0.86, 0.36, 1.0),
    ];
    let mat_confetti = confetti_colors
        .into_iter()
        .map(|c| {
            materials.add(StandardMaterial {
                base_color: c,
                emissive: c.into(),
                unlit: true,
                ..default()
            })
        })
        .collect();

    let bank = AssetBank {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        sphere: meshes.add(Sphere::new(0.5)),
        cylinder: meshes.add(Cylinder::new(0.5, 1.0)),
        cone: meshes.add(Cone::new(0.5, 1.0)),
        plane: meshes.add(Plane3d::default().mesh().size(1.0, 1.0)),
        mat_bark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.46, 0.31, 0.18),
            perceptual_roughness: 0.92,
            ..default()
        }),
        mat_palm_leaf: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.58, 0.22),
            perceptual_roughness: 0.82,
            ..default()
        }),
        mat_fern_leaf: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.68, 0.26),
            perceptual_roughness: 0.80,
            ..default()
        }),
        mat_rock: materials.add(StandardMaterial {
            base_color: Color::srgb(0.56, 0.52, 0.48),
            perceptual_roughness: 0.94,
            ..default()
        }),
        mat_volcanic_rock: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.20, 0.22),
            perceptual_roughness: 0.92,
            ..default()
        }),
        mat_lava_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.20, 0.05),
            // Brighter than sunlit ground, so the glow effect picks it out, but not so
            // bright that it washes out to white.
            emissive: LinearRgba::rgb(2.6, 0.72, 0.05),
            perceptual_roughness: 0.45,
            ..default()
        }),
        mat_melon: materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.72, 0.28),
            perceptual_roughness: 0.55,
            ..default()
        }),
        mat_berry: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.16, 0.36),
            emissive: LinearRgba::rgb(0.25, 0.04, 0.10),
            perceptual_roughness: 0.45,
            ..default()
        }),
        mat_chili: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.18, 0.08),
            emissive: LinearRgba::rgb(0.85, 0.14, 0.04),
            perceptual_roughness: 0.40,
            ..default()
        }),
        mat_gold_egg: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.22),
            emissive: LinearRgba::rgb(0.75, 0.55, 0.08),
            metallic: 0.45,
            perceptual_roughness: 0.26,
            ..default()
        }),
        mat_geode: materials.add(StandardMaterial {
            base_color: Color::srgb(0.52, 0.30, 0.68),
            emissive: LinearRgba::rgb(0.20, 0.06, 0.34),
            perceptual_roughness: 0.35,
            ..default()
        }),
        mat_math_geode: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.82, 1.0),
            emissive: LinearRgba::rgb(0.15, 0.80, 1.20),
            metallic: 0.3,
            perceptual_roughness: 0.22,
            ..default()
        }),
        mat_mud_puddle: materials.add(StandardMaterial {
            base_color: Color::srgb(0.38, 0.26, 0.16),
            perceptual_roughness: 0.32,
            ..default()
        }),
        mat_pond_lily: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.66, 0.30),
            perceptual_roughness: 0.65,
            ..default()
        }),
        mat_smoke: materials.add(StandardMaterial {
            base_color: Color::srgba(0.82, 0.80, 0.82, 0.58),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 1.0,
            ..default()
        }),
        mat_spark: materials.add(StandardMaterial {
            // Unlit, so the base colour is what reaches the screen: make it glow-bright.
            base_color: Color::linear_rgb(3.4, 1.5, 0.2),
            unlit: true,
            ..default()
        }),
        mat_water_splash: materials.add(StandardMaterial {
            base_color: Color::srgba(0.55, 0.90, 1.0, 0.82),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        mat_mud_splash: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.27, 0.15),
            perceptual_roughness: 0.5,
            ..default()
        }),
        mat_bubble: materials.add(StandardMaterial {
            base_color: Color::srgba(0.75, 0.95, 1.0, 0.55),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.1,
            ..default()
        }),
        mat_confetti,
    };

    // 1. Lush Smooth Vertex-Colored Terrain Mesh
    let terrain_mesh = meshes.add(build_terrain_mesh(&world));
    let terrain_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex.terrain_albedo.clone()),
        normal_map_texture: Some(tex.terrain_normal.clone()),
        perceptual_roughness: 0.86,
        ..default()
    });
    commands.spawn((
        Mesh3d(terrain_mesh),
        MeshMaterial3d(terrain_mat),
        Transform::IDENTITY,
        TerrainMesh,
    ));

    // 2. Sparkling Turquoise Ocean + Pond Water Plane
    let water_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.11, 0.62, 0.74, 0.78),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.18,
        metallic: 0.08,
        ..default()
    });
    let map_mid = MAP_SIZE as f32 * 0.5;
    commands.spawn((
        Mesh3d(bank.plane.clone()),
        MeshMaterial3d(water_mat),
        Transform::from_xyz(map_mid, WATER_LEVEL, map_mid)
            .with_scale(Vec3::new(SEA_EXTENT, 1.0, SEA_EXTENT)),
        NotShadowCaster,
        OceanWater,
    ));
    // Sea floor carrying on beyond the edge of the terrain mesh, so the water looks the
    // same deep blue all the way out instead of turning pale where the map stops.
    let sea_floor_mat = materials.add(StandardMaterial {
        base_color: deep_ocean_color(),
        perceptual_roughness: 0.86,
        ..default()
    });
    commands.spawn((
        Mesh3d(bank.plane.clone()),
        MeshMaterial3d(sea_floor_mat),
        Transform::from_xyz(map_mid, world.heights[0] - 0.03, map_mid)
            .with_scale(Vec3::new(SEA_EXTENT, 1.0, SEA_EXTENT)),
        NotShadowCaster,
    ));

    // Gradient sky: pale at the horizon, deep blue overhead.
    let sky_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(build_sky_dome_mesh())),
        MeshMaterial3d(sky_mat),
        Transform::from_xyz(map_mid, 0.0, map_mid).with_scale(Vec3::splat(SKY_RADIUS)),
        NotShadowCaster,
        NotShadowReceiver,
        SkyDome,
    ));

    // Molten lava on Mount Boom: its own light, laid just over the rock.
    let lava_glow_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(build_lava_glow_mesh(&world))),
        MeshMaterial3d(lava_glow_mat),
        Transform::IDENTITY,
        NotShadowCaster,
    ));

    // 3. Glowing Bubbling Lava Lake Nestled Deep Inside Mount Boom's Crater!
    let crater_y = world.height_at(world.volcano_center.x, world.volcano_center.y) + 0.55;
    commands.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(bank.mat_lava_glow.clone()),
        Transform::from_xyz(world.volcano_center.x, crater_y, world.volcano_center.y)
            .with_scale(Vec3::new(9.2, 0.6, 9.2)),
        NotShadowCaster,
        VolcanoLavaPool,
    ));
    // Warm orange point light over the caldera so the crater rim glows dramatically!
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.45, 0.10),
            intensity: 120_000.0,
            range: 42.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(world.volcano_center.x, crater_y + 4.5, world.volcano_center.y),
    ));

    // 4. Squelchy Mud-Bath Pools & Lily Pads on Fresh Ponds
    for &(mc, mr) in &world.mud_pools {
        let my = world.height_at(mc.x, mc.y) + 0.08;
        commands.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(bank.mat_mud_puddle.clone()),
            Transform::from_xyz(mc.x, my, mc.y).with_scale(Vec3::new(mr * 1.7, 0.14, mr * 1.7)),
            NotShadowCaster,
        ));
        commands.spawn((
            Transform::from_xyz(mc.x, my + 0.15, mc.y),
            MudGeyser {
                pos: Vec3::new(mc.x, my + 0.2, mc.y),
                timer: 1.5,
            },
        ));
    }

    let mut rng = StdRng::seed_from_u64(world.seed ^ 0xD1A0_5A02);
    for &(pc, pr) in &world.ponds {
        for _ in 0..7 {
            let a = rng.gen_range(0.0..std::f32::consts::TAU);
            let r = rng.gen_range(pr * 0.25..pr * 0.78);
            let lx = pc.x + a.cos() * r;
            let lz = pc.y + a.sin() * r;
            commands.spawn((
                Mesh3d(bank.cylinder.clone()),
                MeshMaterial3d(bank.mat_pond_lily.clone()),
                Transform::from_xyz(lx, WATER_LEVEL + 0.06, lz)
                    .with_scale(Vec3::new(1.15, 0.06, 1.15)),
                NotShadowCaster,
            ));
        }
    }

    // 5. Giant Prehistoric Palms, Cycad Ferns, Echo Canyon Pillars, Boulders, Snacks & Golden Eggs!
    spawn_prehistoric_props(&mut commands, &world, &bank, &mut rng);

    // 6. Soft Feathered Tropical Clouds (Pterodactyl can fly RIGHT among them!)
    let cloud_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.99, 0.96, 0.76),
        base_color_texture: Some(tex.cloud_albedo.clone()),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        unlit: true,
        ..default()
    });
    for ci in 0..16 {
        let cx = ((ci * 31 + 13) % (MAP_SIZE + 24)) as f32 - 12.0;
        let cz = ((ci * 43 + 19) % (MAP_SIZE + 24)) as f32 - 12.0;
        let cy = 26.0 + (ci % 4) as f32 * 2.4;
        let s = 1.2 + (ci % 3) as f32 * 0.45;
        commands
            .spawn((
                Transform::from_xyz(cx, cy, cz).with_scale(Vec3::splat(s)),
                Visibility::default(),
                SkyCloud {
                    speed: 0.48 + (ci % 4) as f32 * 0.14,
                    base_y: cy,
                    seed: ci as f32 * 1.9,
                },
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(bank.plane.clone()),
                    MeshMaterial3d(cloud_mat.clone()),
                    Transform::from_scale(Vec3::new(11.0, 1.0, 7.5)),
                    NotShadowCaster,
                ));
                p.spawn((
                    Mesh3d(bank.plane.clone()),
                    MeshMaterial3d(cloud_mat.clone()),
                    Transform::from_xyz(-1.4, 0.45, -0.5).with_scale(Vec3::new(7.4, 1.0, 5.2)),
                    NotShadowCaster,
                ));
                p.spawn((
                    Mesh3d(bank.plane.clone()),
                    MeshMaterial3d(cloud_mat.clone()),
                    Transform::from_xyz(1.8, 0.3, 0.6).with_scale(Vec3::new(6.8, 1.0, 4.8)),
                    NotShadowCaster,
                ));
            });
    }

    commands.insert_resource(tex);
    commands.insert_resource(bank);
}

fn spawn_prehistoric_props(
    commands: &mut Commands,
    world: &IslandWorld,
    bank: &AssetBank,
    rng: &mut StdRng,
) {
    // Giant prehistoric palm trees (shakeable by T-Rex Roar & reachable by Brachiosaurus!)
    let mut palm_count = 0;
    for _ in 0..320 {
        if palm_count >= 115 {
            break;
        }
        let x = rng.gen_range(16.0..(MAP_SIZE - 16) as f32);
        let z = rng.gen_range(16.0..(MAP_SIZE - 16) as f32);
        let p = Vec2::new(x, z);
        let b = world.biome_at(x, z);
        if !matches!(b, Biome::Meadow | Biome::FernJungle | Biome::Beach | Biome::MudMarsh) {
            continue;
        }
        if p.distance(world.party_clearing) < 9.5 || p.distance(world.volcano_center) < 22.0 {
            continue;
        }
        if world.is_in_mud(p) || world.height_at(x, z) < 0.45 {
            continue;
        }
        if b == Biome::Meadow && rng.gen_bool(0.55) {
            continue;
        }
        let y = world.height_at(x, z);
        let h_scale = rng.gen_range(0.85..1.42);
        let lean_x = rng.gen_range(-0.12..0.12);
        let lean_z = rng.gen_range(-0.12..0.12);
        let yaw = rng.gen_range(0.0..std::f32::consts::TAU);
        let base_rot = Quat::from_euler(EulerRot::YXZ, yaw, lean_x, lean_z);
        let has_fruit = rng.gen_bool(0.45);

        commands
            .spawn((
                Transform::from_xyz(x, y, z)
                    .with_rotation(base_rot)
                    .with_scale(Vec3::splat(h_scale)),
                Visibility::default(),
                SwayPalm {
                    base_rot,
                    phase: rng.gen_range(0.0..std::f32::consts::TAU),
                    shake_timer: 0.0,
                    pos: p,
                    has_fruit,
                },
            ))
            .with_children(|t| {
                // Curved segmented palm trunk
                t.spawn((
                    Mesh3d(bank.cylinder.clone()),
                    MeshMaterial3d(bank.mat_bark.clone()),
                    Transform::from_xyz(0.0, 2.2, 0.0).with_scale(Vec3::new(0.46, 4.6, 0.46)),
                ));
                t.spawn((
                    Mesh3d(bank.cylinder.clone()),
                    MeshMaterial3d(bank.mat_bark.clone()),
                    Transform::from_xyz(0.16, 4.9, 0.08)
                        .with_rotation(Quat::from_rotation_z(-0.08))
                        .with_scale(Vec3::new(0.36, 2.2, 0.36)),
                ));
                // 6 lush radiating palm fronds
                for fi in 0..6 {
                    let fa = fi as f32 * std::f32::consts::TAU / 6.0;
                    t.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(bank.mat_palm_leaf.clone()),
                        Transform::from_xyz(0.2 + fa.cos() * 1.45, 5.75, 0.1 + fa.sin() * 1.45)
                            .with_rotation(
                                Quat::from_rotation_y(-fa) * Quat::from_rotation_z(-0.34),
                            )
                            .with_scale(Vec3::new(2.85, 0.12, 0.72)),
                    ));
                }
                if has_fruit {
                    for ci in 0..3 {
                        let ca = ci as f32 * 2.1;
                        t.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(bank.mat_melon.clone()),
                            Transform::from_xyz(0.2 + ca.cos() * 0.42, 5.35, 0.1 + ca.sin() * 0.42)
                                .with_scale(Vec3::splat(0.48)),
                        ));
                    }
                }
            });
        palm_count += 1;
    }

    // Lush ground ferns (super cheap, vibrant prehistoric feel)
    for _ in 0..110 {
        let x = rng.gen_range(16.0..(MAP_SIZE - 16) as f32);
        let z = rng.gen_range(16.0..(MAP_SIZE - 16) as f32);
        let b = world.biome_at(x, z);
        if !matches!(b, Biome::Meadow | Biome::FernJungle | Biome::MudMarsh) {
            continue;
        }
        let y = world.height_at(x, z);
        if y < 0.5 || Vec2::new(x, z).distance(world.party_clearing) < 7.0 {
            continue;
        }
        let s = rng.gen_range(0.75..1.35);
        commands
            .spawn((
                Transform::from_xyz(x, y, z)
                    .with_rotation(Quat::from_rotation_y(rng.gen_range(0.0..6.28)))
                    .with_scale(Vec3::splat(s)),
                Visibility::default(),
            ))
            .with_children(|f| {
                for i in 0..4 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_2;
                    f.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(bank.mat_fern_leaf.clone()),
                        Transform::from_xyz(a.cos() * 0.55, 0.35, a.sin() * 0.55)
                            .with_rotation(Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.45))
                            .with_scale(Vec3::new(1.35, 0.08, 0.48)),
                        NotShadowCaster,
                    ));
                }
            });
    }

    // Echo Canyon dramatic standing rock arches & pillars!
    for i in 0..9 {
        let a = i as f32 * std::f32::consts::TAU / 9.0;
        let rx = world.echo_canyon.x + a.cos() * 13.5;
        let rz = world.echo_canyon.y + a.sin() * 13.5;
        let ry = world.height_at(rx, rz);
        let h = rng.gen_range(4.2..7.5);
        commands.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(bank.mat_rock.clone()),
            Transform::from_xyz(rx, ry + h * 0.42, rz)
                .with_scale(Vec3::new(2.4, h, 2.2)),
        ));
    }

    // Playful Smashable / Bowlable Boulders (Triceratops CHARGE & T-Rex STOMP love sending these flying!)
    for _ in 0..18 {
        let x = rng.gen_range(28.0..132.0);
        let z = rng.gen_range(44.0..130.0);
        if !world.is_walkable(x, z) || Vec2::new(x, z).distance(world.party_clearing) < 10.0 {
            continue;
        }
        let y = world.height_at(x, z);
        let r = rng.gen_range(0.75..1.15);
        commands.spawn((
            Mesh3d(bank.sphere.clone()),
            MeshMaterial3d(bank.mat_rock.clone()),
            Transform::from_xyz(x, y + r * 0.72, z).with_scale(Vec3::new(r * 2.0, r * 1.65, r * 1.9)),
            SmashableBoulder {
                pos: Vec2::new(x, z),
                vel: Vec2::ZERO,
                rolling_timer: 0.0,
                radius: r,
            },
        ));
    }

    // Tasty Melons & Berry Bushes right around the clearing and island!
    let guaranteed_snacks = [
        (world.party_clearing + Vec2::new(6.5, -4.5), PickupKind::Melon),
        (world.party_clearing + Vec2::new(-7.0, -3.5), PickupKind::BerryBush),
        (world.party_clearing + Vec2::new(4.0, 7.5), PickupKind::Melon),
        (world.party_clearing + Vec2::new(-9.5, 6.0), PickupKind::VolcanoChili),
        (world.party_clearing + Vec2::new(11.5, -9.0), PickupKind::MathGeode),
        (world.party_clearing + Vec2::new(-12.5, -10.5), PickupKind::GoldenEgg),
    ];
    for (p, kind) in guaranteed_snacks {
        spawn_pickup(commands, world, bank, p, kind, rng.gen_range(0.0..6.28));
    }

    // Scatter generous snacks, volcano chili peppers, golden eggs, and rainbow Math Geodes!
    let quotas = [
        (PickupKind::Melon, 24),
        (PickupKind::BerryBush, 18),
        (PickupKind::VolcanoChili, 10),
        (PickupKind::GoldenEgg, 11),
        (PickupKind::StarGem, 14),
        (PickupKind::MathGeode, 5),
    ];
    for (kind, count) in quotas {
        let mut spawned = 0;
        for _ in 0..count * 8 {
            if spawned >= count {
                break;
            }
            let (x, z) = if kind == PickupKind::VolcanoChili {
                // Spicy peppers grow near the warm volcano slopes!
                let a = rng.gen_range(0.0..std::f32::consts::TAU);
                let r = rng.gen_range(16.0..30.0);
                (world.volcano_center.x + a.cos() * r, world.volcano_center.y + a.sin() * r)
            } else {
                (rng.gen_range(20.0..140.0), rng.gen_range(26.0..142.0))
            };
            if !world.is_walkable(x, z) {
                continue;
            }
            if world.height_at(x, z) < 0.3 {
                continue;
            }
            spawn_pickup(
                commands,
                world,
                bank,
                Vec2::new(x, z),
                kind,
                rng.gen_range(0.0..6.28),
            );
            spawned += 1;
        }
    }
}

pub fn spawn_pickup(
    commands: &mut Commands,
    world: &IslandWorld,
    bank: &AssetBank,
    pos2: Vec2,
    kind: PickupKind,
    phase: f32,
) {
    let y = world.walk_y(pos2.x, pos2.y);
    let base_pos = Vec3::new(pos2.x, y + 0.55, pos2.y);
    let (mesh, mat, scale) = match kind {
        PickupKind::Melon => (
            bank.sphere.clone(),
            bank.mat_melon.clone(),
            Vec3::new(0.95, 0.78, 0.95),
        ),
        PickupKind::BerryBush => (
            bank.sphere.clone(),
            bank.mat_berry.clone(),
            Vec3::new(0.88, 0.82, 0.88),
        ),
        PickupKind::VolcanoChili => (
            bank.cone.clone(),
            bank.mat_chili.clone(),
            Vec3::new(0.55, 1.05, 0.55),
        ),
        PickupKind::GoldenEgg => (
            bank.sphere.clone(),
            bank.mat_gold_egg.clone(),
            Vec3::new(0.92, 1.28, 0.92),
        ),
        PickupKind::StarGem => (
            bank.cube.clone(),
            bank.mat_gold_egg.clone(),
            Vec3::splat(0.76),
        ),
        PickupKind::VolcanoGeode => (
            bank.sphere.clone(),
            bank.mat_geode.clone(),
            Vec3::new(1.25, 1.02, 1.25),
        ),
        PickupKind::MathGeode => (
            bank.sphere.clone(),
            bank.mat_math_geode.clone(),
            Vec3::new(1.38, 1.18, 1.38),
        ),
    };

    commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(mat),
            Transform::from_translation(base_pos).with_scale(scale),
            WorldPickup {
                kind,
                base_pos,
                phase,
                respawn_timer: 0.0,
                active: true,
            },
        ))
        .with_children(|p| {
            // Friendly crown leaf on melons/berries/chili so they look extra recognizable!
            if matches!(kind, PickupKind::Melon | PickupKind::BerryBush | PickupKind::VolcanoChili) {
                p.spawn((
                    Mesh3d(bank.cone.clone()),
                    MeshMaterial3d(bank.mat_fern_leaf.clone()),
                    Transform::from_xyz(0.0, 0.52, 0.0).with_scale(Vec3::new(0.45, 0.35, 0.45)),
                    NotShadowCaster,
                ));
            }
        });
}

fn build_terrain_mesh(world: &IslandWorld) -> Mesh {
    let s = world.size;
    let mut positions = Vec::with_capacity(s * s);
    let mut normals = Vec::with_capacity(s * s);
    let mut uvs = Vec::with_capacity(s * s);

    for z in 0..s {
        for x in 0..s {
            let fx = x as f32;
            let fz = z as f32;
            positions.push([fx, world.heights[z * s + x], fz]);
            let n = world.surface_normal(fx, fz);
            normals.push([n.x, n.y, n.z]);
            uvs.push([fx * 0.16, fz * 0.16]);
        }
    }
    let colors: Vec<[f32; 4]> = terrain_vertex_colors(world)
        .into_iter()
        .map(|c| [c.x, c.y, c.z, 1.0])
        .collect();

    let mut indices = Vec::with_capacity((s - 1) * (s - 1) * 6);
    for z in 0..(s - 1) {
        for x in 0..(s - 1) {
            let i00 = (z * s + x) as u32;
            let i10 = (z * s + x + 1) as u32;
            let i01 = ((z + 1) * s + x) as u32;
            let i11 = ((z + 1) * s + x + 1) as u32;
            indices.extend_from_slice(&[i00, i01, i10, i10, i01, i11]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Ground colour (linear RGB) for every height-map vertex.
///
/// Each biome has one base colour. Used raw, the borders between biomes follow the grid
/// and show up as a staircase, so the colours are blurred across neighbouring vertices
/// and then broken up with gentle light and dark patches.
fn terrain_vertex_colors(world: &IslandWorld) -> Vec<Vec3> {
    let s = world.size;
    let linear = |r: f32, g: f32, b: f32| {
        let c = Color::srgb(r, g, b).to_linear();
        Vec3::new(c.red, c.green, c.blue)
    };

    let mut colors = Vec::with_capacity(s * s);
    for z in 0..s {
        for x in 0..s {
            let h = world.heights[z * s + x];
            colors.push(match world.biomes[z * s + x] {
                Biome::DeepOcean => {
                    let c = deep_ocean_color().to_linear();
                    Vec3::new(c.red, c.green, c.blue)
                }
                Biome::ShallowWater => linear(0.36, 0.68, 0.62),
                Biome::Beach => linear(0.92, 0.80, 0.46),
                Biome::FreshPond => linear(0.22, 0.66, 0.70),
                Biome::Meadow => linear(0.26, 0.68, 0.22),
                Biome::FernJungle => linear(0.14, 0.48, 0.16),
                Biome::MudMarsh => linear(0.36, 0.28, 0.16),
                Biome::EchoCanyon => linear(0.74, 0.38, 0.20),
                Biome::VolcanoSlope => {
                    // Charcoal rock, baked a warmer brown towards the rim. The lava itself
                    // is drawn by the glowing overlay mesh.
                    let rim = ((h - 14.5) / 5.5).clamp(0.0, 1.0);
                    linear(0.17 + rim * 0.10, 0.15, 0.16 - rim * 0.05)
                }
                Biome::VolcanoCrater => linear(0.30, 0.13, 0.09),
            });
        }
    }

    // Soften the borders: one pass of a 5-tap binomial blur along x, then along z.
    const KERNEL: [f32; 5] = [1.0 / 16.0, 4.0 / 16.0, 6.0 / 16.0, 4.0 / 16.0, 1.0 / 16.0];
    let blur = |src: &[Vec3], along_x: bool| -> Vec<Vec3> {
        let mut out = Vec::with_capacity(s * s);
        for z in 0..s {
            for x in 0..s {
                let mut sum = Vec3::ZERO;
                for (k, weight) in KERNEL.iter().enumerate() {
                    let offset = k as isize - 2;
                    let (nx, nz) = if along_x {
                        ((x as isize + offset).clamp(0, s as isize - 1) as usize, z)
                    } else {
                        (x, (z as isize + offset).clamp(0, s as isize - 1) as usize)
                    };
                    sum += src[nz * s + nx] * *weight;
                }
                out.push(sum);
            }
        }
        out
    };
    let mut colors = blur(&blur(&colors, true), false);

    // Sunny and shady patches on dry land, so a meadow isn't one flat green.
    for z in 0..s {
        for x in 0..s {
            let idx = z * s + x;
            if world.heights[idx] > 0.15 {
                let patch = fbm2(x as f32 * 0.09, z as f32 * 0.09, world.seed ^ 0xC0_10);
                colors[idx] *= 0.84 + 0.32 * patch;
            }
        }
    }
    colors
}

/// How hot the ground is at a spot on Mount Boom: 0 = bare rock, 1 = white-hot lava.
fn lava_heat_at(world: &IslandWorld, x: f32, z: f32) -> f32 {
    let center = world.volcano_center;
    let dist = Vec2::new(x, z).distance(center);
    if dist > 23.0 {
        return 0.0;
    }
    // The crater floor around the lava lake: glowing, but cooler than the lake itself.
    let crater = (1.0 - smoothstep(4.6, 7.4, dist)) * 0.8;
    // Five streams spilling from the rim, wandering a little and cooling on the way down.
    let angle = (z - center.y).atan2(x - center.x);
    let wander = fbm2(x * 0.11, z * 0.11, world.seed ^ 0x1A_7A) - 0.5;
    let stream = smoothstep(0.70, 1.0, (angle * 5.0 + wander * 5.0 + dist * 0.10).sin());
    let reach = smoothstep(6.0, 8.0, dist)
        * (1.0 - smoothstep(9.0, 21.0, dist))
        * smoothstep(5.0, 7.5, world.height_at(x, z));
    // Hottest along the middle of each stream, with darker patches of cooling crust.
    let crust = 0.72 + 0.56 * fbm2(x * 0.55, z * 0.55, world.seed ^ 0xC2_57);
    crater.max((stream.powf(1.4) * reach * crust).min(1.0))
}

/// Lava colour for a given heat: dark red crust, through orange, to a yellow-hot core.
fn lava_color(heat: f32) -> Vec3 {
    let crust = Vec3::new(0.70, 0.06, 0.01);
    let orange = Vec3::new(2.3, 0.56, 0.03);
    let core = Vec3::new(5.5, 2.3, 0.25);
    if heat < 0.6 {
        crust.lerp(orange, heat / 0.6)
    } else {
        orange.lerp(core, (heat - 0.6) / 0.4)
    }
}

/// Height of the terrain as it is drawn: two flat triangles per grid square. Slightly
/// different from the smoothly interpolated `height_at` that dinosaurs walk on.
fn drawn_terrain_height(world: &IslandWorld, x: f32, z: f32) -> f32 {
    let max_c = (world.size - 2) as f32;
    let (cx, cz) = (x.clamp(0.0, max_c), z.clamp(0.0, max_c));
    let (x0, z0) = (cx.floor() as usize, cz.floor() as usize);
    let (tx, tz) = (cx - x0 as f32, cz - z0 as f32);
    let h = |ix: usize, iz: usize| world.heights[iz * world.size + ix];
    let (h00, h10, h01, h11) = (h(x0, z0), h(x0 + 1, z0), h(x0, z0 + 1), h(x0 + 1, z0 + 1));
    if tx + tz <= 1.0 {
        h00 + (h10 - h00) * tx + (h01 - h00) * tz
    } else {
        h11 + (h01 - h11) * (1.0 - tx) + (h10 - h11) * (1.0 - tz)
    }
}

/// A thin skin over Mount Boom that carries the lava's glow. It is unlit, so the lava is
/// just as bright on the shaded side of the mountain. Three times finer than the terrain
/// grid, so the streams have smooth edges; its triangles line up with the terrain's, which
/// keeps it a constant hair above the rock.
fn build_lava_glow_mesh(world: &IslandWorld) -> Mesh {
    const REACH: usize = 24;
    const FINER: usize = 3;
    let last = world.size - 1;
    let cx = world.volcano_center.x.round() as usize;
    let cz = world.volcano_center.y.round() as usize;
    let (x0, x1) = (cx.saturating_sub(REACH), (cx + REACH).min(last));
    let (z0, z1) = (cz.saturating_sub(REACH), (cz + REACH).min(last));
    let cols = (x1 - x0) * FINER + 1;
    let rows = (z1 - z0) * FINER + 1;

    let mut positions = Vec::with_capacity(cols * rows);
    let mut normals = Vec::with_capacity(cols * rows);
    let mut colors = Vec::with_capacity(cols * rows);
    let mut heat = Vec::with_capacity(cols * rows);
    for row in 0..rows {
        for col in 0..cols {
            let fx = x0 as f32 + col as f32 / FINER as f32;
            let fz = z0 as f32 + row as f32 / FINER as f32;
            let t = lava_heat_at(world, fx, fz);
            let rgb = lava_color(t);
            positions.push([fx, drawn_terrain_height(world, fx, fz) + 0.07, fz]);
            normals.push([0.0, 1.0, 0.0]);
            // Fully opaque once it is properly hot; the cooler fringe fades into the rock.
            colors.push([rgb.x, rgb.y, rgb.z, smoothstep(0.0, 0.35, t)]);
            heat.push(t);
        }
    }

    let mut indices = Vec::new();
    for row in 0..(rows - 1) {
        for col in 0..(cols - 1) {
            let i00 = row * cols + col;
            let i10 = i00 + 1;
            let i01 = i00 + cols;
            let i11 = i01 + 1;
            if [i00, i10, i01, i11].iter().any(|&i| heat[i] > 0.004) {
                indices.extend_from_slice(&[
                    i00 as u32, i01 as u32, i10 as u32, i10 as u32, i01 as u32, i11 as u32,
                ]);
            }
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// A unit sphere seen from the inside, coloured from the horizon haze up to deep blue.
fn build_sky_dome_mesh() -> Mesh {
    let mut mesh = Sphere::new(1.0).mesh().uv(48, 24);
    let horizon = horizon_color().to_linear();
    let zenith = zenith_color().to_linear();
    let colors: Vec<[f32; 4]> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(positions)) => positions
            .iter()
            .map(|p| {
                // Most of the colour change happens in the first third above the horizon.
                let up = smoothstep(0.0, 0.85, p[1]).powf(0.7);
                let c = horizon.mix(&zenith, up);
                [c.red, c.green, c.blue, 1.0]
            })
            .collect(),
        _ => Vec::new(),
    };
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}

/// Keep the sky centred on the camera so its horizon always sits at eye level.
pub fn follow_sky_dome(
    camera: Query<&Transform, (With<Camera3d>, Without<SkyDome>)>,
    mut dome: Query<&mut Transform, With<SkyDome>>,
) {
    if let (Ok(cam), Ok(mut sky)) = (camera.single(), dome.single_mut()) {
        sky.translation = cam.translation;
    }
}

pub fn animate_world_props(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<IslandWorld>,
    bank: Res<AssetBank>,
    mut clouds: Query<(&mut Transform, &SkyCloud), (Without<SwayPalm>, Without<WorldPickup>, Without<VolcanoLavaPool>, Without<SmashableBoulder>, Without<SimpleParticle>)>,
    mut palms: Query<(&mut Transform, &mut SwayPalm), (Without<SkyCloud>, Without<WorldPickup>, Without<VolcanoLavaPool>, Without<SmashableBoulder>, Without<SimpleParticle>)>,
    mut pickups: Query<(&mut Transform, &mut Visibility, &mut WorldPickup), (Without<SkyCloud>, Without<SwayPalm>, Without<VolcanoLavaPool>, Without<SmashableBoulder>, Without<SimpleParticle>)>,
    mut lava_q: Query<&mut Transform, (With<VolcanoLavaPool>, Without<SkyCloud>, Without<SwayPalm>, Without<WorldPickup>, Without<SmashableBoulder>, Without<SimpleParticle>)>,
    mut boulders: Query<(&mut Transform, &mut SmashableBoulder), (Without<SkyCloud>, Without<SwayPalm>, Without<WorldPickup>, Without<VolcanoLavaPool>, Without<SimpleParticle>)>,
    mut geysers: Query<&mut MudGeyser>,
    mut particles: Query<(Entity, &mut Transform, &mut SimpleParticle), (Without<SkyCloud>, Without<SwayPalm>, Without<WorldPickup>, Without<VolcanoLavaPool>, Without<SmashableBoulder>)>,
    mut state: ResMut<GameState>,
    sound: Res<DinoSound>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    // Drifting clouds
    for (mut tf, c) in &mut clouds {
        tf.translation.x += c.speed * dt;
        if tf.translation.x > MAP_SIZE as f32 + 16.0 {
            tf.translation.x = -16.0;
        }
        tf.translation.y = c.base_y + (t * 0.4 + c.seed).sin() * 0.45;
    }

    // Swaying + roar-shaking palms
    for (mut tf, mut palm) in &mut palms {
        let sway = (t * 1.15 + palm.phase).sin() * 0.04;
        let shake = if palm.shake_timer > 0.0 {
            palm.shake_timer = (palm.shake_timer - dt).max(0.0);
            (t * 28.0 + palm.phase).sin() * 0.22 * (palm.shake_timer / 1.1).min(1.0)
        } else {
            0.0
        };
        tf.rotation = palm.base_rot * Quat::from_rotation_z(sway + shake);
    }

    // Bobbing & respawning pickups
    for (mut tf, mut vis, mut p) in &mut pickups {
        if !p.active {
            p.respawn_timer -= dt;
            if p.respawn_timer <= 0.0 {
                p.active = true;
                *vis = Visibility::Visible;
            }
            continue;
        }
        let bob = (t * 2.6 + p.phase).sin() * 0.16;
        tf.translation.y = p.base_pos.y + bob;
        if matches!(
            p.kind,
            PickupKind::GoldenEgg | PickupKind::StarGem | PickupKind::MathGeode | PickupKind::VolcanoGeode
        ) {
            tf.rotate_y(dt * 1.45);
        }
    }

    // Pulsing magma caldera
    for mut tf in &mut lava_q {
        let pulse = 1.0 + (t * 2.2).sin() * 0.04;
        tf.scale.x = 9.2 * pulse;
        tf.scale.z = 9.2 * pulse;
    }

    // Rolling bowled boulders!
    for (mut tf, mut b) in &mut boulders {
        if b.vel.length_squared() > 0.02 {
            let v = b.vel;
            b.pos += v * dt;
            b.pos.x = b.pos.x.clamp(8.0, (MAP_SIZE - 8) as f32);
            b.pos.y = b.pos.y.clamp(8.0, (MAP_SIZE - 8) as f32);
            b.vel *= (1.0 - dt * 1.65).max(0.0);
            b.rolling_timer += dt;
            let y = world.walk_y(b.pos.x, b.pos.y);
            tf.translation = Vec3::new(b.pos.x, y + b.radius * 0.72, b.pos.y);
            tf.rotate_x(b.vel.length() * dt * 0.9);
        }
    }

    // Bubbling mud geysers in Mud-Bath Marsh
    for mut g in &mut geysers {
        g.timer -= dt;
        if g.timer <= 0.0 {
            g.timer = 1.8 + (t * 7.3).sin().abs() * 1.4;
            commands.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(bank.mat_mud_splash.clone()),
                Transform::from_translation(g.pos).with_scale(Vec3::splat(0.38)),
                NotShadowCaster,
                SimpleParticle {
                    vel: Vec3::new((t * 3.1).sin() * 1.2, 4.4, (t * 2.7).cos() * 1.2),
                    gravity: 9.5,
                    age: 0.0,
                    lifetime: 0.95,
                    start_scale: 0.32,
                    end_scale: 0.65,
                },
            ));
        }
    }

    // Simple particles (smoke, splashes, sparks, bubbles, confetti!)
    for (ent, mut tf, mut p) in &mut particles {
        p.age += dt;
        if p.age >= p.lifetime {
            commands.entity(ent).despawn();
            continue;
        }
        p.vel.y -= p.gravity * dt;
        tf.translation += p.vel * dt;
        let k = (p.age / p.lifetime).clamp(0.0, 1.0);
        let sc = p.start_scale + (p.end_scale - p.start_scale) * k;
        tf.scale = Vec3::splat(sc.max(0.02));
    }

    // Floating popups & speech bubble timers
    for pop in &mut state.popups {
        pop.age += dt;
    }
    state.popups.retain(|p| p.age < p.duration);

    // The bubble stays up for its own time, and for as long as a dinosaur is still talking:
    // some spoken lines run longer than the bubble was given.
    if let Some(ref mut sp) = state.speech {
        sp.timer -= dt;
        if sp.timer <= 0.0 && !sound.is_speaking() {
            state.speech = None;
        }
    }
}

pub fn spawn_burst_particles(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    mats: &[Handle<StandardMaterial>],
    origin: Vec3,
    count: usize,
    speed: f32,
    up_boost: f32,
    gravity: f32,
    start_scale: f32,
    end_scale: f32,
    lifetime: f32,
) {
    if mats.is_empty() {
        return;
    }
    for i in 0..count {
        let a = (i as f32 / count.max(1) as f32) * std::f32::consts::TAU + (origin.x * 0.37);
        let r = 0.45 + ((i * 7) % 10) as f32 * 0.07;
        let vel = Vec3::new(
            a.cos() * speed * r,
            up_boost * (0.7 + ((i * 3) % 5) as f32 * 0.14),
            a.sin() * speed * r,
        );
        let mat = mats[i % mats.len()].clone();
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(origin).with_scale(Vec3::splat(start_scale)),
            NotShadowCaster,
            SimpleParticle {
                vel,
                gravity,
                age: 0.0,
                lifetime,
                start_scale,
                end_scale,
            },
        ));
    }
}
