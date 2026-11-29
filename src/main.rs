#![deny(clippy::float_arithmetic)]

use m4nd4l0r4::{
    default_page_trits, m4nd4l0r4_dihedral_brush_mask64, m4nd4l0r4_encode_phx_frame64,
    m4nd4l0r4_petal_index_64, m4nd4l0r4_trit_pack_fpq64, masks_from_trits, phx_frame64_to_hex,
    render_mandala_svg, MandalaPage, MandalaSvgStyle, LOVE_SEAL,
};
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut page_idx = 0u64;
    let mut style = MandalaSvgStyle::StainedGlass;
    let mut out_svg: Option<PathBuf> = None;
    let mut as_json = false;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--page" if i + 1 < args.len() => {
                page_idx = args[i + 1].parse().unwrap_or(0);
                i += 1;
            }
            "--printable" => style = MandalaSvgStyle::Printable,
            "--export-svg" if i + 1 < args.len() => {
                out_svg = Some(PathBuf::from(&args[i + 1]));
                i += 1;
            }
            "--json" => as_json = true,
            _ => {}
        }
        i += 1;
    }

    let page = MandalaPage::from_index(page_idx);
    let trits = default_page_trits(page);
    let (pos_mask, neg_mask) = masks_from_trits(&trits);
    let fpq64 = m4nd4l0r4_trit_pack_fpq64(pos_mask, neg_mask);
    let phx_frame = m4nd4l0r4_encode_phx_frame64(pos_mask, neg_mask, (page_idx % 4) as u8);
    let phx_hex = phx_frame64_to_hex(&phx_frame);
    let phx_seal = u64::from_le_bytes([
        phx_frame[56],
        phx_frame[57],
        phx_frame[58],
        phx_frame[59],
        phx_frame[60],
        phx_frame[61],
        phx_frame[62],
        phx_frame[63],
    ]);
    let sample_idx = m4nd4l0r4_petal_index_64(3, 5);
    let sym7 = m4nd4l0r4_dihedral_brush_mask64(sample_idx, 7);

    if let Some(path) = out_svg {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let svg = render_mandala_svg(page, &trits, style);
        fs::write(&path, svg).expect("write SVG");
    }

    if as_json {
        println!(
            "{{\"ok\":true,\"page\":\"{}\",\"title\":\"{}\",\"pos_count\":{},\"neg_count\":{},\"fpq64\":\"0x{fpq64:016X}\",\"phx64_seal\":\"0x{phx_seal:016x}\",\"phx64_hex\":\"{phx_hex}\",\"sym7_mask\":\"0x{sym7:016X}\",\"seal\":\"{LOVE_SEAL}\"}}",
            page.slug(),
            page.title(),
            pos_mask.count_ones(),
            neg_mask.count_ones()
        );
    } else {
        println!("M4ND4L0R4 ZERO-FLOAT SACRED GEOMETRY ({LOVE_SEAL})");
        println!("  page     : {}", page.title());
        println!(
            "  crayons  : +1={} Amber | -1={} Cobalt | 0={} Line-Art",
            pos_mask.count_ones(),
            neg_mask.count_ones(),
            64 - pos_mask.count_ones() - neg_mask.count_ones()
        );
        println!("  fpq64    : 0x{fpq64:016X} (sym7_mask=0x{sym7:016X})");
        println!("  phx64    : seal=0x{phx_seal:016x} ({phx_hex})");
    }
}
