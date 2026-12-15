use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// The 4 playable dinosaur species (plus Stegosaurus & Compsognathus as friendly AI wildlife).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayableDino {
    TRex,
    Pterodactyl,
    Triceratops,
    Brachiosaurus,
}

impl PlayableDino {
    pub const ALL: [PlayableDino; 4] = [
        PlayableDino::TRex,
        PlayableDino::Pterodactyl,
        PlayableDino::Triceratops,
        PlayableDino::Brachiosaurus,
    ];

    pub fn name(self) -> &'static str {
        match self {
            PlayableDino::TRex => "T-Rex",
            PlayableDino::Pterodactyl => "Pterodactyl",
            PlayableDino::Triceratops => "Triceratops",
            PlayableDino::Brachiosaurus => "Brachiosaurus",
        }
    }

    pub fn action_label(self) -> &'static str {
        match self {
            PlayableDino::TRex => "ROAR!",
            PlayableDino::Pterodactyl => "FLAP UP!",
            PlayableDino::Triceratops => "CHARGE!",
            PlayableDino::Brachiosaurus => "MEGA STOMP!",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            PlayableDino::TRex => "Big Roar & Stomp",
            PlayableDino::Pterodactyl => "Fly Over Volcano",
            PlayableDino::Triceratops => "Smash Boulders",
            PlayableDino::Brachiosaurus => "Tall Tree Muncher",
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            PlayableDino::TRex => 9.8,
            PlayableDino::Pterodactyl => 14.5,
            PlayableDino::Triceratops => 8.6,
            PlayableDino::Brachiosaurus => 6.8,
        }
    }

    pub fn eye_height(self) -> f32 {
        match self {
            PlayableDino::TRex => 2.65,
            PlayableDino::Pterodactyl => 0.85,
            PlayableDino::Triceratops => 1.45,
            PlayableDino::Brachiosaurus => 5.65,
        }
    }

    pub fn can_fly(self) -> bool {
        matches!(self, PlayableDino::Pterodactyl)
    }

    pub fn color_rgb(self) -> [u8; 3] {
        match self {
            PlayableDino::TRex => [76, 175, 80],
            PlayableDino::Pterodactyl => [239, 118, 56],
            PlayableDino::Triceratops => [66, 152, 214],
            PlayableDino::Brachiosaurus => [146, 108, 208],
        }
    }
}

/// Fun unlockable hats rendered right on top of the active dinosaur's head!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DinoHat {
    None,
    LeafCrown,
    PartyHat,
    GoldCrown,
    VolcanoHelmet,
    StarShades,
}

