//! The Joey app icon (design/icon/Joey-icon.svg), drawn with tiny-skia so it is sharp at every size.
//! Used for the logo in the window, the window/taskbar icon and (through build.rs) the .exe icon.
//! The paths are copied from the SVG, in its 256 × 256 coordinate space.

use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

/// 1/√2 – the SVG rotates the two pencil cuts by 45°.
const R: f32 = std::f32::consts::FRAC_1_SQRT_2;

const ORANGE: (u8, u8, u8) = (201, 79, 27);

/// Renders the icon into a `size` × `size` pixmap (premultiplied RGBA).
pub fn render(size: u32) -> Pixmap {
    let mut pm = Pixmap::new(size, size).expect("icon size must not be zero");
    let s = size as f32 / 256.0;
    let base = Transform::from_scale(s, s);
    let orange = Color::from_rgba8(ORANGE.0, ORANGE.1, ORANGE.2, 255);
    let white = Color::WHITE;

    // rounded square
    let tile = path(|b| {
        b.move_to(64.0, 8.0);
        b.line_to(192.0, 8.0);
        b.cubic_to(222.929, 8.0, 248.0, 33.071, 248.0, 64.0);
        b.line_to(248.0, 192.0);
        b.cubic_to(248.0, 222.929, 222.929, 248.0, 192.0, 248.0);
        b.line_to(64.0, 248.0);
        b.cubic_to(33.071, 248.0, 8.0, 222.929, 8.0, 192.0);
        b.line_to(8.0, 64.0);
        b.cubic_to(8.0, 33.071, 33.071, 8.0, 64.0, 8.0);
        b.close();
    });
    fill(&mut pm, &tile, orange, base);

    // open book
    let book = path(|b| {
        b.move_to(128.0, 83.8);
        b.cubic_to(111.533, 70.8, 86.4, 65.6, 55.2, 67.334);
        b.line_to(55.2, 169.6);
        b.cubic_to(86.4, 167.867, 111.533, 173.067, 128.0, 186.067);
        b.cubic_to(144.467, 173.067, 169.6, 167.867, 200.8, 169.6);
        b.line_to(200.8, 67.334);
        b.cubic_to(169.6, 65.6, 144.467, 70.8, 128.0, 83.8);
        b.close();
    });
    stroke(&mut pm, &book, white, 16.47, base.pre_translate(0.0, 4.333));

    // spine
    let spine = line(76.866, 116.734, 179.133, 116.734);
    stroke(&mut pm, &spine, white, 16.47, base.pre_concat(Transform::from_row(0.0, 1.0, 1.0, 0.0, 11.2665, 11.2665)));

    // two text lines on the left page
    let lines = path(|b| {
        b.move_to(76.867, 118.467);
        b.cubic_to(89.867, 118.467, 99.4, 120.201, 107.2, 123.667);
        b.move_to(76.867, 144.467);
        b.cubic_to(89.867, 144.467, 99.4, 146.201, 107.2, 149.667);
    });
    stroke(&mut pm, &lines, white, 10.21, base.pre_translate(0.0, -12.134));

    // pencil: an orange halo first, so it cuts cleanly through the book, then the white body
    let pencil = path(|b| {
        b.move_to(141.867, 178.949);
        b.line_to(171.589, 170.676);
        b.line_to(206.826, 135.439);
        b.cubic_to(212.749, 129.516, 212.749, 119.913, 206.826, 113.99);
        b.cubic_to(200.903, 108.067, 191.3, 108.067, 185.377, 113.99);
        b.line_to(150.14, 149.227);
        b.line_to(141.867, 178.949);
        b.close();
    });
    let t = base.pre_translate(0.0, -31.016);
    fill(&mut pm, &pencil, orange, t);
    stroke(&mut pm, &pencil, orange, 19.07, t);
    fill(&mut pm, &pencil, white, t);
    stroke(&mut pm, &pencil, white, 4.33, t);

    // the two cuts across the pencil
    let cut1 = line(140.498, 127.064, 181.231, 127.064);
    stroke(&mut pm, &cut1, orange, 6.5, base.pre_concat(Transform::from_row(R, R, R, -R, -42.732048, 105.035_29)));
    let cut2 = line(169.914, 156.48, 210.646, 156.48);
    stroke(&mut pm, &cut2, orange, 6.5, base.pre_concat(Transform::from_row(R, R, R, -R, -54.916347, 75.619_79)));

    // pencil tip
    let tip = path(|b| {
        b.move_to(141.867, 118.914);
        b.line_to(152.714, 115.666);
        b.line_to(145.115, 108.067);
        b.line_to(141.867, 118.914);
        b.close();
    });
    fill(&mut pm, &tip, orange, base.pre_translate(0.0, 29.019));
    pm
}

/// The icon as straight (not premultiplied) RGBA bytes, row by row from the top.
pub fn rgba(size: u32) -> Vec<u8> {
    render(size)
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

/// A Windows .ico file holding the icon at the given sizes (32-bit bitmaps, no PNG encoder needed).
#[allow(dead_code)] // used by build.rs
pub fn ico(sizes: &[u32]) -> Vec<u8> {
    let images: Vec<Vec<u8>> = sizes.iter().map(|&s| dib(s)).collect();
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (s, img) in sizes.iter().zip(&images) {
        let d = if *s >= 256 { 0 } else { *s as u8 };
        out.extend_from_slice(&[d, d, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes()); // colour planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        out.extend_from_slice(&(img.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += img.len() as u32;
    }
    for img in images {
        out.extend_from_slice(&img);
    }
    out
}

/// One icon image: BITMAPINFOHEADER, BGRA pixels bottom-up, then an empty AND mask.
fn dib(size: u32) -> Vec<u8> {
    let px = rgba(size);
    let mask_row = size.div_ceil(32) * 4;
    let mut out = Vec::new();
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&(2 * size as i32).to_le_bytes()); // colour + mask
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&(size * size * 4 + mask_row * size).to_le_bytes());
    out.extend_from_slice(&[0; 16]);
    for y in (0..size).rev() {
        for x in 0..size {
            let i = ((y * size + x) * 4) as usize;
            out.extend_from_slice(&[px[i + 2], px[i + 1], px[i], px[i + 3]]);
        }
    }
    out.extend(std::iter::repeat_n(0u8, (mask_row * size) as usize));
    out
}

fn path(build: impl FnOnce(&mut PathBuilder)) -> Path {
    let mut b = PathBuilder::new();
    build(&mut b);
    b.finish().expect("icon path")
}

fn line(x1: f32, y1: f32, x2: f32, y2: f32) -> Path {
    path(|b| {
        b.move_to(x1, y1);
        b.line_to(x2, y2);
    })
}

fn paint(c: Color) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(c);
    p.anti_alias = true;
    p
}

fn fill(pm: &mut Pixmap, p: &Path, c: Color, t: Transform) {
    pm.fill_path(p, &paint(c), FillRule::Winding, t, None);
}

fn stroke(pm: &mut Pixmap, p: &Path, c: Color, width: f32, t: Transform) {
    let st = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, miter_limit: 10.0, ..Default::default() };
    pm.stroke_path(p, &paint(c), &st, t, None);
}
