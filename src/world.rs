use bevy::prelude::*;

pub const MAP_SIZE: usize = 160;
pub const WATER_LEVEL: f32 = 0.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Biome {
    DeepOcean,
    ShallowWater,
    Beach,
    Meadow,
    FernJungle,
    MudMarsh,
    EchoCanyon,
    VolcanoSlope,
    VolcanoCrater,
    FreshPond,
}

#[derive(Resource)]
pub struct IslandWorld {
    pub size: usize,
    pub heights: Vec<f32>,
    pub biomes: Vec<Biome>,
    pub volcano_center: Vec2,
    pub volcano_peak_y: f32,
    pub party_clearing: Vec2,
    pub ponds: Vec<(Vec2, f32)>,
    pub mud_pools: Vec<(Vec2, f32)>,
    pub echo_canyon: Vec2,
    pub seed: u64,
}

impl IslandWorld {
    pub fn generate(seed: u64) -> Self {
        let size = MAP_SIZE;
        let volcano_center = Vec2::new(76.0, 62.0);
        let party_clearing = Vec2::new(82.0, 102.0);
        let echo_canyon = Vec2::new(118.0, 60.0);

        // 3 clear freshwater drinking ponds across the island
        let ponds = vec![
            (Vec2::new(98.0, 96.0), 8.2),  // Near Dino Party Clearing (super easy to find!)
            (Vec2::new(56.0, 96.0), 7.5),  // Western oasis near Marsh
            (Vec2::new(108.0, 118.0), 6.8), // Jungle Lagoon
        ];

        // 3 fun squelchy mud-bath pools in Mud-Bath Marsh
        let mud_pools = vec![
            (Vec2::new(46.0, 82.0), 7.2),
            (Vec2::new(38.0, 95.0), 6.4),
            (Vec2::new(52.0, 112.0), 5.8),
        ];

        let mut heights = vec![0.0_f32; size * size];
        let mut biomes = vec![Biome::DeepOcean; size * size];

        let cx = size as f32 * 0.5;
        let cz = size as f32 * 0.54;

        for z in 0..size {
            for x in 0..size {
                let fx = x as f32;
                let fz = z as f32;
                let p = Vec2::new(fx, fz);

                // Smooth organic main island silhouette + 2 cheerful satellite islets connected by wadeable sandbars
                let n1 = fbm2(fx * 0.032, fz * 0.032, seed);
                let n2 = fbm2(fx * 0.085, fz * 0.085, seed ^ 0x51a7);
                let n3 = fbm2(fx * 0.16, fz * 0.16, seed ^ 0x9e37);

                let dx = (fx - cx) / 56.0;
                let dz = (fz - cz) / 52.0;
                let main_dist = (dx * dx + dz * dz).sqrt() - (n1 - 0.5) * 0.34;
                let mut h = (1.0 - smoothstep(0.55, 1.12, main_dist)) * 4.4 - 1.35;

                // Southern Amber Islet (connected by shallow wadeable sandbar!)
                let islet_s = p.distance(Vec2::new(82.0, 138.0));
                let islet_s_h = (1.0 - smoothstep(8.0, 18.0, islet_s)) * 2.8;
                let sandbar_s = (1.0 - smoothstep(3.5, 9.0, (fx - 82.0).abs()))
                    * (1.0 - smoothstep(10.0, 18.0, (fz - 125.0).abs()))
                    * 1.45;
                h = h.max(islet_s_h - 0.85).max(sandbar_s - 0.95);

                // Western Sunset Islet
                let islet_w = p.distance(Vec2::new(26.0, 62.0));
                let islet_w_h = (1.0 - smoothstep(7.0, 16.0, islet_w)) * 2.6;
                let sandbar_w = (1.0 - smoothstep(3.5, 8.5, (fz - 68.0).abs()))
                    * (1.0 - smoothstep(8.0, 16.0, (fx - 36.0).abs()))
                    * 1.40;
                h = h.max(islet_w_h - 0.85).max(sandbar_w - 0.95);

                // Gentle rolling prehistoric hills
                if h > 0.15 {
                    h += (n2 - 0.45) * 2.2 + (n3 - 0.5) * 0.55;
                }

                // Mount Boom — iconic dramatic volcano with recessed glowing magma crater!
                let vdist = p.distance(volcano_center);
                let v_cone = (1.0 - smoothstep(5.5, 29.0, vdist)).powf(1.35) * 19.5;
                // Crater bowl dipped in the middle
                let v_crater = (1.0 - smoothstep(2.5, 7.6, vdist)) * 5.2;
                let v_ridges = (n2 - 0.5) * 1.9 * (1.0 - smoothstep(4.0, 26.0, vdist));
                h += v_cone - v_crater + v_ridges;

                // Echo Canyon — dramatic flat-topped mesas/ridges in northeast
                let edist = p.distance(echo_canyon);
                let canyon_ring = (1.0 - smoothstep(11.0, 22.0, edist)) * smoothstep(5.0, 11.5, edist);
                h += canyon_ring * (3.6 + n2 * 1.6);

                // Flatten Dino Party Clearing into a cozy sunlit meadow for smooth running!
                let cdist = p.distance(party_clearing);
                let clearing_blend = 1.0 - smoothstep(7.0, 18.0, cdist);
                h = h * (1.0 - clearing_blend) + 2.25 * clearing_blend;

                // Carve shallow, drinkable Fresh Watering Ponds
                let mut in_pond = false;
                for &(pc, pr) in &ponds {
                    let pd = p.distance(pc);
                    if pd < pr + 3.5 {
                        let t = 1.0 - smoothstep(pr * 0.45, pr + 3.0, pd);
                        h = h * (1.0 - t) + (-0.28) * t;
                        if pd < pr * 0.92 {
                            in_pond = true;
                        }
                    }
                }

                // Carve squelchy shallow Mud-Bath Marsh basins
                let mut in_mud = false;
                for &(mc, mr) in &mud_pools {
                    let md = p.distance(mc);
                    if md < mr + 3.0 {
                        let t = 1.0 - smoothstep(mr * 0.5, mr + 2.8, md);
                        h = h * (1.0 - t) + 0.55 * t;
                        if md < mr * 0.88 {
                            in_mud = true;
                        }
                    }
                }

                // Assign biome
                let biome = if vdist < 6.4 {
                    Biome::VolcanoCrater
                } else if vdist < 22.5 && h > 5.2 {
                    Biome::VolcanoSlope
                } else if in_pond {
                    Biome::FreshPond
                } else if h < -0.55 {
                    Biome::DeepOcean
                } else if h < 0.12 {
                    Biome::ShallowWater
                } else if h < 0.78 {
                    Biome::Beach
                } else if in_mud || p.distance(Vec2::new(45.0, 94.0)) < 18.0 {
                    Biome::MudMarsh
                } else if edist < 18.0 && h > 3.2 {
                    Biome::EchoCanyon
                } else if fx > 90.0 && fz > 76.0 {
                    Biome::FernJungle
                } else {
                    Biome::Meadow
                };

                let idx = z * size + x;
                heights[idx] = h;
                biomes[idx] = biome;
            }
        }

        // Compute crater rim height for volcano eruptions
        let mut peak_y = 14.0_f32;
        for ang in 0..16 {
            let a = ang as f32 * std::f32::consts::TAU / 16.0;
            let rx = (volcano_center.x + a.cos() * 7.2).round() as usize;
            let rz = (volcano_center.y + a.sin() * 7.2).round() as usize;
            if rx < size && rz < size {
                peak_y = peak_y.max(heights[rz * size + rx]);
            }
        }

        Self {
            size,
            heights,
            biomes,
            volcano_center,
            volcano_peak_y: peak_y,
            party_clearing,
            ponds,
            mud_pools,
            echo_canyon,
            seed,
        }
    }

