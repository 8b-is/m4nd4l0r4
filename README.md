# `8b-is/m4nd4l0r4`

`M4ND4L0R4` (`m4nd4l4` Mandala Coloring Book + `l0r4` `1.58`-bit Space-Time Optical LoRA) — zero-float sacred-geometry mandala coloring engine for DLP-Link `120 Hz` active-shutter glasses, `viz.vaked.dev`, `dyad-mapping`, and `g8t.is`.

`1` Bindu Core + `7` Inner Lotus + `14` Vajra Diamond + `21` Chladni/Poincare Star + `21` Sanctuary Rim = **`64` petals (`63` Vének Tanácsa Essences + `1` Refuge Trit `0`)**.

## Quickstart

```zsh
cargo test --release
cargo run --release -- --page 0 --printable --export-svg out/lotus_64.svg
```

## Features

- `#![deny(clippy::float_arithmetic)]` across library and CLI (pure `u64`/`i64` arithmetic + `Q8` integer trig LUT).
- `4` coloring-book pages: `lotus_64`, `chladni_64`, `bolyai_64`, `wind_wheel_64`.
- `3` ternary Optical LoRA crayons: `+1` Golden Amber (`t+` Left Eye), `-1` Cobalt Blue (`t-` Right Eye), `0` Uncolored Line-Art Outline (visible cleanly across both eyes).
- Exports zero-purple printable black-on-white SVGs and dark stained-glass SVGs.
- Live interactive cockpit in `web/index.html`, `https://viz.vaked.dev/glass`, and `8b-is/dyad-mapping` (`:9120/glass`).

## `g8t.is` Zero-Float Capsules (`domain: m4nd4l0r4`)

| Function | Capsule ID | `.text` Bytes | Cycles/Op |
|---|---|---|---|
| `m4nd4l0r4_petal_index_64` | `2b59ef1e219040c2f7b20524a325bce8` | `253` B (`66` insns) | `1/1` |
| `m4nd4l0r4_dihedral_brush_mask64` | `650d23843ca7925167b81df1cef04573` | `474` B (`133` insns) | `1/1` |
| `m4nd4l0r4_trit_pack_fpq64` | `56336a75ae58ae81f9dfaa9ddbff776c` | `228` B (`57` insns) | `1/1` |

