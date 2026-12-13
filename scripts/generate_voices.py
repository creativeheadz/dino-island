#!/usr/bin/env python3
"""Generate expressive, kid-friendly British-English dinosaur voice clips (.ogg)
using local Kokoro-82M + ffmpeg. Zero runtime dependencies once bundled!
"""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import soundfile as sf
from kokoro import KPipeline

OUT_DIR = Path(__file__).resolve().parent.parent / "assets" / "voices" / "en"
OUT_DIR.mkdir(parents=True, exist_ok=True)

# (clip_id, text, voice, speed, pitch_factor)
# Keep pitch gentle (0.94..1.08) so every word is crystal clear for a 6-year-old!
CLIPS = [
    # Welcome & Dino Switches
    ("welcome", "Roar! Welcome to Dino Island! Let's stomp around and watch Mount Boom!", "bm_lewis", 1.02, 0.96),
    ("switch_trex", "I am T-Rex! The loudest roarer on the island!", "bm_lewis", 1.03, 0.94),
    ("switch_ptero", "Wheee! I am Pterodactyl! Flap up high over the volcano!", "bf_emma", 1.08, 1.07),
    ("switch_tricera", "Triceratops ready! Let's bash some bouncy boulders!", "bm_george", 1.00, 0.93),
    ("switch_brachio", "Hello down there! I am Brachiosaurus, the tallest dinosaur!", "bm_daniel", 0.95, 0.90),

    # Fun Actions & Physical Comedy
    ("roar_fun", "Roooaaar! Haha, did you see those little dinos jump?", "bm_lewis", 1.04, 0.95),
    ("roar_echo", "Roooaaar! Whoa! Echo Canyon copied my roar!", "bm_lewis", 1.04, 0.96),
    ("stomp_fun", "Stomp! Stomp! The whole island is shaking!", "bm_lewis", 1.04, 0.95),
    ("fly_up", "Up, up, and away! Look how tiny the palm trees look!", "bf_emma", 1.08, 1.07),
    ("charge_fun", "Charge! Kaboom! Boulders go flying!", "bm_george", 1.05, 0.94),
    ("tall_snack", "Mmm, the top leaves are always the tastiest!", "bm_daniel", 0.98, 0.91),

    # Funny Needs, Food, Mud, Chili, Bonks, Jokes
    ("tummy_rumble", "Uh oh! My tummy is singing! Let's chomp some juicy melons!", "bm_lewis", 1.02, 0.96),
    ("thirsty", "Ooh, I am super thirsty! Let's find a sparkling pond for a big slurp!", "bm_lewis", 1.02, 0.96),
    ("chomp_yum", "Chomp chomp! Delicious! Best snack ever!", "bm_lewis", 1.06, 0.96),
    ("slurp_burp", "Sluuurp! Excuse me! That was a bubbly dino burp!", "bm_lewis", 1.02, 0.96),
    ("mud_bath", "Splish splash! Haha, now I am a spotty muddy dinosaur!", "bm_lewis", 1.04, 0.96),
    ("wash_clean", "Splash! Squeaky clean and shiny again!", "bm_lewis", 1.05, 0.97),
    ("chili_spicy", "Whoa! Spicy volcano pepper! Super dino zoomies!", "bm_lewis", 1.10, 0.98),
    ("bonk_boing", "Boing! Haha, a bouncy lava rock bonked my nose!", "bm_lewis", 1.06, 0.97),
    ("tiny_arms_joke", "Hehe, my arms are too tiny to scratch my nose! Good thing I can stomp!", "bm_lewis", 1.02, 0.96),
    ("dance_party", "Yay! Let's do a silly dinosaur wiggle!", "bm_lewis", 1.05, 0.97),
    ("new_hat", "Ooh la la! Look at my brilliant new hat!", "bm_lewis", 1.05, 0.97),

    # Volcano & Collectibles
    ("volcano_rumble", "Listen! Mount Boom is rumbling! Get ready for lava fireworks!", "bm_lewis", 1.03, 0.96),
    ("volcano_boom", "Kaboom! Look at all those glowing volcano rocks flying through the sky!", "bm_lewis", 1.05, 0.96),
    ("egg_found", "Woohoo! We found a shiny golden dino egg!", "bm_lewis", 1.06, 0.97),
    ("star_found", "Sparkly star! You are a superstar explorer!", "bm_lewis", 1.06, 0.97),
    ("friend_happy", "Yay! Another dinosaur friend wants to party with us!", "bm_lewis", 1.04, 0.96),

    # UK Year 1 Learning Check-In ("Teach Rex!")
    ("teach_intro", "Hey! T-Rex wants to learn something! Can you help me?", "bm_lewis", 1.02, 0.96),
    ("teach_what_is", "What is", "bm_lewis", 1.00, 0.96),
    ("teach_double", "What is double", "bm_lewis", 1.00, 0.96),
    ("teach_half", "What is half of", "bm_lewis", 1.00, 0.96),
    ("op_plus", "plus", "bm_lewis", 1.00, 0.96),
    ("op_minus", "take away", "bm_lewis", 1.00, 0.96),
    ("teach_correct_1", "Brilliant! You taught T-Rex! Roar-some maths!", "bm_lewis", 1.06, 0.97),
    ("teach_correct_2", "Woohoo! Spot on! You are a super clever dino teacher!", "bm_lewis", 1.06, 0.97),
    ("teach_try_again_1", "Ooh, nearly! Count the colourful fruit and have another go!", "bm_lewis", 1.00, 0.96),
    ("teach_try_again_2", "Good try! T-Rex is scratching his head too. Try another number!", "bm_lewis", 1.00, 0.96),
]