    /// Bilinearly interpolated continuous ground height at world `(x, z)`.
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        let max_c = (self.size - 2) as f32;
        let cx = x.clamp(0.0, max_c);
        let cz = z.clamp(0.0, max_c);
        let x0 = cx.floor() as usize;
        let z0 = cz.floor() as usize;
        let tx = cx - x0 as f32;
        let tz = cz - z0 as f32;

        let h00 = self.heights[z0 * self.size + x0];
        let h10 = self.heights[z0 * self.size + (x0 + 1)];
        let h01 = self.heights[(z0 + 1) * self.size + x0];
        let h11 = self.heights[(z0 + 1) * self.size + (x0 + 1)];

        let hx0 = h00 + (h10 - h00) * tx;
        let hx1 = h01 + (h11 - h01) * tx;
        hx0 + (hx1 - hx0) * tz
    }

    pub fn biome_at(&self, x: f32, z: f32) -> Biome {
        let ix = x.round().clamp(0.0, (self.size - 1) as f32) as usize;
        let iz = z.round().clamp(0.0, (self.size - 1) as f32) as usize;
        self.biomes[iz * self.size + ix]
    }

    pub fn is_walkable(&self, x: f32, z: f32) -> bool {
        if x < 4.0 || z < 4.0 || x > (self.size - 5) as f32 || z > (self.size - 5) as f32 {
            return false;
        }
        let h = self.height_at(x, z);
        // Dinosaurs can splash in shallow water/ponds up to -0.45, just not deep ocean or lava crater!
        let vdist = Vec2::new(x, z).distance(self.volcano_center);
        h > -0.48 && vdist > 8.2
    }

    pub fn is_near_drinkable_water(&self, pos: Vec2) -> bool {
        for &(pc, pr) in &self.ponds {
            if pos.distance(pc) <= pr + 3.8 {
                return true;
            }
        }
        // Shallow coastal water works for splashing & drinking too!
        let h = self.height_at(pos.x, pos.y);
        h < 0.45
    }

    pub fn is_in_mud(&self, pos: Vec2) -> bool {
        for &(mc, mr) in &self.mud_pools {
            if pos.distance(mc) <= mr * 0.95 {
                return true;
            }
        }
        false
    }

    pub fn is_in_echo_canyon(&self, pos: Vec2) -> bool {
        pos.distance(self.echo_canyon) < 17.5
    }

    #[allow(dead_code)]
    pub fn nearest_pond(&self, pos: Vec2) -> Vec2 {
        self.ponds
            .iter()
            .map(|(c, _)| *c)
            .min_by(|a, b| {
                a.distance_squared(pos)
                    .partial_cmp(&b.distance_squared(pos))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(self.party_clearing)
    }

    /// Surface height clamped above water for walking dinos
    pub fn walk_y(&self, x: f32, z: f32) -> f32 {
        self.height_at(x, z).max(WATER_LEVEL - 0.36)
    }

    pub fn surface_normal(&self, x: f32, z: f32) -> Vec3 {
        let eps = 0.7;
        let hl = self.height_at(x - eps, z);
        let hr = self.height_at(x + eps, z);
        let hd = self.height_at(x, z - eps);
        let hu = self.height_at(x, z + eps);
        Vec3::new(hl - hr, 2.0 * eps, hd - hu).normalize()
    }
}

fn hash2(x: i32, y: i32, seed: u64) -> f32 {
    let mut n = (x as u64).wrapping_mul(374761393)
        ^ (y as u64).wrapping_mul(668265263)
        ^ seed.wrapping_mul(1442695040888963407);
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    n ^= n >> 16;
    (n & 0xFFFF) as f32 / 65535.0
}

fn value_noise2(x: f32, y: f32, seed: u64) -> f32 {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);

    let v00 = hash2(x0, y0, seed);
    let v10 = hash2(x0 + 1, y0, seed);
    let v01 = hash2(x0, y0 + 1, seed);
    let v11 = hash2(x0 + 1, y0 + 1, seed);

    let vx0 = v00 + (v10 - v00) * sx;
    let vx1 = v01 + (v11 - v01) * sx;
    vx0 + (vx1 - vx0) * sy
}

pub fn fbm2(x: f32, y: f32, seed: u64) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut norm = 0.0;
    for oct in 0..4 {
        sum += value_noise2(x * freq, y * freq, seed.wrapping_add(oct * 1013)) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.04;
    }
    sum / norm
}

pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_has_walkable_clearing_ponds_mud_and_volcano() {
        let w = IslandWorld::generate(2026);
        assert!(w.is_walkable(w.party_clearing.x, w.party_clearing.y));
        assert!(w.volcano_peak_y > 12.0);
        assert!(!w.is_walkable(w.volcano_center.x, w.volcano_center.y));
        for &(pc, _) in &w.ponds {
            assert!(w.is_near_drinkable_water(pc));
        }
        for &(mc, _) in &w.mud_pools {
            assert!(w.is_in_mud(mc));
        }
    }
}