impl DinoHat {
    pub const ALL: [DinoHat; 6] = [
        DinoHat::None,
        DinoHat::LeafCrown,
        DinoHat::PartyHat,
        DinoHat::GoldCrown,
        DinoHat::VolcanoHelmet,
        DinoHat::StarShades,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DinoHat::None => "No Hat",
            DinoHat::LeafCrown => "Leaf Crown",
            DinoHat::PartyHat => "Party Hat",
            DinoHat::GoldCrown => "Gold Crown",
            DinoHat::VolcanoHelmet => "Lava Helmet",
            DinoHat::StarShades => "Cool Shades",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraMode {
    /// Cozy Archipelago-style island overview gently following your dino
    IslandOverview,
    /// Low behind-the-tail / behind-the-wings chase cam
    ChaseCam,
    /// First-person "Dino Eyes" right from the dinosaur's head!
    DinoEyesPov,
}

impl CameraMode {
    pub fn next(self) -> Self {
        match self {
            CameraMode::IslandOverview => CameraMode::ChaseCam,
            CameraMode::ChaseCam => CameraMode::DinoEyesPov,
            CameraMode::DinoEyesPov => CameraMode::IslandOverview,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CameraMode::IslandOverview => "Island View",
            CameraMode::ChaseCam => "Close Follow",
            CameraMode::DinoEyesPov => "Dino Eyes!",
        }
    }
}

#[derive(Resource)]
pub struct CameraRig {
    pub mode: CameraMode,
    /// Smoothly interpolated overview/chase distance (scrolling down below 4.8 enters DinoEyesPov!)
    pub distance: f32,
    pub target_distance: f32,
    pub yaw: f32,
    pub target_yaw: f32,
    pub pitch: f32,
    pub target_pitch: f32,
    pub focus: Vec3,
    pub shake_intensity: f32,
    pub last_cursor: Option<Vec2>,
    /// Set when ShowcaseRunner wants direct manual camera positioning
    pub showcase_override: Option<(Vec3, Vec3)>,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            mode: CameraMode::IslandOverview,
            distance: 22.0,
            target_distance: 22.0,
            yaw: 0.35,
            target_yaw: 0.35,
            pitch: 0.56,
            target_pitch: 0.56,
            focus: Vec3::new(80.0, 2.0, 108.0),
            shake_intensity: 0.0,
            last_cursor: None,
            showcase_override: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct FloatingPopup {
    pub world_pos: Vec3,
    pub text: String,
    pub color: [u8; 3],
    pub age: f32,
    pub duration: f32,
}

#[derive(Debug, Clone)]
pub struct SpeechBubble {
    pub speaker: String,
    pub text: String,
    pub timer: f32,
}

#[derive(Resource)]
pub struct GameState {
    pub active_dino: PlayableDino,
    pub hat: DinoHat,
    pub unlocked_hats: Vec<DinoHat>,
    /// 0.0..=100.0 (never kills — just triggers silly tummy rumbles & dramatic sniff lines!)
    pub tummy: f32,
    /// 0.0..=100.0 (never kills — just triggers thirsty comments & giant slurps at ponds!)
    pub thirst: f32,
    /// How muddy Rex currently is (0.0..=1.0), washed off by splashing in water!
    pub muddiness: f32,
    /// Remaining seconds of spicy volcano chili pepper super-speed zoomies!
    pub chili_zoomies: f32,
    /// Remaining seconds of funny bonk-bounce dizzy giggle after catching a lava boulder
    pub bonk_giggle: f32,
    /// Collected goodies
    pub stars: u32,
    pub golden_eggs: u32,
    pub melons_eaten: u32,
    pub friends_cheered: u32,
    pub roars_count: u32,
    pub eruptions_witnessed: u32,
    /// Cooldown timers for player abilities
    pub action_cooldown: f32,
    pub stomp_cooldown: f32,
    pub bite_anim: f32,
    pub roar_anim: f32,
    pub stomp_anim: f32,
    pub charge_timer: f32,
    /// Click-to-move destination (cleared when keys are pressed or reached)
    pub click_move_target: Option<Vec2>,
    /// Pending UI button triggers (so kid can click HUD buttons OR press keys)
    pub trigger_action: bool,
    pub trigger_stomp: bool,
    pub trigger_eat_drink: bool,
    pub trigger_erupt_now: bool,
    pub trigger_switch_dino: Option<PlayableDino>,
    /// Current cartoon speech bubble
    pub speech: Option<SpeechBubble>,
    /// Floating 3D-projected feedback popups ("+1 STAR!", "CHOMP!", "SLURP!", "BOING!")
    pub popups: Vec<FloatingPopup>,
    /// Ambient tummy/thirst voice cooldown so Rex doesn't spam
    pub need_comment_cooldown: f32,
    pub idle_chat_timer: f32,
    /// UI interaction guard
    pub pointer_over_ui: bool,
    pub show_help: bool,
    pub sound_muted: bool,
    /// World seed for regenerating a fresh island
    pub world_seed: u64,
}

impl GameState {
    pub fn new(_assets_dir: PathBuf) -> Self {
        Self {
            active_dino: PlayableDino::TRex,
            hat: DinoHat::LeafCrown,
            unlocked_hats: vec![DinoHat::None, DinoHat::LeafCrown, DinoHat::PartyHat],
            tummy: 82.0,
            thirst: 85.0,
            muddiness: 0.0,
            chili_zoomies: 0.0,
            bonk_giggle: 0.0,
            stars: 0,
            golden_eggs: 0,
            melons_eaten: 0,
            friends_cheered: 0,
            roars_count: 0,
            eruptions_witnessed: 0,
            action_cooldown: 0.0,
            stomp_cooldown: 0.0,
            bite_anim: 0.0,
            roar_anim: 0.0,
            stomp_anim: 0.0,
            charge_timer: 0.0,
            click_move_target: None,
            trigger_action: false,
            trigger_stomp: false,
            trigger_eat_drink: false,
            trigger_erupt_now: false,
            trigger_switch_dino: None,
            speech: Some(SpeechBubble {
                speaker: "T-Rex".to_string(),
                text: "ROOOAAR! Welcome to Dino Island! Let's explore Mount Boom!".to_string(),
                timer: 5.5,
            }),
            popups: Vec::new(),
            need_comment_cooldown: 10.0,
            idle_chat_timer: 18.0,
            pointer_over_ui: false,
            show_help: false,
            sound_muted: false,
            world_seed: 2026,
        }
    }

    pub fn say(&mut self, speaker: &str, text: impl Into<String>, secs: f32) {
        self.speech = Some(SpeechBubble {
            speaker: speaker.to_string(),
            text: text.into(),
            timer: secs,
        });
    }

    pub fn popup(&mut self, world_pos: Vec3, text: impl Into<String>, color: [u8; 3]) {
        self.popups.push(FloatingPopup {
            world_pos,
            text: text.into(),
            color,
            age: 0.0,
            duration: 1.85,
        });
    }

    pub fn unlock_next_hat(&mut self) -> Option<DinoHat> {
        for h in DinoHat::ALL {
            if !self.unlocked_hats.contains(&h) {
                self.unlocked_hats.push(h);
                self.hat = h;
                return Some(h);
            }
        }
        None
    }
}

#[derive(Resource)]
pub struct AssetBank {
    pub cube: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub plane: Handle<Mesh>,
    pub mat_bark: Handle<StandardMaterial>,
    pub mat_palm_leaf: Handle<StandardMaterial>,
    pub mat_fern_leaf: Handle<StandardMaterial>,
    pub mat_rock: Handle<StandardMaterial>,
    pub mat_volcanic_rock: Handle<StandardMaterial>,
    pub mat_lava_glow: Handle<StandardMaterial>,
    pub mat_melon: Handle<StandardMaterial>,
    pub mat_berry: Handle<StandardMaterial>,
    pub mat_chili: Handle<StandardMaterial>,
    pub mat_gold_egg: Handle<StandardMaterial>,
    pub mat_geode: Handle<StandardMaterial>,
    pub mat_math_geode: Handle<StandardMaterial>,
    pub mat_mud_puddle: Handle<StandardMaterial>,
    pub mat_pond_lily: Handle<StandardMaterial>,
    pub mat_smoke: Handle<StandardMaterial>,
    pub mat_spark: Handle<StandardMaterial>,
    pub mat_water_splash: Handle<StandardMaterial>,
    pub mat_mud_splash: Handle<StandardMaterial>,
    pub mat_bubble: Handle<StandardMaterial>,
    pub mat_confetti: Vec<Handle<StandardMaterial>>,
}

/// Choices that should survive between play sessions, kept in a small JSON file
/// (`~/.config/dino-island/settings.json`).
#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameSettings {
    /// Soft glow around lava, sparks and treasure. It costs some graphics power, so the
    /// Dad panel can switch it off on an older laptop.
    pub glow_effects: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self { glow_effects: true }
    }
}

impl GameSettings {
    fn file_path() -> Option<PathBuf> {
        let config_dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
        Some(config_dir.join("dino-island").join("settings.json"))
    }

    /// The saved settings, or the defaults if there are none yet (or they can't be read).
    pub fn load() -> Self {
        Self::file_path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default()
    }

    /// Best effort: a read-only home directory just means the choice lasts for this session.
    pub fn save(&self) {
        let Some(path) = Self::file_path() else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}