# Numbers 0..20 spoken crisply for dynamic UK Year 1 questions!
NUM_WORDS = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty",
]
for idx, word in enumerate(NUM_WORDS):
    CLIPS.append((f"num_{idx}", f"{word}!", "bm_lewis", 1.02, 0.96))


def trim_silence(samples: np.ndarray, threshold: float = 0.012) -> np.ndarray:
    idx = np.where(np.abs(samples) > threshold)[0]
    if len(idx) == 0:
        return samples
    start = max(0, idx[0] - 800)
    end = min(len(samples), idx[-1] + 1200)
    return samples[start:end]


def main():
    print(f"Generating {len(CLIPS)} British-English voice clips into {OUT_DIR} ...")
    # 'b' = British English in Kokoro-82M!
    pipeline = KPipeline(lang_code="b")

    with tempfile.TemporaryDirectory() as tmpdir:
        tmp = Path(tmpdir)
        for i, (clip_id, text, voice, speed, pitch) in enumerate(CLIPS, 1):
            out_ogg = OUT_DIR / f"{clip_id}.ogg"
            chunks = []
            for _, _, audio in pipeline(text, voice=voice, speed=speed):
                chunks.append(audio)
            if not chunks:
                print(f"  WARN: no audio for {clip_id}")
                continue
            wav = np.concatenate(chunks).astype(np.float32)
            wav = trim_silence(wav)
            # Peak normalize gently
            peak = float(np.max(np.abs(wav)))
            if peak > 1e-4:
                wav = wav * (0.88 / peak)

            wav_path = tmp / f"{clip_id}.wav"
            sf.write(str(wav_path), wav, 24000)

            # Encode compact high-clarity Vorbis OGG with subtle character pitch
            sr_shifted = int(round(24000 * pitch))
            afilter = f"asetrate={sr_shifted},aresample=44100,atempo={1.0 / pitch:.4f}"
            subprocess.run(
                [
                    "ffmpeg", "-y", "-loglevel", "error",
                    "-i", str(wav_path),
                    "-af", afilter,
                    "-c:a", "libvorbis", "-q:a", "4",
                    str(out_ogg),
                ],
                check=True,
            )
            if i % 10 == 0 or i == len(CLIPS):
                print(f"  [{i}/{len(CLIPS)}] generated {out_ogg.name}")

    total_kb = sum(p.stat().st_size for p in OUT_DIR.glob("*.ogg")) / 1024.0
    print(f"Done! {len(list(OUT_DIR.glob('*.ogg')))} OGG clips ({total_kb:.1f} KB total).")


if __name__ == "__main__":
    main()
