use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Resource)]
pub struct DinoTextures {
    pub terrain_albedo: Handle<Image>,
    pub terrain_normal: Handle<Image>,
    pub scale_albedo: Handle<Image>,
    pub scale_normal: Handle<Image>,
    pub cloud_albedo: Handle<Image>,
}

pub fn build_textures(images: &mut Assets<Image>) -> DinoTextures {
    let size = 128_u32; // Crisp & super light on Intel iGPU!

    // 1. Prehistoric lush ground detail (soft organic speckle, neutral around white so vertex colors shine!)
    let mut terrain_rgba = vec![255u8; (size * size * 4) as usize];
    let mut terrain_h = vec![0.5f32; (size * size) as usize];
    for y in 0..size {
        for x in 0..size {
            let h = tile_noise(x, y, size, 17) * 0.65 + tile_noise(x * 2, y * 2, size, 41) * 0.35;
            let idx = (y * size + x) as usize;
            terrain_h[idx] = h;
            let v = (220.0 + (h - 0.5) * 58.0).clamp(185.0, 255.0) as u8;
            terrain_rgba[idx * 4] = v;
            terrain_rgba[idx * 4 + 1] = (v as f32 * 1.01).min(255.0) as u8;
            terrain_rgba[idx * 4 + 2] = (v as f32 * 0.96).min(255.0) as u8;
            terrain_rgba[idx * 4 + 3] = 255;
        }
    }
    let terrain_albedo = images.add(make_rgba_image(size, terrain_rgba, true, true));
    let terrain_normal = images.add(height_to_normal(size, &terrain_h, 2.2));

    // 2. Subtle playful dinosaur scale pebble texture (neutral light gray so base_color tints cleanly)
    let mut scale_rgba = vec![255u8; (size * size * 4) as usize];
    let mut scale_h = vec![0.5f32; (size * size) as usize];
    for y in 0..size {
        for x in 0..size {
            let cell_x = (x as f32 / 8.0).fract() - 0.5;
            let row_shift = if (y / 8) % 2 == 0 { 0.0 } else { 0.5 };
            let cell_y = ((y as f32 / 8.0) + row_shift).fract() - 0.5;
            let r = (cell_x * cell_x + cell_y * cell_y).sqrt();
            let pebble = (1.0 - (r * 2.1).min(1.0)).powf(0.75);
            let n = tile_noise(x, y, size, 99);
            let h = pebble * 0.72 + n * 0.28;
            let idx = (y * size + x) as usize;
            scale_h[idx] = h;
            let shade = (222.0 + (h - 0.5) * 44.0).clamp(192.0, 255.0) as u8;
            scale_rgba[idx * 4] = shade;
            scale_rgba[idx * 4 + 1] = shade;
            scale_rgba[idx * 4 + 2] = shade;
            scale_rgba[idx * 4 + 3] = 255;
        }
    }
    let scale_albedo = images.add(make_rgba_image(size, scale_rgba, true, true));
    let scale_normal = images.add(height_to_normal(size, &scale_h, 1.8));

    // 3. Soft feathered cumulus cloud disk
    let mut cloud_rgba = vec![255u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let ux = (x as f32 / size as f32) * 2.0 - 1.0;
            let uy = (y as f32 / size as f32) * 2.0 - 1.0;
            let d = (ux * ux + uy * uy).sqrt();
            let wisp = tile_noise(x, y, size, 123) * 0.25;
            let alpha = ((1.0 - (d - wisp * 0.45)).clamp(0.0, 1.0)).powf(1.85);
            let idx = (y * size + x) as usize;
            cloud_rgba[idx * 4] = 255;
            cloud_rgba[idx * 4 + 1] = 252;
            cloud_rgba[idx * 4 + 2] = 246;
            cloud_rgba[idx * 4 + 3] = (alpha * 255.0) as u8;
        }
    }
    let cloud_albedo = images.add(make_rgba_image(size, cloud_rgba, false, true));

    DinoTextures {
        terrain_albedo,
        terrain_normal,
        scale_albedo,
        scale_normal,
        cloud_albedo,
    }
}

fn tile_noise(x: u32, y: u32, size: u32, seed: u32) -> f32 {
    let gx = (x % size) / 4;
    let gy = (y % size) / 4;
    let gsize = (size / 4).max(1);
    let tx = ((x % 4) as f32) / 4.0;
    let ty = ((y % 4) as f32) / 4.0;

    let h = |ix: u32, iy: u32| -> f32 {
        let mut n = (ix % gsize).wrapping_mul(374761393)
            ^ (iy % gsize).wrapping_mul(668265263)
            ^ seed.wrapping_mul(1442695041);
        n = (n ^ (n >> 13)).wrapping_mul(1274126177);
        n ^= n >> 16;
        (n & 0xFFFF) as f32 / 65535.0
    };

    let v00 = h(gx, gy);
    let v10 = h(gx + 1, gy);
    let v01 = h(gx, gy + 1);
    let v11 = h(gx + 1, gy + 1);
    let a = v00 + (v10 - v00) * tx;
    let b = v01 + (v11 - v01) * tx;
    a + (b - a) * ty
}

fn make_rgba_image(size: u32, data: Vec<u8>, repeat: bool, srgb: bool) -> Image {
    let format = if srgb {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    };
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::default(),
    );
    let mode = if repeat {
        ImageAddressMode::Repeat
    } else {
        ImageAddressMode::ClampToEdge
    };
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

fn height_to_normal(size: u32, heights: &[f32], strength: f32) -> Image {
    let mut out = vec![0u8; (size * size * 4) as usize];
    let s = size as i32;
    let at = |x: i32, y: i32| -> f32 {
        let wx = x.rem_euclid(s) as usize;
        let wy = y.rem_euclid(s) as usize;
        heights[wy * size as usize + wx]
    };
    for y in 0..s {
        for x in 0..s {
            let dx = (at(x + 1, y) - at(x - 1, y)) * strength;
            let dy = (at(x, y + 1) - at(x, y - 1)) * strength;
            let n = Vec3::new(-dx, -dy, 1.0).normalize();
            let idx = (y as usize * size as usize + x as usize) * 4;
            out[idx] = ((n.x * 0.5 + 0.5) * 255.0) as u8;
            out[idx + 1] = ((n.y * 0.5 + 0.5) * 255.0) as u8;
            out[idx + 2] = ((n.z * 0.5 + 0.5) * 255.0) as u8;
            out[idx + 3] = 255;
        }
    }
    make_rgba_image(size, out, true, false)
}
