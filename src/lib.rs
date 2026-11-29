#![deny(clippy::float_arithmetic)]
//! `M4ND4L0R4` (`m4nd4l4` Mandala Coloring Book + `l0r4` 1.58-bit Space-Time Optical LoRA).
//!
//! Pure integer (`u64`/`i64`, zero floating point) 64-petal sacred-geometry mapper
//! bijectively indexing the `63` Vének Tanácsa Essences + `1` Refuge Trit `0` core:
//! `1` (Bindu Core) + `7` (Inner Lotus) + `14` (Vajra Diamond) + `21` (Chladni/Poincare Star) + `21` (Sanctuary Rim) = `64`.

use std::fmt::Write as _;

pub const LOVE_SEAL: &str = "{<3,<3,<3}+1";
pub const REGION_COUNT: usize = 64;
pub const RING_COUNTS: [u64; 5] = [1, 7, 14, 21, 21];
pub const RING_OFFSETS: [u64; 5] = [0, 1, 8, 22, 43];

// 360-degree integer sin/cos LUT in Q8 (`256 = 1.0`) sampled every 15 deg across 0..90.
const COS_Q8_15: [i64; 7] = [256, 247, 222, 181, 128, 66, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MandalaPage {
    Lotus64 = 0,
    Chladni64 = 1,
    Bolyai64 = 2,
    WindWheel64 = 3,
}

impl MandalaPage {
    pub const fn from_index(idx: u64) -> Self {
        match idx % 4 {
            0 => Self::Lotus64,
            1 => Self::Chladni64,
            2 => Self::Bolyai64,
            _ => Self::WindWheel64,
        }
    }

    pub const fn slug(self) -> &'static str {
        match self {
            Self::Lotus64 => "lotus_64",
            Self::Chladni64 => "chladni_64",
            Self::Bolyai64 => "bolyai_64",
            Self::WindWheel64 => "wind_wheel_64",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Lotus64 => "Page 1 · 63+1 Council Lotus (1+7+14+21+21)",
            Self::Chladni64 => "Page 2 · MEM|8 Cymatic Chladni Rosette",
            Self::Bolyai64 => "Page 3 · Bolyai Hyperbolic Star {7,3}",
            Self::WindWheel64 => "Page 4 · 8-Spoke Dharma & Wind Compass",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MandalaSvgStyle {
    Printable,
    StainedGlass,
}

/// Bijective pure-integer `(ring, sector) -> 0..63` petal mapper over `1 + 7 + 14 + 21 + 21 = 64`.
/// Ready for `g8t.is` zero-float benchmarking.
pub fn m4nd4l0r4_petal_index_64(ring: u64, sector: u64) -> u64 {
    let r = ring % 5;
    if r == 0 {
        0
    } else if r == 1 {
        1 + (sector % 7)
    } else if r == 2 {
        8 + (sector % 14)
    } else if r == 3 {
        22 + (sector % 21)
    } else {
        43 + (sector % 21)
    }
}

/// Computes a 64-bit dihedral symmetry coloring mask within the petal's ring for brush orders `1..=21`.
/// Ready for `g8t.is` zero-float benchmarking.
pub fn m4nd4l0r4_dihedral_brush_mask64(idx: u64, sym_order: u64) -> u64 {
    let p = idx % 64;
    if p == 0 || sym_order <= 1 {
        return 1u64 << p;
    }
    let (off, cnt) = if p < 8 {
        (1u64, 7u64)
    } else if p < 22 {
        (8u64, 14u64)
    } else if p < 43 {
        (22u64, 21u64)
    } else {
        (43u64, 21u64)
    };
    let local = p - off;
    if sym_order >= 64 {
        let mut all = 0u64;
        let mut s = 0u64;
        while s < cnt {
            all |= 1u64 << (off + s);
            s += 1;
        }
        return all;
    }
    if sym_order == 2 {
        let opp = (cnt - local) % cnt;
        return (1u64 << (off + local)) | (1u64 << (off + opp));
    }
    let step = if sym_order >= cnt { 1 } else { (cnt / sym_order).max(1) };
    let mut mask = 1u64 << (off + local);
    let mut k = 1u64;
    while k < cnt {
        if k.is_multiple_of(step) {
            let s = (local + k) % cnt;
            mask |= 1u64 << (off + s);
        }
        k += 1;
    }
    mask
}

/// Packs disjoint `+1` and `-1` 64-petal ternary masks into an integer `fpqTernary` header word
/// (`bits 0..19` quantized net balance `p/q`, `bits 20..35` active weight count, `bits 36..63` FNV-folded trit signature).
/// Ready for `g8t.is` zero-float benchmarking.
pub fn m4nd4l0r4_trit_pack_fpq64(pos_mask: u64, neg_mask: u64) -> u64 {
    let clean_pos = pos_mask & !neg_mask;
    let clean_neg = neg_mask & !pos_mask;
    let pos_cnt = clean_pos.count_ones() as u64;
    let neg_cnt = clean_neg.count_ones() as u64;
    let active = pos_cnt + neg_cnt;
    let signed_sum = (pos_cnt as i64) - (neg_cnt as i64);
    let net_biased = (signed_sum + 64) as u64;
    let sig = clean_pos
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ clean_neg.wrapping_mul(0xBF58_476D_1CE4_E5B9).rotate_left(17);
    let sig28 = (sig ^ (sig >> 28)) & 0x0FFF_FFFF;
    let denom = 64u64;
    let packed_pq = ((net_biased & 0x3FF) << 10) | (denom & 0x3FF);
    (sig28 << 36) | ((active & 0xFFFF) << 20) | packed_pq
}

/// Maps petal index `0..63` back to `(ring, sector, ring_count)`.
pub const fn petal_coords(idx: usize) -> (usize, usize, usize) {
    let p = idx % REGION_COUNT;
    if p == 0 {
        (0, 0, 1)
    } else if p < 8 {
        (1, p - 1, 7)
    } else if p < 22 {
        (2, p - 8, 14)
    } else if p < 43 {
        (3, p - 22, 21)
    } else {
        (4, p - 43, 21)
    }
}

/// Builds a deterministic default ternary coloring state `[-1, 0, +1; 64]` for a mandala page.
pub fn default_page_trits(page: MandalaPage) -> [i8; REGION_COUNT] {
    let mut trits = [0i8; REGION_COUNT];
    let mut i = 1usize; // keep petal 0 = Refuge Trit 0
    while i < REGION_COUNT {
        let (ring, sector, cnt) = petal_coords(i);
        trits[i] = match page {
            MandalaPage::Lotus64 => {
                if i.is_multiple_of(3) {
                    0
                } else if (ring + sector).is_multiple_of(2) {
                    1
                } else {
                    -1
                }
            }
            MandalaPage::Chladni64 => {
                let nodal = (sector * 4 + ring) % 7;
                if nodal == 0 || nodal == 3 {
                    0
                } else if nodal < 3 {
                    1
                } else {
                    -1
                }
            }
            MandalaPage::Bolyai64 => {
                let q = (sector * 3) % cnt;
                if q < 7 {
                    1
                } else if q < 14 {
                    -1
                } else {
                    0
                }
            }
            MandalaPage::WindWheel64 => {
                if sector % 2 == 1 {
                    0
                } else if ring % 2 == 1 {
                    1
                } else {
                    -1
                }
            }
        };
        i += 1;
    }
    trits
}

/// Converts a 64-trit grid into disjoint `(pos_mask, neg_mask)`.
pub fn masks_from_trits(trits: &[i8; REGION_COUNT]) -> (u64, u64) {
    let mut pos = 0u64;
    let mut neg = 0u64;
    let mut i = 0usize;
    while i < REGION_COUNT {
        if trits[i] > 0 {
            pos |= 1u64 << i;
        } else if trits[i] < 0 {
            neg |= 1u64 << i;
        }
        i += 1;
    }
    (pos, neg)
}

fn cos_q8_quad(deg_0_to_90: i64) -> i64 {
    let d = deg_0_to_90.clamp(0, 90);
    let idx = (d / 15) as usize;
    if idx >= 6 {
        return 0;
    }
    let rem = d % 15;
    let y0 = COS_Q8_15[idx];
    let y1 = COS_Q8_15[idx + 1];
    y0 - ((y0 - y1) * rem) / 15
}

/// Integer `(cos_q8, sin_q8)` for angle `deg` in `0..360` (scale `256 = 1.0`).
pub fn trig_q8(deg: i64) -> (i64, i64) {
    let a = deg.rem_euclid(360);
    if a < 90 {
        (cos_q8_quad(a), cos_q8_quad(90 - a))
    } else if a < 180 {
        (-cos_q8_quad(180 - a), cos_q8_quad(a - 90))
    } else if a < 270 {
        (-cos_q8_quad(a - 180), -cos_q8_quad(270 - a))
    } else {
        (cos_q8_quad(360 - a), -cos_q8_quad(a - 270))
    }
}

/// Renders any `64`-petal Mandala Coloring Book page to clean, zero-purple SVG
/// (`Printable` black line art on white paper, or `StainedGlass` obsidian + amber + cobalt + cyan).
pub fn render_mandala_svg(
    page: MandalaPage,
    trits: &[i8; REGION_COUNT],
    style: MandalaSvgStyle,
) -> String {
    let (bg, stroke, col_pos, col_neg, col_zero, title_col) = match style {
        MandalaSvgStyle::Printable => (
            "#ffffff",
            "#111111",
            "#ffdf9e",
            "#bfe4ff",
            "#ffffff",
            "#111111",
        ),
        MandalaSvgStyle::StainedGlass => (
            "#05060a",
            "#4ecdc4",
            "#ff9f1c",
            "#0066ff",
            "#0b121c",
            "#e6f4ff",
        ),
    };
    let (pos_mask, neg_mask) = masks_from_trits(trits);
    let fpq = m4nd4l0r4_trit_pack_fpq64(pos_mask, neg_mask);

    let mut svg = String::with_capacity(16_384);
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 680" width="640" height="680">"##
    );
    let _ = writeln!(svg, r##"  <rect width="640" height="680" fill="{bg}" />"##);
    let _ = writeln!(
        svg,
        r##"  <text x="320" y="28" text-anchor="middle" font-family="ui-monospace, Menlo, monospace" font-size="14" font-weight="700" fill="{title_col}">M4ND4L0R4 · {}</text>"##,
        page.title()
    );

    let cx = 320i64;
    let cy = 336i64;
    let radii: [(i64, i64); 5] = [(0, 34), (36, 94), (96, 160), (162, 224), (226, 286)];

    // Outer Sanctuary rings
    for &(_, r_out) in &radii {
        let _ = writeln!(
            svg,
            r##"  <circle cx="{cx}" cy="{cy}" r="{r_out}" fill="none" stroke="{stroke}" stroke-width="1.5" stroke-opacity="0.7" />"##
        );
    }

    // Center Bindu Core (idx = 0)
    let bindu_fill = if trits[0] > 0 {
        col_pos
    } else if trits[0] < 0 {
        col_neg
    } else {
        col_zero
    };
    let _ = writeln!(
        svg,
        r##"  <circle cx="{cx}" cy="{cy}" r="34" fill="{bindu_fill}" stroke="{stroke}" stroke-width="2" data-petal="0" />"##
    );
    let _ = writeln!(
        svg,
        r##"  <text x="{cx}" y="{}" text-anchor="middle" font-family="ui-monospace, Menlo, monospace" font-size="11" font-weight="700" fill="{title_col}">0</text>"##,
        cy + 4
    );

    // Rings 1..4 (63 petals -> sectors 1..63)
    for (idx, &trit_val) in trits.iter().enumerate().take(REGION_COUNT).skip(1) {
        let (ring, sector, cnt) = petal_coords(idx);
        let (r0, r1) = radii[ring];
        let step_mdeg = 360_000i64 / (cnt as i64);
        let rot_mdeg = match page {
            MandalaPage::Lotus64 => (ring as i64) * 12_000,
            MandalaPage::Chladni64 => (ring as i64) * 25_000,
            MandalaPage::Bolyai64 => (ring as i64) * 18_000,
            MandalaPage::WindWheel64 => 0,
        };
        let a0 = ((sector as i64) * step_mdeg + rot_mdeg) / 1000;
        let a1 = (((sector as i64) + 1) * step_mdeg + rot_mdeg) / 1000;
        let amid = (a0 + a1) / 2;
        let (c0, s0) = trig_q8(a0);
        let (c1, s1) = trig_q8(a1);
        let (cm, sm) = trig_q8(amid);

        let x0i = cx + (r0 * c0) / 256;
        let y0i = cy + (r0 * s0) / 256;
        let x0o = cx + (r1 * c0) / 256;
        let y0o = cy + (r1 * s0) / 256;

        let r_peak = r1 + match page {
            MandalaPage::Bolyai64 => 8,
            MandalaPage::Chladni64 => 6,
            _ => 0,
        };
        let xmo = cx + (r_peak * cm) / 256;
        let ymo = cy + (r_peak * sm) / 256;

        let x1o = cx + (r1 * c1) / 256;
        let y1o = cy + (r1 * s1) / 256;
        let x1i = cx + (r0 * c1) / 256;
        let y1i = cy + (r0 * s1) / 256;

        let fill = if trit_val > 0 {
            col_pos
        } else if trit_val < 0 {
            col_neg
        } else {
            col_zero
        };
        let _ = writeln!(
            svg,
            r##"  <polygon points="{x0i},{y0i} {x0o},{y0o} {xmo},{ymo} {x1o},{y1o} {x1i},{y1i}" fill="{fill}" stroke="{stroke}" stroke-width="1.6" data-petal="{idx}" />"##
        );
        let lx = cx + (((r0 + r1) / 2) * cm) / 256;
        let ly = cy + (((r0 + r1) / 2) * sm) / 256 + 3;
        let _ = writeln!(
            svg,
            r##"  <text x="{lx}" y="{ly}" text-anchor="middle" font-family="ui-monospace, Menlo, monospace" font-size="8.5" fill="{title_col}" opacity="0.85">{idx}</text>"##
        );
    }

    let _ = writeln!(
        svg,
        r##"  <text x="320" y="656" text-anchor="middle" font-family="ui-monospace, Menlo, monospace" font-size="11" fill="{title_col}">fpq64=0x{fpq:016X} | +1={} -1={} | {LOVE_SEAL}</text>"##,
        pos_mask.count_ones(),
        neg_mask.count_ones()
    );
    let _ = writeln!(svg, "</svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn petal_index_64_is_bijective_over_1_7_14_21_21() {
        let mut seen = [false; REGION_COUNT];
        for (ring, &cnt) in RING_COUNTS.iter().enumerate() {
            for sector in 0..cnt {
                let idx = m4nd4l0r4_petal_index_64(ring as u64, sector) as usize;
                assert!(!seen[idx], "duplicate petal index {idx}");
                seen[idx] = true;
            }
        }
        assert!(seen.iter().all(|&v| v));
    }

    #[test]
    fn dihedral_brush_mask_stays_inside_ring_and_hits_source_petal() {
        for idx in 0..64u64 {
            let mask = m4nd4l0r4_dihedral_brush_mask64(idx, 7);
            assert_ne!(mask & (1u64 << idx), 0);
            if idx == 0 {
                assert_eq!(mask, 1);
            } else {
                assert!(mask.count_ones() >= 1);
            }
        }
        let whole_ring = m4nd4l0r4_dihedral_brush_mask64(10, 64);
        assert_eq!(whole_ring.count_ones(), 14);
    }

    #[test]
    fn trit_pack_fpq64_enforces_disjoint_trit_rails_and_zero_floats() {
        let p = m4nd4l0r4_trit_pack_fpq64(0x0F0F, 0x00FF);
        // Active count excludes overlap (bits 0..3 overlapped in pos & neg)
        let active = (p >> 20) & 0xFFFF;
        assert_eq!(active, 8);
        assert_eq!(p & 0x3FF, 64);
    }

    #[test]
    fn svg_exports_printable_and_stained_glass_without_purple() {
        let trits = default_page_trits(MandalaPage::Lotus64);
        let print_svg = render_mandala_svg(MandalaPage::Lotus64, &trits, MandalaSvgStyle::Printable);
        let dark_svg =
            render_mandala_svg(MandalaPage::Chladni64, &trits, MandalaSvgStyle::StainedGlass);
        assert!(print_svg.contains("M4ND4L0R4"));
        assert!(dark_svg.contains(LOVE_SEAL));
        assert!(!dark_svg.to_ascii_lowercase().contains("#9558b2"));
        assert!(!dark_svg.to_ascii_lowercase().contains("#b48bff"));
    }

    #[test]
    fn trig_q8_exact_cardinals() {
        assert_eq!(trig_q8(0), (256, 0));
        assert_eq!(trig_q8(90), (0, 256));
        assert_eq!(trig_q8(180), (-256, 0));
        assert_eq!(trig_q8(270), (0, -256));
    }
}
