use crate::audio::{DinoSound, SoundFx, VoiceClip};
use crate::dinos::PlayerDino;
use crate::learning::{LanguageMode, LearningState, MathDifficulty};
use crate::state::{CameraMode, CameraRig, GameSettings, GameState, PlayableDino};
use crate::volcano::{VolcanoPhase, VolcanoState};
use crate::world::{Biome, IslandWorld, MAP_SIZE};
use crate::world_render::{PickupKind, WorldPickup};
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

const PANEL_BG: egui::Color32 = egui::Color32::from_rgba_premultiplied(24, 34, 28, 224);
const PANEL_STROKE: egui::Color32 = egui::Color32::from_rgb(245, 200, 74);
const CREAM_TEXT: egui::Color32 = egui::Color32::from_rgb(255, 250, 232);

#[allow(clippy::too_many_arguments)]
pub fn draw_dino_hud(
    mut contexts: EguiContexts,
    world: Res<IslandWorld>,
    volcano: Res<VolcanoState>,
    mut state: ResMut<GameState>,
    mut rig: ResMut<CameraRig>,
    mut sound: ResMut<DinoSound>,
    mut learning: ResMut<LearningState>,
    mut settings: ResMut<GameSettings>,
    player_q: Query<(&Transform, &PlayerDino)>,
    pickups_q: Query<&WorldPickup>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    apply_kid_theme(ctx);

    let zoom = ctx.zoom_factor().max(0.5);

    // 1. Floating 3D-projected comic popups ("ROOOAAAR!!", "CHOMP!", "BOING!")
    let bg_painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("dino_world_popups"),
    ));
    if let Ok((camera, cam_gt)) = cam_q.single() {
        for pop in &state.popups {
            let rise = (pop.age / pop.duration) * 2.2;
            let wpos = pop.world_pos + Vec3::Y * rise;
            if let Ok(vp) = camera.world_to_viewport(cam_gt, wpos) {
                let alpha = (1.0 - (pop.age / pop.duration).powf(1.6)).clamp(0.0, 1.0);
                let pt = egui::pos2(vp.x / zoom, vp.y / zoom);
                let shadow = egui::Color32::from_rgba_unmultiplied(15, 20, 15, (alpha * 220.0) as u8);
                let col = egui::Color32::from_rgba_unmultiplied(
                    pop.color[0],
                    pop.color[1],
                    pop.color[2],
                    (alpha * 255.0) as u8,
                );
                let font = egui::FontId::proportional(22.0);
                bg_painter.text(pt + egui::vec2(2.0, 2.0), egui::Align2::CENTER_CENTER, &pop.text, font.clone(), shadow);
                bg_painter.text(pt, egui::Align2::CENTER_CENTER, &pop.text, font, col);
            }
        }
    }

    // 2. Top-Left: Compact Chunky Tummy, Thirst, Golden Eggs & Stars Card (never overlaps center speech!)
    egui::Area::new(egui::Id::new("dino_stats_tl"))
        .anchor(egui::Align2::LEFT_TOP, egui::vec2(14.0, 14.0))
        .show(ctx, |ui| {
            kid_frame().show(ui, |ui| {
                ui.set_max_width(248.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("DINO ISLAND")
                            .strong()
                            .size(17.5)
                            .color(egui::Color32::from_rgb(255, 224, 92)),
                    );
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(format!("Eggs: {}  Stars: {}", state.golden_eggs, state.stars))
                            .strong()
                            .size(13.5)
                            .color(egui::Color32::from_rgb(255, 236, 150)),
                    );
                });
                ui.add_space(5.0);
                draw_need_bar(
                    ui,
                    "Tummy",
                    state.tummy / 100.0,
                    egui::Color32::from_rgb(86, 214, 92),
                    if state.tummy < 35.0 { "Hungry!" } else { "Happy" },
                );
                ui.add_space(4.0);
                draw_need_bar(
                    ui,
                    "Water",
                    state.thirst / 100.0,
                    egui::Color32::from_rgb(56, 198, 245),
                    if state.thirst < 35.0 { "Thirsty!" } else { "Splashy" },
                );

                // Fun live status badges (Muddy / Chili Zoomies / Flying Height!)
                let mut badges = Vec::new();
                if state.chili_zoomies > 0.0 {
                    badges.push(("SPICY ZOOMIES!", egui::Color32::from_rgb(255, 92, 42)));
                }
                if state.muddiness > 0.25 {
                    badges.push(("MUDDY DINO!", egui::Color32::from_rgb(176, 118, 68)));
                }
                if let Ok((_, p)) = player_q.single() {
                    if p.species.can_fly() {
                        badges.push(("FLYING!", egui::Color32::from_rgb(255, 166, 62)));
                    }
                }
                if !badges.is_empty() {
                    ui.add_space(5.0);
                    ui.horizontal_wrapped(|ui| {
                        for (txt, col) in badges {
                            egui::Frame::NONE
                                .fill(col)
                                .corner_radius(egui::CornerRadius::same(8))
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(txt)
                                            .strong()
                                            .size(13.0)
                                            .color(egui::Color32::from_rgb(25, 18, 12)),
                                    );
                                });
                        }
                    });
                }
            });
        });

    // 3. Top-Center: Friendly Cartoon Speech Bubble whenever your dinosaur speaks!
    if let Some(ref sp) = state.speech {
        egui::Area::new(egui::Id::new("dino_speech_bubble"))
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 14.0))
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgba_unmultiplied(255, 252, 236, 244))
                    .stroke(egui::Stroke::new(3.0, egui::Color32::from_rgb(54, 150, 72)))
                    .corner_radius(egui::CornerRadius::same(18))
                    .inner_margin(egui::Margin::symmetric(16, 8))
                    .show(ui, |ui| {
                        ui.set_max_width(410.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{} says:", sp.speaker))
                                    .strong()
                                    .size(13.0)
                                    .color(egui::Color32::from_rgb(38, 122, 54)),
                            );
                            ui.label(
                                egui::RichText::new(&sp.text)
                                    .strong()
                                    .size(16.0)
                                    .color(egui::Color32::from_rgb(28, 34, 30)),
                            );
                        });
                    });
            });
    }

    // 4. Top-Right: Giant Fun Controls (Camera POV, ERUPT Volcano, Teach Rex, Sound, Parent Gear)
    egui::Area::new(egui::Id::new("dino_controls_tr"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-14.0, 14.0))
        .show(ctx, |ui| {
            kid_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    // Camera POV Toggle!
                    let pov_btn = egui::Button::new(
                        egui::RichText::new(format!("View: {} [V]", rig.mode.label()))
                            .strong()
                            .size(15.0)
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(54, 134, 212))
                    .corner_radius(egui::CornerRadius::same(10));
                    if ui.add_sized([165.0, 38.0], pov_btn).clicked() {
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
                        sound.play_sfx(SoundFx::UiPop);
                    }

                    // Giant Volcano Erupt Button!
                    let erupt_label = match volcano.phase {
                        VolcanoPhase::Calm => "VOLCANO BOOM! [B]",
                        VolcanoPhase::Rumbling => "RUMBLING...",
                        VolcanoPhase::Erupting => "ERUPTING!!",
                    };
                    let erupt_col = if volcano.phase == VolcanoPhase::Calm {
                        egui::Color32::from_rgb(224, 72, 34)
                    } else {
                        egui::Color32::from_rgb(255, 140, 26)
                    };
                    let erupt_btn = egui::Button::new(
                        egui::RichText::new(erupt_label)
                            .strong()
                            .size(15.0)
                            .color(egui::Color32::WHITE),
                    )
                    .fill(erupt_col)
                    .corner_radius(egui::CornerRadius::same(10));
                    if ui.add_sized([166.0, 38.0], erupt_btn).clicked() {
                        state.trigger_erupt_now = true;
                    }
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    // Teach Rex! UK Year 1 Maths Star Button
                    let teach_btn = egui::Button::new(
                        egui::RichText::new("Teach T-Rex! (Maths)")
                            .strong()
                            .size(14.5)
                            .color(egui::Color32::from_rgb(24, 24, 18)),
                    )
                    .fill(egui::Color32::from_rgb(255, 214, 68))
                    .corner_radius(egui::CornerRadius::same(10));
                    if ui.add_sized([172.0, 34.0], teach_btn).clicked()
                        && learning.active_challenge.is_none()
                    {
                        learning.start_new_challenge(&mut state, &mut sound);
                    }

                    // Sound Mute toggle
                    let snd_txt = if state.sound_muted { "Sound: OFF" } else { "Sound: ON" };
                    let snd_btn = egui::Button::new(
                        egui::RichText::new(snd_txt)
                            .strong()
                            .size(13.5)
                            .color(CREAM_TEXT),
                    )
                    .fill(egui::Color32::from_rgb(56, 76, 62))
                    .corner_radius(egui::CornerRadius::same(10));
                    if ui.add_sized([92.0, 34.0], snd_btn).clicked() {
                        state.sound_muted = !state.sound_muted;
                        sound.set_muted(state.sound_muted);
                    }

                    // Keys / Help toggle
                    let help_btn = egui::Button::new(
                        egui::RichText::new("?").strong().size(15.0).color(CREAM_TEXT),
                    )
                    .fill(egui::Color32::from_rgb(56, 76, 62))
                    .corner_radius(egui::CornerRadius::same(10));
                    if ui.add_sized([32.0, 34.0], help_btn).clicked() {
                        state.show_help = !state.show_help;
                    }

                    // Tiny Parent Settings button
                    let parent_btn = egui::Button::new(
                        egui::RichText::new("Dad").strong().size(13.0).color(CREAM_TEXT),
                    )
                    .fill(egui::Color32::from_rgb(66, 60, 82))
                    .corner_radius(egui::CornerRadius::same(10));
                    if ui.add_sized([44.0, 34.0], parent_btn).clicked() {
                        learning.show_parent_panel = !learning.show_parent_panel;
                        learning.parent_gate_open = false;
                        learning.parent_gate_input.clear();
                    }
                });
            });
        });

    // 5. Bottom-Center: Playable Dinosaur Switcher + Big Action Toy Bar!
    egui::Area::new(egui::Id::new("dino_bottom_bar"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(-70.0, -14.0))
        .show(ctx, |ui| {
            kid_frame().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    // Row 1: Big tactile action buttons for current dino!
                    ui.horizontal(|ui| {
                        let act_btn = egui::Button::new(
                            egui::RichText::new(format!("{}  [Space]", state.active_dino.action_label()))
                                .strong()
                                .size(17.0)
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(235, 118, 36))
                        .corner_radius(egui::CornerRadius::same(12));
                        if ui.add_sized([180.0, 42.0], act_btn).clicked() {
                            state.trigger_action = true;
                        }

                        let stomp_label = if state.active_dino.can_fly() {
                            "SWOOP DOWN  [F]"
                        } else {
                            "STOMP!  [F]"
                        };
                        let stomp_btn = egui::Button::new(
                            egui::RichText::new(stomp_label)
                                .strong()
                                .size(15.5)
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(156, 86, 212))
                        .corner_radius(egui::CornerRadius::same(12));
                        if ui.add_sized([148.0, 42.0], stomp_btn).clicked() {
                            state.trigger_stomp = true;
                        }

                        let eat_btn = egui::Button::new(
                            egui::RichText::new("CHOMP / DRINK  [E]")
                                .strong()
                                .size(15.0)
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(46, 166, 88))
                        .corner_radius(egui::CornerRadius::same(12));
                        if ui.add_sized([166.0, 42.0], eat_btn).clicked() {
                            state.trigger_eat_drink = true;
                        }

                        // Silly Hat Cycler!
                        let hat_btn = egui::Button::new(
                            egui::RichText::new(format!("Hat: {}", state.hat.label()))
                                .strong()
                                .size(14.5)
                                .color(egui::Color32::from_rgb(30, 24, 16)),
                        )
                        .fill(egui::Color32::from_rgb(246, 206, 82))
                        .corner_radius(egui::CornerRadius::same(12));
                        if ui.add_sized([132.0, 42.0], hat_btn).clicked() {
                            if !state.unlocked_hats.is_empty() {
                                let cur_idx = state
                                    .unlocked_hats
                                    .iter()
                                    .position(|h| *h == state.hat)
                                    .unwrap_or(0);
                                let next = state.unlocked_hats[(cur_idx + 1) % state.unlocked_hats.len()];
                                state.hat = next;
                                sound.play_sfx(SoundFx::UiPop);
                                sound.play_voice(VoiceClip::NewHat);
                                let speaker = state.active_dino.name();
                                state.say(
                                    speaker,
                                    format!("Ooh la la! Look at my {}!", next.label()),
                                    3.0,
                                );
                            }
                        }
                    });

                    ui.add_space(7.0);

                    // Row 2: 4 Playable Dinosaur Switcher Cards (Keys 1-4)!
                    ui.horizontal(|ui| {
                        for (idx, species) in PlayableDino::ALL.iter().enumerate() {
                            let active = state.active_dino == *species;
                            let rgb = species.color_rgb();
                            let fill = if active {
                                egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2])
                            } else {
                                egui::Color32::from_rgb(
                                    (rgb[0] as f32 * 0.36) as u8,
                                    (rgb[1] as f32 * 0.36) as u8,
                                    (rgb[2] as f32 * 0.36) as u8,
                                )
                            };
                            let stroke = if active {
                                egui::Stroke::new(3.0, egui::Color32::from_rgb(255, 240, 120))
                            } else {
                                egui::Stroke::new(1.5, egui::Color32::from_rgb(120, 140, 125))
                            };
                            let btn = egui::Button::new(
                                egui::RichText::new(format!(
                                    "[{}] {}\n{}",
                                    idx + 1,
                                    species.name(),
                                    species.subtitle()
                                ))
                                .strong()
                                .size(14.0)
                                .color(egui::Color32::WHITE),
                            )
                            .fill(fill)
                            .stroke(stroke)
                            .corner_radius(egui::CornerRadius::same(12));
                            if ui.add_sized([155.0, 48.0], btn).clicked() {
                                state.trigger_switch_dino = Some(*species);
                            }
                        }
                    });
                });
            });
        });

    // 6. Bottom-Right: Clickable Colorful Island Minimap!
    egui::Area::new(egui::Id::new("dino_minimap"))
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-14.0, -14.0))
        .show(ctx, |ui| {
            kid_frame().show(ui, |ui| {
                let map_px = 148.0;
                let (rect, resp) =
                    ui.allocate_exact_size(egui::vec2(map_px, map_px), egui::Sense::click_and_drag());
                let p = ui.painter_at(rect);

                // Ocean backdrop
                p.rect_filled(rect, 10.0, egui::Color32::from_rgb(24, 118, 152));

                // Sample terrain biome grid smoothly (step 4 -> 40x40 fast cells)
                let step = 4usize;
                let cell = map_px / (MAP_SIZE as f32 / step as f32);
                for gz in (0..MAP_SIZE).step_by(step) {
                    for gx in (0..MAP_SIZE).step_by(step) {
                        let b = world.biomes[gz * MAP_SIZE + gx];
                        if b == Biome::DeepOcean {
                            continue;
                        }
                        let col = match b {
                            Biome::ShallowWater => egui::Color32::from_rgb(62, 178, 192),
                            Biome::Beach => egui::Color32::from_rgb(232, 208, 134),
                            Biome::FreshPond => egui::Color32::from_rgb(74, 212, 240),
                            Biome::Meadow => egui::Color32::from_rgb(84, 186, 72),
                            Biome::FernJungle => egui::Color32::from_rgb(46, 138, 54),
                            Biome::MudMarsh => egui::Color32::from_rgb(122, 104, 60),
                            Biome::EchoCanyon => egui::Color32::from_rgb(196, 118, 72),
                            Biome::VolcanoSlope => egui::Color32::from_rgb(94, 76, 82),
                            Biome::VolcanoCrater => egui::Color32::from_rgb(255, 96, 26),
                            Biome::DeepOcean => continue,
                        };
                        let x0 = rect.left() + (gx as f32 / MAP_SIZE as f32) * map_px;
                        let y0 = rect.top() + (gz as f32 / MAP_SIZE as f32) * map_px;
                        p.rect_filled(
                            egui::Rect::from_min_size(egui::pos2(x0, y0), egui::vec2(cell + 0.6, cell + 0.6)),
                            0.0,
                            col,
                        );
                    }
                }

                let to_mini = |wx: f32, wz: f32| -> egui::Pos2 {
                    egui::pos2(
                        rect.left() + (wx / MAP_SIZE as f32) * map_px,
                        rect.top() + (wz / MAP_SIZE as f32) * map_px,
                    )
                };

                // Golden Eggs & Rainbow Math Geodes dots on minimap
                for pk in &pickups_q {
                    if !pk.active {
                        continue;
                    }
                    let mp = to_mini(pk.base_pos.x, pk.base_pos.z);
                    match pk.kind {
                        PickupKind::GoldenEgg => {
                            p.circle_filled(mp, 3.0, egui::Color32::from_rgb(255, 224, 52));
                        }
                        PickupKind::MathGeode => {
                            p.circle_filled(mp, 3.5, egui::Color32::from_rgb(76, 232, 255));
                        }
                        _ => {}
                    }
                }

                // Glowing Mount Boom marker
                let vp = to_mini(world.volcano_center.x, world.volcano_center.y);
                p.circle_filled(vp, 5.5, egui::Color32::from_rgb(255, 86, 24));
                p.circle_stroke(vp, 6.5, egui::Stroke::new(1.5, egui::Color32::YELLOW));

                // Active Player Dinosaur marker!
                if let Ok((ptf, _)) = player_q.single() {
                    let pp = to_mini(ptf.translation.x, ptf.translation.z);
                    p.circle_filled(pp, 5.5, egui::Color32::WHITE);
                    p.circle_filled(pp, 3.6, egui::Color32::from_rgb(64, 232, 92));
                }

                // Clicking anywhere on the minimap sends your dino running/flying there!
                if resp.clicked() || resp.dragged() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let nx = ((pos.x - rect.left()) / map_px).clamp(0.05, 0.95) * MAP_SIZE as f32;
                        let nz = ((pos.y - rect.top()) / map_px).clamp(0.05, 0.95) * MAP_SIZE as f32;
                        state.click_move_target = Some(Vec2::new(nx, nz));
                    }
                }
            });
        });

    // 7. Quick Controls Help Card (if '?' clicked)
    if state.show_help {
        egui::Window::new("How to Play Dino Island")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_min_width(420.0);
                ui.label(egui::RichText::new("Move: Arrow Keys / WASD  — OR click anywhere on the island!").size(15.5));
                ui.label(egui::RichText::new("Big Dino Power: SPACE  (Roar / Fly Up / Charge / Mega Stomp)").size(15.5));
                ui.label(egui::RichText::new("Ground Stomp / Swoop Down: F").size(15.5));
                ui.label(egui::RichText::new("Eat / Drink at Ponds: Walk close or press E").size(15.5));
                ui.label(egui::RichText::new("Switch Dinosaur: Keys 1, 2, 3, 4  (or click cards below)").size(15.5));
                ui.label(egui::RichText::new("Camera / Dino Eyes POV: Press V or scroll mouse wheel!").size(15.5));
                ui.label(egui::RichText::new("Erupt Volcano Now: Press B or click VOLCANO BOOM!").size(15.5));
                ui.add_space(10.0);
                if ui.button(egui::RichText::new("Let's Play!").strong().size(16.0)).clicked() {
                    state.show_help = false;
                }
            });
    }

    // 8. Parent Settings Drawer (behind simple adult sum so kids stay in play!)
    if learning.show_parent_panel {
        egui::Window::new("Parent Settings (UK Year 1 & Languages)")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_min_width(400.0);
                if !learning.parent_gate_open {
                    let (a, b) = learning.parent_gate_pair;
                    ui.label(
                        egui::RichText::new(format!("Grown-up check: What is {} + {} ?", a, b))
                            .strong()
                            .size(16.0),
                    );
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut learning.parent_gate_input);
                        if ui.button("Unlock").clicked() {
                            if learning.parent_gate_input.trim().parse::<u8>().ok() == Some(a + b) {
                                learning.parent_gate_open = true;
                            }
                        }
                        if ui.button("Close").clicked() {
                            learning.show_parent_panel = false;
                        }
                    });
                } else {
                    ui.label(egui::RichText::new("UK Year 1 Maths Level").strong().size(15.5));
                    for d in [MathDifficulty::Year1BondsTo10, MathDifficulty::Year1FullTo20] {
                        ui.radio_value(&mut learning.difficulty, d, d.label());
                    }
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Gentle Check-In Frequency").strong().size(15.5));
                    ui.horizontal(|ui| {
                        for (label, secs) in [("Manual / Geodes Only", 0.0_f32), ("Every 2 min", 120.0), ("Every 4 min", 240.0)] {
                            if ui.selectable_label((learning.periodic_interval_secs - secs).abs() < 1.0, label).clicked() {
                                learning.periodic_interval_secs = secs;
                                learning.periodic_countdown = secs;
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Voice Language (Phase 2 German Ready)").strong().size(15.5));
                    ui.radio_value(&mut learning.language, LanguageMode::EnglishUk, "English (UK Voices Active)");
                    ui.radio_value(
                        &mut learning.language,
                        LanguageMode::EnglishPlusGermanPreview,
                        "English + Playful German Words (Coming in Phase 2!)",
                    );
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Graphics").strong().size(15.5));
                    let mut glow = settings.glow_effects;
                    if ui
                        .checkbox(&mut glow, "Glow effects (turn off if the game feels slow)")
                        .changed()
                    {
                        settings.glow_effects = glow;
                        settings.save();
                    }
                    ui.add_space(8.0);
                    ui.label(format!("Questions taught to T-Rex so far: {}", learning.questions_solved));
                    ui.add_space(8.0);
                    if ui.button(egui::RichText::new("Done").strong().size(15.0)).clicked() {
                        learning.show_parent_panel = false;
                    }
                }
            });
    }

    // 9. Joyful "Teach T-Rex!" UK Year 1 Interactive Card (when triggered!)
    let mut picked_choice: Option<u8> = None;
    let mut repeat_voice = false;
    let mut close_card = false;
    if let Some(ref ch) = learning.active_challenge {
        egui::Area::new(egui::Id::new("teach_rex_overlay"))
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -10.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgba_unmultiplied(255, 250, 228, 252))
                    .stroke(egui::Stroke::new(4.5, egui::Color32::from_rgb(56, 168, 72)))
                    .corner_radius(egui::CornerRadius::same(22))
                    .inner_margin(egui::Margin::same(24))
                    .show(ui, |ui| {
                        ui.set_min_width(480.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new(ch.topic_tag)
                                    .strong()
                                    .size(14.5)
                                    .color(egui::Color32::from_rgb(42, 134, 62)),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(&ch.prompt_text)
                                    .strong()
                                    .size(22.0)
                                    .color(egui::Color32::from_rgb(28, 36, 30)),
                            );
                            ui.add_space(10.0);

                            // Giant crisp equation box
                            egui::Frame::NONE
                                .fill(egui::Color32::from_rgb(42, 62, 48))
                                .corner_radius(egui::CornerRadius::same(14))
                                .inner_margin(egui::Margin::symmetric(28, 12))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(&ch.equation_big)
                                            .strong()
                                            .size(38.0)
                                            .color(egui::Color32::from_rgb(255, 234, 96)),
                                    );
                                });

                            ui.add_space(12.0);
                            // Visual countable colourful melons/berries so a Year 1 child can count right on screen!
                            draw_visual_counting_dots(ui, ch.visual_a, ch.visual_b, ch.is_subtraction);

                            ui.add_space(14.0);
                            if let Some((ref fb, _)) = ch.feedback {
                                ui.label(
                                    egui::RichText::new(fb)
                                        .strong()
                                        .size(16.5)
                                        .color(egui::Color32::from_rgb(212, 86, 26)),
                                );
                                ui.add_space(8.0);
                            }

                            // 3 Giant Colourful Answer Buttons!
                            let btn_colors = [
                                egui::Color32::from_rgb(56, 166, 92),
                                egui::Color32::from_rgb(52, 146, 224),
                                egui::Color32::from_rgb(236, 124, 42),
                            ];
                            ui.horizontal(|ui| {
                                ui.add_space(44.0);
                                for (i, &choice) in ch.choices.iter().enumerate() {
                                    let b = egui::Button::new(
                                        egui::RichText::new(format!("{}", choice))
                                            .strong()
                                            .size(34.0)
                                            .color(egui::Color32::WHITE),
                                    )
                                    .fill(btn_colors[i % 3])
                                    .corner_radius(egui::CornerRadius::same(16));
                                    if ui.add_sized([116.0, 74.0], b).clicked() {
                                        picked_choice = Some(choice);
                                    }
                                    ui.add_space(14.0);
                                }
                            });

                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                ui.add_space(95.0);
                                if ui
                                    .add_sized(
                                        [140.0, 34.0],
                                        egui::Button::new(
                                            egui::RichText::new("Hear Again")
                                                .strong()
                                                .size(14.5)
                                                .color(egui::Color32::WHITE),
                                        )
                                        .fill(egui::Color32::from_rgb(66, 124, 180))
                                        .corner_radius(egui::CornerRadius::same(10)),
                                    )
                                    .clicked()
                                {
                                    repeat_voice = true;
                                }
                                ui.add_space(12.0);
                                if ui
                                    .add_sized(
                                        [140.0, 34.0],
                                        egui::Button::new(
                                            egui::RichText::new("Back to Play")
                                                .strong()
                                                .size(14.5)
                                                .color(egui::Color32::from_rgb(50, 50, 50)),
                                        )
                                        .fill(egui::Color32::from_rgb(225, 220, 200))
                                        .corner_radius(egui::CornerRadius::same(10)),
                                    )
                                    .clicked()
                                {
                                    close_card = true;
                                }
                            });
                        });
                    });
            });
    }

    if repeat_voice {
        if let Some(ref ch) = learning.active_challenge {
            sound.play_lesson(&ch.voice_seq);
        }
    }
    if let Some(ans) = picked_choice {
        learning.submit_answer(ans, &mut state, &mut sound);
    }
    if close_card {
        learning.active_challenge = None;
    }

    state.pointer_over_ui = ctx.is_pointer_over_egui() || ctx.egui_wants_pointer_input();
    Ok(())
}

