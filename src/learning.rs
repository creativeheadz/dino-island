use crate::audio::{DinoSound, SoundFx, VoiceClip};
use crate::state::GameState;
use bevy::prelude::*;
use rand::Rng;

/// Language pack selector (Phase 1 ships British English; Phase 2 plugs playful German words right in!)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageMode {
    EnglishUk,
    EnglishPlusGermanPreview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathDifficulty {
    /// UK Year 1 Starter: Number bonds & addition up to 10
    Year1BondsTo10,
    /// UK Year 1 Full: Addition & subtraction up to 20, doubles, halves, counting in 2s/5s/10s!
    Year1FullTo20,
}

impl MathDifficulty {
    pub fn label(self) -> &'static str {
        match self {
            MathDifficulty::Year1BondsTo10 => "UK Year 1 — Bonds & Sums to 10",
            MathDifficulty::Year1FullTo20 => "UK Year 1 — Full Maths to 20 (Sums, Doubles, 2s/5s/10s)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct MathChallenge {
    pub topic_tag: &'static str,
    pub prompt_text: String,
    pub equation_big: String,
    /// Visual countable items: (group_a_count, group_b_count, is_subtraction)
    pub visual_a: u8,
    pub visual_b: u8,
    pub is_subtraction: bool,
    pub answer: u8,
    pub choices: [u8; 3],
    pub feedback: Option<(String, bool)>,
    pub voice_seq: Vec<VoiceClip>,
}

#[derive(Resource)]
pub struct LearningState {
    pub difficulty: MathDifficulty,
    pub language: LanguageMode,
    /// Optional gentle periodic check-in timer (0 = Manual / Rainbow Geodes only!)
    pub periodic_interval_secs: f32,
    pub periodic_countdown: f32,
    pub active_challenge: Option<MathChallenge>,
    pub questions_solved: u32,
    /// Parent settings panel (protected behind a tiny adult sum so kids don't open it accidentally)
    pub show_parent_panel: bool,
    pub parent_gate_open: bool,
    pub parent_gate_input: String,
    pub parent_gate_pair: (u8, u8),
}

impl Default for LearningState {
    fn default() -> Self {
        Self {
            difficulty: MathDifficulty::Year1FullTo20,
            language: LanguageMode::EnglishUk,
            periodic_interval_secs: 0.0, // Lively gameplay first! Dad can toggle 2 min / 4 min anytime!
            periodic_countdown: 180.0,
            active_challenge: None,
            questions_solved: 0,
            show_parent_panel: false,
            parent_gate_open: false,
            parent_gate_input: String::new(),
            parent_gate_pair: (8, 7),
        }
    }
}

impl LearningState {
    pub fn start_new_challenge(&mut self, state: &mut GameState, sound: &mut DinoSound) {
        let challenge = generate_uk_year1_question(self.difficulty);
        let seq = challenge.voice_seq.clone();
        state.say(
            "T-Rex",
            format!("T-Rex wants to learn! {}", challenge.prompt_text),
            6.0,
        );
        sound.play_lesson(&seq);
        self.active_challenge = Some(challenge);
    }

