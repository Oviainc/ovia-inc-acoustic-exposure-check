"""Synthetic keystroke fixture generator.

Builds WAV recordings of synthesised keystroke clicks, one distinct
frequency per key, so the whole pipeline can be tested with no real
recordings. Defensive test data only: every sound here is generated,
nothing is captured from a real keyboard or a real person.
"""

import json
import math
import random
import wave
from pathlib import Path

SAMPLE_RATE = 22050

# One home frequency per enrolled key, spaced far enough apart that a
# spectral classifier can separate the keys cleanly.
KEY_FREQS = {key: 700.0 + 160.0 * i for i, key in enumerate("qwertyuiop")}

# A key that never appears in enrolment, far above every enrolled
# frequency, to exercise the unknown path in matching.
UNKNOWN_KEY = "z"
UNKNOWN_FREQ = 3400.0


def _click(freq, rng, sr=SAMPLE_RATE):
    """One keystroke click: a decaying harmonic burst at the key frequency."""
    jitter = 1.0 + rng.uniform(-0.004, 0.004)
    f = freq * jitter
    dur = 0.04
    n = int(dur * sr)
    amp = 0.75 * rng.uniform(0.85, 1.0)
    out = []
    for i in range(n):
        t = i / sr
        env = math.exp(-t * 90.0)
        v = amp * env * (
            math.sin(2.0 * math.pi * f * t)
            + 0.4 * math.sin(2.0 * math.pi * 2.0 * f * t)
            + 0.15 * math.sin(2.0 * math.pi * 3.0 * f * t)
        )
        out.append(v)
    return out


def _render(sequence, freq_map, rng, sr=SAMPLE_RATE):
    """Renders a key sequence as samples with quiet gaps between clicks."""
    samples = []
    lead = int(0.08 * sr)
    samples.extend([0.0] * lead)
    for key in sequence:
        gap = int(rng.uniform(0.19, 0.25) * sr)
        samples.extend([0.0] * gap)
        samples.extend(_click(freq_map[key], rng, sr))
    samples.extend([0.0] * lead)
    noise = 0.008
    return [s + rng.uniform(-noise, noise) for s in samples]


def _write_wav(path, samples, sr=SAMPLE_RATE):
    frames = b"".join(
        int(max(-1.0, min(1.0, s)) * 32767).to_bytes(2, "little", signed=True)
        for s in samples
    )
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes(frames)


def build_fixtures(out_dir, seed=7):
    """Writes enrol.wav, test.wav and ground_truth.json into out_dir.

    Enrolment carries every enrolled key three times in shuffled order.
    The test recording spells a word from enrolled keys with the unknown
    key inserted once, so matching has to recover the word and flag the
    unknown key.
    """
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    rng = random.Random(seed)

    enrol_keys = list(KEY_FREQS) * 3
    rng.shuffle(enrol_keys)
    freq_map = dict(KEY_FREQS)
    freq_map[UNKNOWN_KEY] = UNKNOWN_FREQ

    test_keys = list("typew") + [UNKNOWN_KEY] + list("riter")

    _write_wav(out / "enrol.wav", _render(enrol_keys, freq_map, rng))
    _write_wav(out / "test.wav", _render(test_keys, freq_map, rng))

    truth = {
        "enrol_keys": enrol_keys,
        "test_keys": test_keys,
        "key_freqs": KEY_FREQS,
        "unknown_key": UNKNOWN_KEY,
    }
    (out / "ground_truth.json").write_text(json.dumps(truth, indent=2))
    return truth


if __name__ == "__main__":
    import sys

    target = sys.argv[1] if len(sys.argv) > 1 else "fixtures"
    info = build_fixtures(target)
    print(f"fixtures written to {target}")
    print(f"enrol keys: {len(info['enrol_keys'])}, test keys: {len(info['test_keys'])}")
