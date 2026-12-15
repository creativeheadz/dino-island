"""The spoken lines for Dino Island, shared by generate_voices.py and verify_voices.py.

Each entry is (clip_id, character, text, kokoro_speed, kokoro_pitch). The text is what
the speech engine reads, not what the speech bubble shows, so spell it the way it
should be SAID: Kokoro reads stretched spellings letter by letter ("Roooaaar" came out
as "roo-oh-ar", "Sluuurp" as "sloo-urp") and drops vowel-less sounds like "Mmm"
entirely. Run verify_voices.py after changing a line.
"""

# Who plays each dinosaur, per speech engine. All of one character's lines should come
# from the same engine, or the voice changes mid-game.
#
# ElevenLabs: ids of voices on the account (British English, to match UK Year 1).
ELEVENLABS_MODEL = "eleven_v4"
ELEVENLABS_VOICES = {
    "trex": "JBFqnCBsd6RMkjVDRZzb",     # George - warm storyteller
    "ptero": "Xb7hH8MSUJpSbSDYk0k2",    # Alice - clear, engaging
    "tricera": "onwK4e9ZLuTAKqWW03F9",  # Daniel - steady broadcaster
    "brachio": "0lp4RIz96WD1RUtvEu3Q",  # Grandfather Joe - gentle and warm
}
# Kokoro-82M (free, runs locally): its British voices, told apart by speed and a gentle
# pitch shift (0.90..1.08, so every word stays clear for a 6-year-old).
KOKORO_VOICES = {
    "trex": "bm_lewis",
    "ptero": "bf_emma",
    "tricera": "bm_george",
    "brachio": "bm_daniel",
}

CLIPS = [
    # Welcome & Dino Switches
    ("welcome", "trex", "Roar! Welcome to Dino Island! Let's stomp around and watch Mount Boom!", 1.02, 0.96),
    ("switch_trex", "trex", "I am T-Rex! The loudest roarer on the island!", 1.03, 0.94),
    ("switch_ptero", "ptero", "Whee! I am Pterodactyl! Flap up high over the volcano!", 1.08, 1.07),
    ("switch_tricera", "tricera", "Triceratops ready! Let's bash some bouncy boulders!", 1.00, 0.93),
    ("switch_brachio", "brachio", "Hello down there! I am Brachiosaurus, the tallest dinosaur!", 0.95, 0.90),

    # Fun Actions & Physical Comedy
    ("roar_fun", "trex", "Roar! Ha ha! Did you see those little dinos jump?", 1.04, 0.95),
    ("roar_echo", "trex", "Roar! Whoa! Echo Canyon copied my roar!", 1.04, 0.96),
    ("stomp_fun", "trex", "Stomp! Stomp! The whole island is shaking!", 1.04, 0.95),
    ("fly_up", "ptero", "Up, up, and away! Look how tiny the palm trees look!", 1.08, 1.07),
    ("charge_fun", "tricera", "Charge! Kaboom! Boulders go flying!", 1.05, 0.94),
    ("tall_snack", "brachio", "Yum! The top leaves are always the tastiest!", 0.98, 0.91),

    # Funny Needs, Food, Mud, Chili, Bonks, Jokes
    ("tummy_rumble", "trex", "Uh-oh! My tummy is singing! Let's chomp some juicy melons!", 1.02, 0.96),
    ("thirsty", "trex", "Ooh, I am super thirsty! Let's find a sparkling pond for a big slurp!", 1.02, 0.96),
    ("chomp_yum", "trex", "Chomp chomp! Delicious! Best snack ever!", 1.06, 0.96),
    ("slurp_burp", "trex", "Slurp! Excuse me! That was a bubbly dino burp!", 1.02, 0.96),
    ("mud_bath", "trex", "Splish splash! Haha, now I am a spotty muddy dinosaur!", 1.04, 0.96),
    ("wash_clean", "trex", "Splash! Squeaky clean and shiny again!", 1.05, 0.97),
    ("chili_spicy", "trex", "Whoa! Spicy volcano pepper! Super dino zoomies!", 1.10, 0.98),
    ("bonk_boing", "trex", "Boing! Haha, a bouncy lava rock bonked my nose!", 1.06, 0.97),
    ("tiny_arms_joke", "trex", "Hehe, my arms are too tiny to scratch my nose! Good thing I can stomp!", 1.02, 0.96),
    ("dance_party", "trex", "Yay! Let's do a silly dinosaur wiggle!", 1.05, 0.97),
    ("new_hat", "trex", "Ooh la la! Look at my brilliant new hat!", 1.05, 0.97),

    # Volcano & Collectibles
    ("volcano_rumble", "trex", "Listen! Mount Boom is rumbling! Get ready for lava fireworks!", 1.03, 0.96),
    ("volcano_boom", "trex", "Kaboom! Look at all those glowing volcano rocks flying through the sky!", 1.05, 0.96),
    ("egg_found", "trex", "Woohoo! We found a shiny golden dino egg!", 1.06, 0.97),
    ("star_found", "trex", "Sparkly star! You are a superstar explorer!", 1.06, 0.97),
    ("friend_happy", "trex", "Yay! Another dinosaur friend wants to party with us!", 1.04, 0.96),

    # UK Year 1 Learning Check-In ("Teach Rex!")
    ("teach_intro", "trex", "Hey! T-Rex wants to learn something! Can you help me?", 1.02, 0.96),
    ("teach_what_is", "trex", "What is", 1.00, 0.96),
    ("teach_double", "trex", "What is double", 0.95, 0.96),
    ("teach_half", "trex", "What is half of", 1.00, 0.96),
    ("op_plus", "trex", "plus", 1.00, 0.96),
    ("op_minus", "trex", "take away", 1.00, 0.96),
    ("teach_correct_1", "trex", "Brilliant! You taught T-Rex! Roar-some maths!", 1.06, 0.97),
    ("teach_correct_2", "trex", "Woohoo! Spot on! You are a super clever dino teacher!", 1.06, 0.97),
    ("teach_try_again_1", "trex", "Ooh, nearly! Count the colourful fruit and have another go!", 1.00, 0.96),
    ("teach_try_again_2", "trex", "Good try! T-Rex is scratching his head too. Try another number!", 1.00, 0.96),
]

# Numbers 0..20 spoken crisply for dynamic UK Year 1 questions.
NUM_WORDS = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty",
]
for _idx, _word in enumerate(NUM_WORDS):
    CLIPS.append((f"num_{_idx}", "trex", f"{_word}!", 1.02, 0.96))

# Every clip is levelled to this loudness so no line (and no number inside a
# maths question) jumps out. Peaks are held under PEAK_CEILING by a limiter.
TARGET_LUFS = -19.0
PEAK_CEILING = 0.891  # -1 dBFS