fn draw_visual_counting_dots(ui: &mut egui::Ui, a: u8, b: u8, is_sub: bool) {
    let total_w = 436.0;
    let total_h = 68.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(total_w, total_h), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 12.0, egui::Color32::from_rgb(242, 236, 212));

    let draw_grid = |x_left: f32, max_cols: u8, count: u8, crossed: u8, col: egui::Color32, cell_w: f32| {
        let rows = if count > max_cols { 2 } else { 1 };
        let r = 9.5_f32;
        for i in 0..count {
            let row = i / max_cols;
            let c = i % max_cols;
            let cx = x_left + c as f32 * cell_w;
            let cy = if rows == 1 {
                rect.center().y
            } else {
                rect.top() + 20.0 + row as f32 * 27.0
            };
            let center = egui::pos2(cx, cy);
            let is_crossed = i >= count.saturating_sub(crossed);
            let fill = if is_crossed {
                egui::Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 80)
            } else {
                col
            };
            p.circle_filled(center, r, fill);
            p.circle_stroke(center, r, egui::Stroke::new(1.5, egui::Color32::from_rgb(40, 60, 42)));
            if is_crossed {
                p.line_segment(
                    [center - egui::vec2(7.5, 7.5), center + egui::vec2(7.5, 7.5)],
                    egui::Stroke::new(2.6, egui::Color32::from_rgb(220, 42, 36)),
                );
            }
        }
    };

    if is_sub {
        // UK Year 1 Tens-frame layout (up to 10 per row, crossed out clearly!)
        draw_grid(
            rect.left() + 34.0,
            10,
            a.min(20),
            b.min(a),
            egui::Color32::from_rgb(76, 198, 86),
            38.0,
        );
    } else if b == 0 {
        // Halving: show TWO equal rows of a/2 so kids can visually SEE half!
        let half = (a / 2).max(1);
        let cell_w = (360.0 / half.max(5) as f32).min(38.0);
        let start_x = rect.center().x - ((half as f32 - 1.0) * cell_w) * 0.5;
        draw_grid(start_x, half, a.min(20), 0, egui::Color32::from_rgb(242, 168, 42), cell_w);
    } else {
        // Addition: Group A (left, green 5-frame) + Group B (right, berry 5-frame)!
        draw_grid(
            rect.left() + 28.0,
            5,
            a.min(10),
            0,
            egui::Color32::from_rgb(76, 198, 86),
            34.0,
        );
        p.text(
            egui::pos2(rect.center().x, rect.center().y),
            egui::Align2::CENTER_CENTER,
            "+",
            egui::FontId::proportional(28.0),
            egui::Color32::from_rgb(46, 56, 48),
        );
        draw_grid(
            rect.center().x + 36.0,
            5,
            b.min(10),
            0,
            egui::Color32::from_rgb(235, 76, 108),
            34.0,
        );
    }
}