    pub fn submit_answer(&mut self, picked: u8, state: &mut GameState, sound: &mut DinoSound) {
        let Some(ref mut ch) = self.active_challenge else {
            return;
        };
        if picked == ch.answer {
            self.questions_solved += 1;
            state.stars += 3;
            state.tummy = 100.0;
            sound.play_sfx(SoundFx::Sparkle);
            if self.questions_solved % 2 == 1 {
                sound.play_lesson(&[VoiceClip::TeachCorrect1]);
            } else {
                sound.play_lesson(&[VoiceClip::TeachCorrect2]);
            }
            if let Some(hat) = state.unlock_next_hat() {
                state.say(
                    "T-Rex",
                    format!("ROAR-SOME! {} is right! You unlocked the {}!", picked, hat.label()),
                    4.5,
                );
            } else {
                state.say(
                    "T-Rex",
                    format!("WOOHOO! {} is spot on! +3 Stars for a super dino teacher!", picked),
                    4.2,
                );
            }
            self.active_challenge = None;
            if self.periodic_interval_secs > 10.0 {
                self.periodic_countdown = self.periodic_interval_secs;
            }
        } else {
            sound.play_sfx(SoundFx::Boing);
            if picked < ch.answer {
                ch.feedback = Some((
                    format!("Ooh, {} is a little too small! Try counting the melons!", picked),
                    false,
                ));
                sound.play_lesson(&[VoiceClip::TeachTryAgain1]);
            } else {
                ch.feedback = Some((
                    format!("Almost! {} is a bit too big! Have another go!", picked),
                    false,
                ));
                sound.play_lesson(&[VoiceClip::TeachTryAgain2]);
            }
        }
    }
}

pub fn tick_learning_checkin(
    time: Res<Time>,
    mut learning: ResMut<LearningState>,
    mut state: ResMut<GameState>,
    mut sound: ResMut<DinoSound>,
) {
    if learning.active_challenge.is_some() || learning.periodic_interval_secs < 10.0 {
        return;
    }
    learning.periodic_countdown -= time.delta_secs();
    if learning.periodic_countdown <= 0.0 {
        learning.periodic_countdown = learning.periodic_interval_secs;
        learning.start_new_challenge(&mut state, &mut sound);
    }
}

fn generate_uk_year1_question(diff: MathDifficulty) -> MathChallenge {
    let mut rng = rand::thread_rng();

    let (topic_tag, prompt_text, equation_big, visual_a, visual_b, is_sub, answer, voice_seq) =
        match diff {
            MathDifficulty::Year1BondsTo10 => {
                let kind = rng.gen_range(0..3);
                if kind == 0 {
                    // Number bonds to 10!
                    let a = rng.gen_range(1..=9);
                    let b = 10 - a;
                    (
                        "UK Year 1 · Number Bonds to 10",
                        format!("Help T-Rex! What is {} plus {}?", a, b),
                        format!("{}  +  {}  =  ?", a, b),
                        a,
                        b,
                        false,
                        10,
                        vec![
                            VoiceClip::TeachIntro,
                            VoiceClip::TeachWhatIs,
                            VoiceClip::Num(a),
                            VoiceClip::OpPlus,
                            VoiceClip::Num(b),
                        ],
                    )
                } else if kind == 1 {
                    let a = rng.gen_range(1..=6);
                    let b = rng.gen_range(1..=(10 - a));
                    let ans = a + b;
                    (
                        "UK Year 1 · Adding Melons",
                        format!("Help T-Rex count! What is {} plus {}?", a, b),
                        format!("{}  +  {}  =  ?", a, b),
                        a,
                        b,
                        false,
                        ans,
                        vec![
                            VoiceClip::TeachWhatIs,
                            VoiceClip::Num(a),
                            VoiceClip::OpPlus,
                            VoiceClip::Num(b),
                        ],
                    )
                } else {
                    let a = rng.gen_range(4..=10);
                    let b = rng.gen_range(1..a);
                    let ans = a - b;
                    (
                        "UK Year 1 · Take Away",
                        format!("T-Rex ate {} melons! What is {} take away {}?", b, a, b),
                        format!("{}  -  {}  =  ?", a, b),
                        a,
                        b,
                        true,
                        ans,
                        vec![
                            VoiceClip::TeachWhatIs,
                            VoiceClip::Num(a),
                            VoiceClip::OpMinus,
                            VoiceClip::Num(b),
                        ],
                    )
                }
            }

            MathDifficulty::Year1FullTo20 => {
                let kind = rng.gen_range(0..5);
                match kind {
                    0 => {
                        // Addition within 20 (including 10 + 10!)
                        let (a, b) = if rng.gen_bool(0.25) {
                            (10, rng.gen_range(1..=10))
                        } else {
                            let x = rng.gen_range(3..=11);
                            let y = rng.gen_range(2..=(20 - x).min(9));
                            (x, y)
                        };
                        let ans = a + b;
                        (
                            "UK Year 1 · Addition to 20",
                            format!("Hey! Teach T-Rex: what is {} plus {}?", a, b),
                            format!("{}  +  {}  =  ?", a, b),
                            a,
                            b,
                            false,
                            ans,
                            vec![
                                VoiceClip::TeachIntro,
                                VoiceClip::TeachWhatIs,
                                VoiceClip::Num(a),
                                VoiceClip::OpPlus,
                                VoiceClip::Num(b),
                            ],
                        )
                    }
                    1 => {
                        // Subtraction within 20
                        let a = rng.gen_range(8..=18);
                        let b = rng.gen_range(2..=7);
                        let ans = a - b;
                        (
                            "UK Year 1 · Subtraction to 20",
                            format!("T-Rex chomped {} berries! What is {} take away {}?", b, a, b),
                            format!("{}  -  {}  =  ?", a, b),
                            a,
                            b,
                            true,
                            ans,
                            vec![
                                VoiceClip::TeachWhatIs,
                                VoiceClip::Num(a),
                                VoiceClip::OpMinus,
                                VoiceClip::Num(b),
                            ],
                        )
                    }
                    2 => {
                        // Doubles up to Double 10!
                        let n = rng.gen_range(2..=10);
                        let ans = n * 2;
                        (
                            "UK Year 1 · Dino Doubles",
                            format!("Dino Doubles! What is double {}?", n),
                            format!("Double {}   ({} + {})  =  ?", n, n, n),
                            n,
                            n,
                            false,
                            ans,
                            vec![VoiceClip::TeachDouble, VoiceClip::Num(n)],
                        )
                    }
                    3 => {
                        // Halves of even numbers up to 20!
                        let half = rng.gen_range(2..=10);
                        let whole = half * 2;
                        (
                            "UK Year 1 · Sharing Halves",
                            format!("Share fairly! What is half of {}?", whole),
                            format!("Half of {}  =  ?", whole),
                            whole,
                            0,
                            false,
                            half,
                            vec![VoiceClip::TeachHalf, VoiceClip::Num(whole)],
                        )
                    }
                    _ => {
                        // Counting in 2s or 5s!
                        let step: u8 = if rng.gen_bool(0.6) { 2 } else { 5 };
                        let start: u8 = if step == 2 {
                            rng.gen_range(1..=6) * 2
                        } else {
                            5
                        };
                        let n1 = start;
                        let n2 = start + step;
                        let n3 = start + step * 2;
                        let ans = (start + step * 3).min(20);
                        (
                            "UK Year 1 · Skip Counting",
                            format!("Count in {}s with T-Rex! {}, {}, {}, ... what comes next?", step, n1, n2, n3),
                            format!("{},  {},  {},   ?", n1, n2, n3),
                            n3,
                            step,
                            false,
                            ans,
                            vec![
                                VoiceClip::TeachIntro,
                                VoiceClip::Num(n1),
                                VoiceClip::Num(n2),
                                VoiceClip::Num(n3),
                            ],
                        )
                    }
                }
            }
        };

    // Build 3 distinct friendly multiple-choice answers
    let mut wrong1 = if answer >= 2 && rng.gen_bool(0.5) {
        answer - rng.gen_range(1..=2)
    } else {
        (answer + rng.gen_range(1..=2)).min(20)
    };
    if wrong1 == answer {
        wrong1 = if answer < 20 { answer + 1 } else { answer - 1 };
    }
    let mut wrong2 = if answer + 3 <= 20 && wrong1 != answer + 3 {
        answer + 3
    } else if answer >= 3 && wrong1 != answer - 3 {
        answer - 3
    } else {
        (answer + 1).min(20)
    };
    while wrong2 == answer || wrong2 == wrong1 {
        wrong2 = (wrong2 + 1) % 21;
    }

    let mut choices = [answer, wrong1, wrong2];
    // Deterministic Fisher-Yates shuffle
    for i in (1..3).rev() {
        let j = rng.gen_range(0..=i);
        choices.swap(i, j);
    }

    MathChallenge {
        topic_tag,
        prompt_text,
        equation_big,
        visual_a,
        visual_b,
        is_subtraction: is_sub,
        answer,
        choices,
        feedback: None,
        voice_seq,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uk_year1_questions_always_valid_and_within_20() {
        for diff in [MathDifficulty::Year1BondsTo10, MathDifficulty::Year1FullTo20] {
            for _ in 0..200 {
                let q = generate_uk_year1_question(diff);
                assert!(q.answer <= 20, "answer {} exceeds 20", q.answer);
                assert!(q.choices.contains(&q.answer), "answer missing from choices");
                assert_ne!(q.choices[0], q.choices[1]);
                assert_ne!(q.choices[1], q.choices[2]);
                assert_ne!(q.choices[0], q.choices[2]);
                assert!(!q.voice_seq.is_empty());
            }
        }
    }
}
