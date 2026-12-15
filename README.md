# ovia-inc-acoustic-exposure-check

A defensive self test that measures how much of a typing recording a
listener could recover. Feed the tool two WAV files, an enrolment
recording and a test recording, both made by the same person on the
same keyboard, and the tool reports how many keystrokes in the test
recording match enrolled keys with confidence, how many stay unknown,
and what to change so the next recording gives less away.

Created by Ovia Inc.

## Defensive scope

The tool measures recordings a person made of their own typing, on
their own keyboard, for their own awareness. The tool works offline on
audio files supplied by the user. The tool has no live microphone mode,
no background capture, and no monitoring features, by design. Research
behind the tool: deep learning classifiers have recovered laptop
keystrokes from phone and call recordings at high accuracy since 2023,
so the honest defence starts with knowing how exposed a given setup is.

## Why a Rust and Python mesh

Build reuse line: Rust covers capture side work and feature extraction
because the chart gives Rust the single self contained binary, the
speed and the strongest checker at build time. Python covers the
classifier and the report because the chart gives Python models and
orchestration. The mesh reuses the checker pattern from the OVIA
security checker fleet: enrol, measure, verdict, mitigation. Strict
typing in Rust catches whole classes of error before the binary runs,
and the Python side stays small enough to read at a glance.

## How the check works

1. Enrolment. The user records a short WAV while typing a known key
   sequence on the keyboard under test, and passes that sequence with
   the recording. The Rust binary segments keystroke events by frame
   energy and extracts spectral features per event: dominant frequency,
   spectral centroid, zero crossing rate, duration and energy. The
   Python side averages the enrolled events into one profile per key.
2. Test. The user records a second WAV of typing on the same keyboard.
   The Rust binary extracts the same features per keystroke.
3. Matching. Each test keystroke is compared with every enrolled
   profile in log frequency space. A keystroke counts as recovered when
   the nearest profile sits within tolerance and clear of the runner
   up. Everything else stays unknown.
4. Report. The report states the keystroke count, the recovered count
   with confidence, the unknown count, the recovered text with a ?
   wherever a keystroke stayed unknown, an exposure rating, and the
   standard mitigations.

## Build and run

```sh
cargo build --release
python3 python/make_fixtures.py /tmp/fixtures
KEYS=$(python3 -c "import json;print(''.join(json.load(open('/tmp/fixtures/ground_truth.json'))['enrol_keys']))")
python3 python/exposure_check.py \
  --enrol /tmp/fixtures/enrol.wav \
  --enrol-keys "$KEYS" \
  --test /tmp/fixtures/test.wav \
  --out /tmp/fixtures/report.json
```

The fixture generator synthesises keystroke clicks at one distinct
frequency per key, so the whole pipeline runs and tests with no real
recordings. Real use swaps the two fixture files for two recordings of
the user typing on the keyboard under test, with the enrolment key
sequence typed in the same order as the recording.

The Rust binary also runs on its own:

```sh
target/release/acoustic-exposure-check features recording.wav
```

## Exposure rating

- Pass: little was recoverable under these conditions. Keep the habits
  that produced the result.
- Fix: a meaningful share of keystrokes came back. Apply the
  mitigations and measure again.
- Kill: the recording gives the typing away. The habit has to change
  before the next sensitive call or recording.

## Mitigations the report carries

- Use a password manager with autofill, or passkeys, so secrets are
  never typed where a microphone can hear them.
- Mute the microphone while typing credentials on calls and in
  recorded meetings.
- Treat desk recordings and screen shares as sensitive: typing audible
  in a recording is typing a listener can study.
- Prefer quieter keyboards and keep phones and recorders away from
  the keyboard during sensitive work.

## Tests

```sh
cargo test --release
python3 -m unittest discover -s python/tests -v
```

Rust tests cover segmentation, peak frequency accuracy, silence
handling and WAV round trip on synthesised signals. Python tests build
synthetic fixtures and cover segmentation counts end to end, matching
accuracy on enrolled keys, the unknown path for an unenrolled key, and
the report shape and rating.

## Limits of v0

- Features are simple spectral summaries, not a trained neural
  classifier. Real keyboards vary by key position, typing force and
  room acoustics, so real world recovery will differ from the synthetic
  fixtures, usually downward.
- Enrolment and test recordings must come from the same keyboard in
  similar conditions. A profile enrolled on one keyboard says little
  about another.
- WAV input only, 16 bit PCM, mono or stereo.
- The rating is a guide for the person who made the recordings, not a
  certification of any setup.

## Layout

- `src/` Rust feature extractor, one binary, no dependencies.
- `python/exposure_check.py` classifier, matching and report.
- `python/make_fixtures.py` synthetic fixture generator.
- `python/tests/` end to end pipeline tests.

Français : [README.fr.md](README.fr.md). Español : [README.es.md](README.es.md).
