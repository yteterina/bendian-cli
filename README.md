# bendian-cli

`bendian-cli` is a small Rust CLI for moving integer hex values between big-endian and little-endian byte layouts. It came out of poking at log archive headers where the same length or timestamp field can appear in either order.

## What it does
- Accepts hex with or without a `0x` prefix.
- Infers byte width from the hex digit count, rounding up to whole bytes.
- Reverses the bytes within that width.
- Prints uppercase hex padded to the selected width.
- Rejects empty input, bad digits, values wider than 16 bytes, and values that do not fit an explicit width.

## Usage
```
cargo run --bin bendian -- 0x12345678 --to le
# 0x78563412
```

If leading zero bytes matter, set the width explicitly:
```
cargo run --bin bendian -- 0x1234 --to le --width 4
# 0x34120000
```

The input is read as the opposite order from `--to`; the tool always toggles byte order.

## Edge cases
- `0x` on its own is treated as empty input.
- Odd digit counts round up, so `0x123` is handled as a two-byte value.
- Width must be between 1 and 16 bytes.
- The output is a byte reversal, not a change to the numeric value.

## Tests
```
cargo test
```
