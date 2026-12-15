"""Acoustic typing exposure self test: classifier and report.

Orchestrates the Rust feature extractor, enrols per key spectral
profiles from an enrolment recording of the same keyboard, matches a
test recording against those profiles, and prints an exposure report.

Defensive scope only: the tool measures recordings a person made of
their own typing, on their own keyboard, to show how much of that
typing a recording gives away. No capture, no live microphone, no
monitoring of anyone else.
"""

import argparse
import json
import math
import subprocess
import sys
from pathlib import Path

# Combined log frequency distance at or below this value counts as a
# match. Enrolled keys sit about 0.2 apart in log2 frequency, and
# synthesis jitter stays under 0.01, so 0.09 separates the two cleanly.
MATCH_TOLERANCE = 0.09
MIN_MARGIN = 0.02
CONFIDENCE_FLOOR = 0.5

MITIGATIONS = [
    "Use a password manager with autofill, or passkeys, so secrets are never typed where a microphone can hear them.",
    "Mute the microphone while typing credentials on calls and in recorded meetings.",
    "Treat desk recordings and screen shares as sensitive: typing audible in a recording is typing a listener can study.",
    "Prefer quieter keyboards and keep phones and recorders away from the keyboard during sensitive work.",
]


def run_features(binary, wav_path):
    """Runs the Rust extractor on one WAV file and returns parsed JSON."""
    proc = subprocess.run(
        [str(binary), "features", str(wav_path)],
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"feature extraction failed for {wav_path}: {proc.stderr.strip()}")
    return json.loads(proc.stdout)


def build_profiles(enrol_features, enrol_keys):
    """Builds one spectral profile per key from enrolment events."""
    events = enrol_features["events"]
    if len(events) != len(enrol_keys):
        raise ValueError(
            f"enrolment mismatch: {len(events)} events segmented for {len(enrol_keys)} keys"
        )
    grouped = {}
    for key, event in zip(enrol_keys, events):
        grouped.setdefault(key, []).append(event)
    profiles = {}
    for key, evs in grouped.items():
        profiles[key] = {
            "peak_freq_hz": sum(e["peak_freq_hz"] for e in evs) / len(evs),
            "centroid_hz": sum(e["centroid_hz"] for e in evs) / len(evs),
            "samples": len(evs),
        }
    return profiles


def _distance(event, profile):
    d_freq = abs(math.log2(event["peak_freq_hz"] / profile["peak_freq_hz"]))
    d_cent = abs(math.log2(event["centroid_hz"] / profile["centroid_hz"]))
    return d_freq + 0.5 * d_cent


def match_event(event, profiles):
    """Matches one event to the nearest profile.

    Returns (key, confidence) or (None, confidence) when the nearest
    profile sits too far away or too close to the runner up.
    """
    ranked = sorted(
        ((key, _distance(event, profile)) for key, profile in profiles.items()),
        key=lambda item: item[1],
    )
    best_key, best_dist = ranked[0]
    second_dist = ranked[1][1] if len(ranked) > 1 else float("inf")
    confidence = max(0.0, min(1.0, 1.0 - best_dist / MATCH_TOLERANCE))
    if best_dist > MATCH_TOLERANCE or (second_dist - best_dist) < MIN_MARGIN:
        return None, confidence
    return best_key, confidence


def rating_for(recovered, total):
    """Exposure rating on the house Pass, Fix, Kill scale.

    Kill means the recording gives the typing away and the habit has to
    change. Pass means little was recoverable under these conditions.
    """
    if total == 0:
        return "Pass"
    frac = recovered / total
    if frac >= 0.7:
        return "Kill"
    if frac >= 0.35:
        return "Fix"
    return "Pass"


def build_report(test_features, profiles):
    events = test_features["events"]
    results = []
    recovered_text = []
    recovered = 0
    for event in events:
        key, confidence = match_event(event, profiles)
        known = key is not None and confidence >= CONFIDENCE_FLOOR
        if known:
            recovered += 1
            recovered_text.append(key)
        else:
            recovered_text.append("?")
        results.append(
            {
                "start_ms": event["start_ms"],
                "peak_freq_hz": event["peak_freq_hz"],
                "matched_key": key if known else None,
                "confidence": round(confidence, 3),
            }
        )
    total = len(events)
    return {
        "total_keystrokes": total,
        "recovered_with_confidence": recovered,
        "unknown": total - recovered,
        "recovered_fraction": round(recovered / total, 3) if total else 0.0,
        "recovered_text": "".join(recovered_text),
        "exposure_rating": rating_for(recovered, total),
        "events": results,
        "mitigations": MITIGATIONS,
    }


def format_text(report):
    lines = [
        "Acoustic typing exposure report",
        f"Keystrokes segmented: {report['total_keystrokes']}",
        f"Recovered with confidence: {report['recovered_with_confidence']}",
        f"Unknown: {report['unknown']}",
        f"Recovered text: {report['recovered_text']}  (? marks a keystroke that stayed unknown)",
        f"Exposure rating: {report['exposure_rating']}",
        "",
        "What reduces the exposure:",
    ]
    lines.extend(f"- {m}" for m in report["mitigations"])
    return "\n".join(lines)


def main(argv=None):
    parser = argparse.ArgumentParser(description="Acoustic typing exposure self test")
    parser.add_argument("--enrol", required=True, help="enrolment WAV, same keyboard")
    parser.add_argument("--enrol-keys", required=True, help="keys typed in the enrolment WAV, in order")
    parser.add_argument("--test", required=True, help="test WAV to measure")
    parser.add_argument("--bin", default=None, help="path to the acoustic-exposure-check binary")
    parser.add_argument("--out", default=None, help="write the JSON report to this path")
    args = parser.parse_args(argv)

    binary = args.bin
    if binary is None:
        root = Path(__file__).resolve().parent.parent
        binary = root / "target" / "release" / "acoustic-exposure-check"
    if not Path(binary).exists():
        print(f"binary not found at {binary}; build first with: cargo build --release", file=sys.stderr)
        return 2

    enrol_features = run_features(binary, args.enrol)
    profiles = build_profiles(enrol_features, list(args.enrol_keys))
    test_features = run_features(binary, args.test)
    report = build_report(test_features, profiles)
    print(format_text(report))
    if args.out:
        Path(args.out).write_text(json.dumps(report, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
