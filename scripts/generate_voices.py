#!/usr/bin/env python3
"""Generate the kid-friendly British-English dinosaur voice clips (.ogg).
Nothing here is needed at runtime: the game just plays the bundled files.

Two speech engines can render the lines in voice_lines.py:

    elevenlabs  ElevenLabs API (expressive; needs ELEVENLABS_API_KEY in the environment
                and ffmpeg; standard library only)
    kokoro      Kokoro-82M, free and fully local (needs the kokoro, numpy and soundfile
                packages plus ffmpeg)

    python scripts/generate_voices.py --engine elevenlabs              # every clip
    python scripts/generate_voices.py --engine elevenlabs roar_fun     # only these
    python scripts/generate_voices.py --engine elevenlabs --take 2 roar_fun   # a new take

Render all of a character's lines with the same engine, or its voice changes mid-game.
Afterwards, check the result with scripts/verify_voices.py.
"""
import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import wave
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from voice_lines import (  # noqa: E402
    CLIPS,
    ELEVENLABS_MODEL,
    ELEVENLABS_VOICES,
    KOKORO_VOICES,
    PEAK_CEILING,
    TARGET_LUFS,
)

OUT_DIR = Path(__file__).resolve().parent.parent / "assets" / "voices" / "en"
ELEVENLABS_API = "https://api.elevenlabs.io"
GAME_RATE = 44100


def run_ffmpeg(*args: str) -> None:
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", *args], check=True)


# --------------------------------------------------------------------------- engines


def kokoro_engine():
    """Returns render(clip, out_wav): Kokoro speech, trimmed, at the game's sample rate."""
    import numpy as np
    import soundfile as sf
    from kokoro import KPipeline

    pipeline = KPipeline(lang_code="b")  # 'b' = British English

    def trim_silence(samples, threshold: float = 0.012):
        idx = np.where(np.abs(samples) > threshold)[0]
        if len(idx) == 0:
            return samples
        return samples[max(0, idx[0] - 800) : min(len(samples), idx[-1] + 1200)]

    def render(clip, out_wav: Path) -> None:
        _clip_id, character, text, speed, pitch = clip
        chunks = [audio for _, _, audio in pipeline(text, voice=KOKORO_VOICES[character], speed=speed)]
        if not chunks:
            raise RuntimeError("Kokoro returned no audio")
        raw_wav = out_wav.with_suffix(".raw.wav")
        sf.write(str(raw_wav), trim_silence(np.concatenate(chunks).astype(np.float32)), 24000, subtype="FLOAT")
        # Subtle character pitch, resampled to the game's rate.
        run_ffmpeg(
            "-i", str(raw_wav),
            "-af", f"asetrate={int(round(24000 * pitch))},aresample={GAME_RATE},atempo={1.0 / pitch:.4f}",
            "-c:a", "pcm_f32le", str(out_wav),
        )

    return render


