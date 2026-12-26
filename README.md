# MIDI File Inspector

Parse Standard MIDI Files, running status, tempo events, track names, and note counts.

**Language:** Rust · **License:** MIT · **Data:** Local by default

## What it does

- Standard MIDI header and track parsing
- Running status and variable-length timing
- Tempo, track names and note-event counts

## Requirements

Rust stable and Cargo.

## Install, validate, and run

```sh
cargo test
python3 examples/make_fixture.py
cargo run -- examples/demo.mid
```

Run `--help` where supported, or follow the examples in [docs/usage.md](docs/usage.md). Input files are never overwritten unless explicitly documented.

## Usage and examples

See [docs/usage.md](docs/usage.md) for a walkthrough and [docs/architecture.md](docs/architecture.md) for implementation details. Tests are deterministic and do not require an exchange, paid API, external model, microphone, or private data.

## Boundaries

Reads Standard MIDI Files; reports ticks rather than claiming an exact elapsed duration across SMPTE/tempo maps.

## Privacy

No analytics or accounts are built in. Local file tools process only the paths you supply. For model-server and weather apps, the interface and usage guide identify the destination and the data sent. Do not commit personal input files, model credentials, or generated recordings.

## Development

Run the validation commands above before submitting changes. GitHub Actions runs these checks on pushes and pull requests. See the workflow for the reproducible toolchain. A successful workflow verifies the tested paths; manual audio-device behavior is documented separately.

## Channel counts

Inspect MIDI track metadata, tempo and timing with a per-channel breakdown of note-on events.