fn draw_need_bar(ui: &mut egui::Ui, label: &str, frac: f32, fill: egui::Color32, status: &str) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("{:<6}", label))
                .strong()
                .size(14.5)
                .color(CREAM_TEXT),
        );
        let (rect, _) = ui.allocate_exact_size(egui::vec2(142.0, 18.0), egui::Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 9.0, egui::Color32::from_rgb(16, 22, 18));
        let w = (rect.width() * frac.clamp(0.05, 1.0)).max(12.0);
        p.rect_filled(
            egui::Rect::from_min_size(rect.min, egui::vec2(w, rect.height())),
            9.0,
            fill,
        );
        p.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            status,
            egui::FontId::proportional(12.5),
            egui::Color32::from_rgb(20, 26, 22),
        );
    });
}

fn kid_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(PANEL_BG)
        .stroke(egui::Stroke::new(2.2, PANEL_STROKE))
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(egui::Margin::symmetric(12, 10))
}

fn apply_kid_theme(ctx: &egui::Context) {
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let mut style = (*ctx.style_of(theme)).clone();
        style.visuals.window_corner_radius = egui::CornerRadius::same(16);
        style.visuals.window_fill = PANEL_BG;
        style.visuals.window_stroke = egui::Stroke::new(2.5, PANEL_STROKE);
        style.visuals.override_text_color = Some(CREAM_TEXT);
        ctx.set_style_of(theme, style);
    }
}
