# Dino Island (`v0.2.0`)

A bright, joyful, kid-friendly **3D prehistoric dinosaur playground** built in **Rust** with **Bevy 0.19** and **egui**, designed to run smoothly on Linux (including older ThinkPads running Linux Mint) with zero menus to manage and zero stressful "game over" loops.

Stomp around a lush tropical dinosaur island, trigger erupting volcanoes, fly high over **Mount Boom** as a **Pterodactyl**, switch camera views right into **T-Rex First-Person Dino Eyes**, make funny mud splashes and bubble-burps, and optionally teach T-Rex **UK Year 1 Maths** with spoken British-English dinosaur voices!

---

## Screenshots (In-Game v0.2.0)

### T-Rex & Prehistoric Friends on Dino Island
![T-Rex Overview](assets/screenshots/01_trex_overview.png)

### Mount Boom Erupting with Bouncing Lava Rocks
![Volcano Eruption](assets/screenshots/02_volcano_eruption.png)

### Flying High Over Mount Boom as a Pterodactyl
![Flying Pterodactyl](assets/screenshots/03_flying_pterodactyl.png)

### First-Person "Dino Eyes!" View Over T-Rex's Snout
![Dino Eyes POV](assets/screenshots/04_dino_eyes_pov.png)

### "Teach T-Rex!" — UK Year 1 Maths Check-In
![Teach T-Rex Maths](assets/screenshots/05_teach_trex_maths.png)

---

## Quickstart Guide (Linux Mint / ThinkPad)

