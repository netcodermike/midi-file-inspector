# Using MIDI File Inspector

## Quick start

Run `cargo run -- examples/demo.mid`. The built executable also accepts any supported `.mid` file. Truncated chunks and malformed status bytes are rejected.

## Supported workflow

1. Standard MIDI header and track parsing.
2. Running status and variable-length timing.
3. Tempo, track names and note-event counts.

## Validation and troubleshooting

Run the commands in the README. Invalid inputs produce explicit errors rather than silently changing the requested operation. Browser audio requires a user gesture; microphone apps require HTTPS or localhost and permission. For file tools, supply supported input formats and writable output directories.

## Limitations

Reads Standard MIDI Files; reports ticks rather than claiming an exact elapsed duration across SMPTE/tempo maps.

Tests use synthetic fixtures. These tests do not certify hardware compatibility, real-world forecast quality, trained-model accuracy, or production suitability for every input.
