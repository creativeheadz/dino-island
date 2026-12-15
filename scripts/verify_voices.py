#!/usr/bin/env python3
"""Check the bundled voice clips: is every line said the way it is written,
and are they all the same loudness?

Each clip is transcribed with faster-whisper and compared with its text in
voice_lines.py, then measured with ffmpeg's EBU R128 meter.

    python scripts/verify_voices.py            # all clips
    python scripts/verify_voices.py roar_fun   # just these

Needs faster-whisper and ffmpeg (not Kokoro). A flagged clip is a prompt to
listen, not proof of a fault: on a single isolated word the transcriber often
writes a homophone ("too" for "two"), and those are listed separately.
"""
import argparse
import difflib
import re
import subprocess
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from voice_lines import CLIPS, NUM_WORDS, TARGET_LUFS  # noqa: E402

VOICE_DIR = Path(__file__).resolve().parent.parent / "assets" / "voices" / "en"
LOUDNESS_TOLERANCE = 1.0  # LU either side of the target
MATCH_THRESHOLD = 0.85

# Spellings the transcriber uses for sounds the script writes differently,
# including British homophones ("roar" and "raw" sound the same in these voices).
EQUIVALENT = {
    "woah": "whoa", "woe": "whoa", "wee": "whee", "haha": "ha ha", "hehe": "hee hee",
    "raw": "roar", "too": "two", "im": "i am", "color": "colour", "colorful": "colourful",
}


def normalise(text: str) -> str:
    text = text.lower().replace("-", " ").replace("'", "")
    text = re.sub(r"[^a-z0-9 ]+", " ", text)
    words = []
    for w in text.split():
        if w.isdigit() and int(w) < len(NUM_WORDS):
            w = NUM_WORDS[int(w)]
        words.extend(EQUIVALENT.get(w, w).split())
    return " ".join(words)


def decode_16k(path: Path) -> np.ndarray:
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(path), "-ac", "1", "-ar", "16000", "-f", "f32le", "-"],
        capture_output=True, check=True,
    ).stdout
    return np.frombuffer(raw, dtype=np.float32)


def measure_lufs(path: Path) -> float:
    proc = subprocess.run(
        ["ffmpeg", "-hide_banner", "-nostats", "-stream_loop", "5", "-i", str(path),
         "-af", "ebur128", "-f", "null", "-"],
        capture_output=True, text=True, check=True,
    )
    return float(re.findall(r"I:\s+(-?\d+(?:\.\d+)?) LUFS", proc.stderr)[-1])


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("clips", nargs="*", help="clip ids to check (default: all)")
    ap.add_argument("--model", default="medium", help="faster-whisper model name or path")
    ap.add_argument("--dir", type=Path, default=VOICE_DIR,
                    help="folder of .ogg clips to check (default: the game's assets)")
    args = ap.parse_args()

    from faster_whisper import WhisperModel

    model = WhisperModel(args.model, device="cpu", compute_type="int8")
    clips = [c for c in CLIPS if not args.clips or c[0] in args.clips]

    mismatched, short_flags, off_level, missing = [], [], [], []
    levels = []
    for clip_id, _character, text, *_ in clips:
        path = args.dir / f"{clip_id}.ogg"
        if not path.exists():
            missing.append(clip_id)
            continue
        segments, _ = model.transcribe(
            decode_16k(path), language="en", beam_size=5, condition_on_previous_text=False
        )
        heard = " ".join(s.text.strip() for s in segments)
        want, got = normalise(text), normalise(heard)
        score = difflib.SequenceMatcher(None, want.split(), got.split()).ratio()
        if score < MATCH_THRESHOLD:
            # One- and two-word clips give the transcriber too little to go on.
            (short_flags if len(want.split()) <= 3 else mismatched).append((clip_id, text, heard))

        lufs = measure_lufs(path)
        levels.append(lufs)
        if abs(lufs - TARGET_LUFS) > LOUDNESS_TOLERANCE:
            off_level.append((clip_id, lufs))

    print(f"Checked {len(clips) - len(missing)} clips.")
    if levels:
        print(f"Loudness: {min(levels):.1f} to {max(levels):.1f} LUFS (target {TARGET_LUFS:.1f}).")
    for clip_id in missing:
        print(f"  MISSING   {clip_id}.ogg")
    for clip_id, lufs in off_level:
        print(f"  LOUDNESS  {clip_id}: {lufs:.1f} LUFS")
    for clip_id, text, heard in mismatched:
        print(f"  MISHEARD  {clip_id}\n     wrote: {text}\n     heard: {heard}")
    for clip_id, text, heard in short_flags:
        print(f"  LISTEN    {clip_id}: wrote {text!r}, heard {heard!r} (short clip, may be fine)")
    if not (missing or off_level or mismatched or short_flags):
        print("All clips match their text and sit at the target loudness.")
    return 1 if (missing or off_level or mismatched) else 0


if __name__ == "__main__":
    sys.exit(main())