def elevenlabs_engine(take: int, cast: dict):
    """Returns render(clip, out_wav): ElevenLabs speech, trimmed, at the game's sample rate."""
    key = os.environ.get("ELEVENLABS_API_KEY", "").strip()
    if not key:
        sys.exit("ELEVENLABS_API_KEY is not set (pass it by environment; it is never printed).")

    def speak(text: str, voice_id: str, seed: int) -> bytes:
        body = json.dumps(
            {"text": text, "model_id": ELEVENLABS_MODEL, "seed": seed, "language_code": "en"}
        ).encode("utf-8")
        request = urllib.request.Request(
            f"{ELEVENLABS_API}/v1/text-to-speech/{voice_id}?output_format=pcm_{GAME_RATE}",
            data=body,
            headers={"xi-api-key": key, "Content-Type": "application/json"},
            method="POST",
        )
        for attempt in range(4):
            try:
                with urllib.request.urlopen(request, timeout=180) as response:
                    return response.read()
            except urllib.error.HTTPError as err:
                detail = err.read().decode("utf-8", "ignore")[:300].replace(key, "<key>")
                if err.code in (429, 500, 502, 503) and attempt < 3:
                    time.sleep(2 * (attempt + 1))
                    continue
                raise RuntimeError(f"ElevenLabs HTTP {err.code}: {detail}") from None
        raise RuntimeError("ElevenLabs kept failing")

    def render(clip, out_wav: Path) -> None:
        clip_id, character, text, _speed, _pitch = clip
        # The same clip and take always give the same audio; a new take re-rolls it.
        seed = (zlib.crc32(clip_id.encode()) + take * 7919) % 2_000_000_000
        pcm = speak(text, cast[character], seed)
        raw_wav = out_wav.with_suffix(".raw.wav")
        with wave.open(str(raw_wav), "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(GAME_RATE)
            w.writeframes(pcm)
        # Trim the silence the model leaves at both ends, keeping a short breath of it.
        edge = "silenceremove=start_periods=1:start_threshold=-48dB:start_silence=0.03"
        run_ffmpeg(
            "-i", str(raw_wav),
            "-af", f"{edge},areverse,{edge.replace('0.03', '0.06')},areverse",
            "-c:a", "pcm_f32le", str(out_wav),
        )

    return render


# ------------------------------------------------------------------- shared finishing


def measure_lufs(path: Path) -> float:
    """Integrated loudness (EBU R128). The clip is looped so that even a
    half-second number word gives the meter enough blocks to measure."""
    proc = subprocess.run(
        [
            "ffmpeg", "-hide_banner", "-nostats",
            "-stream_loop", "5", "-i", str(path),
            "-af", "ebur128", "-f", "null", "-",
        ],
        capture_output=True, text=True, check=True,
    )
    found = re.findall(r"I:\s+(-?\d+(?:\.\d+)?) LUFS", proc.stderr)
    if not found:
        raise RuntimeError(f"could not measure loudness of {path}")
    return float(found[-1])


def encode(src_wav: Path, out_ogg: Path, gain_db: float) -> None:
    """Apply a fixed gain, hold peaks under the ceiling, encode Vorbis."""
    run_ffmpeg(
        "-i", str(src_wav),
        "-af", f"volume={gain_db:.2f}dB,alimiter=limit={PEAK_CEILING}:attack=3:release=50:level=false",
        "-c:a", "libvorbis", "-q:a", "4", str(out_ogg),
    )


def level_and_encode(src_wav: Path, out_ogg: Path) -> None:
    """Level the clip to the shared loudness. The limiter can shave a little off loud
    peaks (most on short, punchy words), so measure the result and correct it."""
    gain_db = TARGET_LUFS - measure_lufs(src_wav)
    for _ in range(4):
        encode(src_wav, out_ogg, gain_db)
        miss = TARGET_LUFS - measure_lufs(out_ogg)
        if abs(miss) <= 0.3:
            break
        gain_db += miss


def main():
    ap = argparse.ArgumentParser(description="Generate Dino Island voice clips.")
    ap.add_argument("--engine", required=True, choices=["elevenlabs", "kokoro"])
    ap.add_argument("--take", type=int, default=0,
                    help="ElevenLabs only: render a different take of the same line (default 0)")
    ap.add_argument("--cast", action="append", default=[], metavar="CHARACTER=VOICE_ID",
                    help="ElevenLabs only: try another voice for a character without "
                         "editing voice_lines.py, e.g. --cast trex=JBFqnCBsd6RMkjVDRZzb")
    ap.add_argument("--out-dir", type=Path, default=OUT_DIR,
                    help="where to write the .ogg files (default: the game's assets)")
    ap.add_argument("clips", nargs="*", help="clip ids to render (default: all)")
    args = ap.parse_args()

    unknown = set(args.clips) - {c[0] for c in CLIPS}
    if unknown:
        sys.exit(f"Unknown clip id(s): {', '.join(sorted(unknown))}")
    clips = [c for c in CLIPS if not args.clips or c[0] in args.clips]
    args.out_dir.mkdir(parents=True, exist_ok=True)

    print(f"Generating {len(clips)} voice clips with {args.engine} into {args.out_dir} ...")
    if args.engine == "elevenlabs":
        cast = dict(ELEVENLABS_VOICES)
        for override in args.cast:
            character, _, voice_id = override.partition("=")
            if character not in cast or not voice_id:
                sys.exit(f"--cast wants CHARACTER=VOICE_ID with one of {', '.join(cast)}; got {override!r}")
            cast[character] = voice_id
        render = elevenlabs_engine(args.take, cast)
    else:
        render = kokoro_engine()

    with tempfile.TemporaryDirectory() as tmpdir:
        for i, clip in enumerate(clips, 1):
            speech_wav = Path(tmpdir) / f"{clip[0]}.wav"
            render(clip, speech_wav)
            level_and_encode(speech_wav, args.out_dir / f"{clip[0]}.ogg")
            if i % 10 == 0 or i == len(clips):
                print(f"  [{i}/{len(clips)}] generated {clip[0]}.ogg")

    levels = [measure_lufs(args.out_dir / f"{c[0]}.ogg") for c in clips]
    total_kb = sum((args.out_dir / f"{c[0]}.ogg").stat().st_size for c in clips) / 1024.0
    print(
        f"Done! {len(clips)} clips ({total_kb:.1f} KB). "
        f"Loudness: {min(levels):.1f} to {max(levels):.1f} LUFS (target {TARGET_LUFS:.1f})."
    )


if __name__ == "__main__":
    main()
