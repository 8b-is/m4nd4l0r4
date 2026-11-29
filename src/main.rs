#![deny(clippy::float_arithmetic)]

use m4nd4l0r4::{
    default_page_trits, m4nd4l0r4_dihedral_brush_mask64, m4nd4l0r4_encode_phx_frame64,
    m4nd4l0r4_petal_index_64, m4nd4l0r4_trit_pack_fpq64, masks_from_trits, phx_frame64_to_hex,
    render_mandala_svg, MandalaPage, MandalaSvgStyle, LOVE_SEAL,
};
use std::env;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;

fn main() {
    let mut page_idx = 0u64;
    let mut style = MandalaSvgStyle::StainedGlass;
    let mut out_svg: Option<PathBuf> = None;
    let mut as_json = false;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--page" => {
                if let Some(val) = args.next() {
                    page_idx = val.parse().unwrap_or(0);
                }
            }
            "--printable" => style = MandalaSvgStyle::Printable,
            "--export-svg" => out_svg = args.next().map(PathBuf::from),
            "--json" => as_json = true,
            _ => {}
        }
    }

    let page = MandalaPage::from_index(page_idx);
    let trits = default_page_trits(page);
    let (pos_mask, neg_mask) = masks_from_trits(&trits);
    let pos_count = pos_mask.count_ones();
    let neg_count = neg_mask.count_ones();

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

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    if as_json {
        let _ = writeln!(
            out,
            "{{\"ok\":true,\"page\":\"{}\",\"title\":\"{}\",\"pos_count\":{},\"neg_count\":{},\"fpq64\":\"0x{fpq64:016X}\",\"phx64_seal\":\"0x{phx_seal:016x}\",\"phx64_hex\":\"{phx_hex}\",\"sym7_mask\":\"0x{sym7:016X}\",\"seal\":\"{LOVE_SEAL}\"}}",
            page.slug(),
            page.title(),
            pos_count,
            neg_count,
        );
    } else {
        let zero_count = 64 - pos_count - neg_count;
        let _ = writeln!(
            out,
            "M4ND4L0R4 ZERO-FLOAT SACRED GEOMETRY ({LOVE_SEAL})\n\
               page     : {}\n\
               crayons  : +1={} Amber | -1={} Cobalt | 0={} Line-Art\n\
               fpq64    : 0x{fpq64:016X} (sym7_mask=0x{sym7:016X})\n\
               phx64    : seal=0x{phx_seal:016x} ({phx_hex})",
            page.title(),
            pos_count,
            neg_count,
            zero_count,
        );
    }
    let _ = out.flush();
}