### Option A: Single-File AppImage (Fastest for Linux Mint / ThinkPad)
Download `Dino-Island-x86_64.AppImage` directly from the [GitHub Releases](https://github.com/creativeheadz/dino-island/releases) page (built on Ubuntu 22.04 for broad Linux Mint 21/22 compatibility) — or build it locally with `./scripts/build-appimage.sh`:
```bash
chmod +x Dino-Island-x86_64.AppImage
./Dino-Island-x86_64.AppImage
```
All 58 spoken British-English dinosaur voice clips are bundled right inside the AppImage — **100% offline**, zero internet or Python required!

### Option B: Run Directly from Source
1. Install Rust (`1.95+`):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
2. Install Linux graphics/windowing libraries (Ubuntu / Linux Mint / Debian):
   ```bash
   sudo apt update
   sudo apt install -y build-essential pkg-config libx11-dev libxcursor-dev libxrandr-dev libxi-dev libxkbcommon-dev libwayland-dev libvulkan-dev
   ```
3. Launch the game:
   ```bash
   cargo run --release
   ```

---

## Kid-Friendly Controls

Kids can play with **keyboard**, **mouse/trackpad**, or **both together**!

| Control | What It Does |
| :--- | :--- |
| **Arrow Keys** or **`W` `A` `S` `D`** | Run, steer, or fly your dinosaur |
| **Left-Click** anywhere on the island or minimap | Your dinosaur trots or flies right to where you clicked! |
| **`Space`** (or orange button) | **Big Dino Power!** T-Rex **ROARS** (shakes fruit from palms & scatters little Compies!), Pterodactyl **FLAPS UP**, Triceratops **CHARGES**, Brachiosaurus **MEGA STOMPS** |
| **`F`** (or purple button) | **Ground STOMP** (splashes water/mud & bowls boulders) / Pterodactyl **Swoops Down** |
| **`E`** (or walk close) | **CHOMP** snacks or **SLURP** at sparkling ponds (with a bubbly dino burp!) |
| **`1` `2` `3` `4`** (or bottom cards) | Transform instantly between **T-Rex**, **Pterodactyl**, **Triceratops**, and **Brachiosaurus** |
| **`V`** or **Mouse Scroll Wheel** | Switch camera: **Island View** → **Close Follow** → **Dino Eyes!** (first-person right over the snout!) |
| **`B`** (or red button) | Make **Mount Boom** erupt with glowing bouncing lava boulders right now! |
| **Right-Mouse Drag** or **`Q`** | Gently orbit the camera in Island View |

---

## What Can You Do on Dino Island?

- **4 Playable Dinosaurs:**
  - **T-Rex (`1`):** Mighty booming roar that shakes coconuts/melons from palm trees, echoes in Echo Canyon, and sends tiny Compies hopping away squeaking.
  - **Pterodactyl (`2`):** Flap up above the palm trees and clouds and glide straight over the glowing caldera of Mount Boom!
  - **Triceratops (`3`):** Turbo-charge across the valley and bowl giant boulders flying!
  - **Brachiosaurus (`4`):** Towering gentle giant whose seismic stomp rains fruit down from surrounding palm trees.
- **Exploding Mount Boom Volcano:** Rumbles periodically (or anytime you hit **VOLCANO BOOM!**) and launches arcing glowing lava-rocks that bounce harmlessly with a comical *BOING!* if they bonk your nose, then cool into crackable **Volcano Geodes** and sparkling **Math Geodes**.
- **Silly Dinosaur Comedy:**
  - Splash in **Mud-Bath Marsh** to turn into a spotty muddy dinosaur, then run into a pond or the ocean to wash squeaky clean!
  - Munch red **Volcano Chili Peppers** near Mount Boom for 6 seconds of fiery-spark **Super Dino Zoomies**!
  - Drink at any of the 3 sparkling freshwater ponds for a giant *SLURP* and floating **bubble-burp**.
  - Collect **Golden Dino Eggs** and **Stars** to unlock silly wearable 3D hats (**Leaf Crown**, **Party Hat**, **Gold Crown**, **Lava Helmet**, **Cool Shades**).
- **Spoken British-English Dinosaur Voices:** 58 bundled offline `.ogg` clips so pre-readers and early readers hear every joke, roar reaction, volcano warning, and maths question aloud.

---

## UK Year 1 Learning Check-Ins & Roadmap

- **Phase 1 (Built In Today — "Teach T-Rex!"):**
  - Trigger a quick 1-question check-in anytime by walking into a glowing turquoise **Math Geode**, clicking the yellow **Teach T-Rex! (Maths)** button, or enabling gentle timed check-ins (**Every 2 min / 4 min**) inside the **Dad** settings panel (guarded behind a simple grown-up sum).
  - Aligned to the **UK Year 1 National Curriculum**: number bonds to 10, addition & subtraction within 20 (including `10 + 10`), dino doubles, sharing halves, and skip-counting in 2s and 5s — spoken aloud with colourful countable fruit right on screen.
- **Phase 2 (Planned Next):**
  - **Playful German Words & Bilingual Mode (`assets/voices/de/`):** Friendly dinosaurs drop fun German words and mini-phrases alongside English (*"Hallo!"*, *"Wasser!"*, *"Vulkan!"*, *"Eins, zwei, drei!"*).
  - **More UK Year 1 Mini-Games:** Phonics letter hunt, bigger/smaller comparisons, and dino science fossil digs.

---

## Regenerating Voice Clips (Optional)
Voice clips in `assets/voices/en/` are already pre-generated and committed, so the game never needs a speech engine or the internet. The lines, and which voice plays each dinosaur, live in `scripts/voice_lines.py`. Two engines can render them:

- **ElevenLabs** (what the bundled clips use): expressive voices, needs an API key in the environment and `ffmpeg`.
- **Kokoro-82M**: free and fully local, needs the `kokoro` Python package and `ffmpeg`.

```bash
ELEVENLABS_API_KEY=... python scripts/generate_voices.py --engine elevenlabs            # all clips
ELEVENLABS_API_KEY=... python scripts/generate_voices.py --engine elevenlabs roar_fun   # only the clips you name
python scripts/generate_voices.py --engine kokoro                                       # the offline alternative
```
Render all of one dinosaur's lines with the same engine, or its voice changes mid-game. To try a different ElevenLabs voice without touching the bundled clips, add `--cast trex=<voice id> --out-dir /tmp/audition`; `--take 2` re-rolls a line you don't like.

Every clip is levelled to the same loudness (-19 LUFS), so no line jumps out. Spell a line the way it should be *said*: Kokoro in particular reads stretched spellings such as "Roooaaar" letter by letter. To check the result, `scripts/verify_voices.py` (needs `faster-whisper`) transcribes each clip, compares it with its text and measures its loudness:
```bash
python scripts/verify_voices.py
```

---

## Settings & Troubleshooting

- **Glow effects:** the soft glow around lava, sparks and treasure can be switched off in the **Dad** panel if the game feels slow on an older laptop. The choice is remembered in `~/.config/dino-island/settings.json`. `DINO_ISLAND_GLOW=0` (or `=1`) overrides it for one run.
- **No sound:** the game plays through the first of `pw-cat`, `pacat` or `aplay` it finds. If PipeWire is installed but PulseAudio owns the speakers, force another one with `DINO_ISLAND_AUDIO_SINK=pacat` (or `aplay`, `pw-cat`).
