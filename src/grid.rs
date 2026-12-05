//! Labelled grid overlay (A1, B2, ...) for canvas games that expose no clickable elements.
//! The model clicks "C4" instead of guessing pixel coordinates.

/// 5x7 bitmap font, rows top to bottom, 5 low bits per row (bit 4 = leftmost pixel).
fn glyph(c: char) -> [u8; 7] {
    match c {
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        _ => [0; 7],
    }
}

pub const MAX_COLS: usize = 16;
pub const MAX_ROWS: usize = 12;

#[derive(Clone, Copy)]
pub struct Grid {
    pub cols: usize,
    pub rows: usize,
}

impl Grid {
    /// Cells of roughly `cell` image pixels.
    pub fn for_size(w: usize, h: usize, cell: f64) -> Grid {
        let cols = ((w as f64 / cell).round() as usize).clamp(4, MAX_COLS);
        let rows = ((h as f64 / cell).round() as usize).clamp(3, MAX_ROWS);
        Grid { cols, rows }
    }

    pub fn label(&self, col: usize, row: usize) -> String {
        format!("{}{}", (b'A' + col as u8) as char, row + 1)
    }

    /// "C4" -> (col 2, row 3)
    pub fn parse(&self, s: &str) -> Option<(usize, usize)> {
        let s = s.trim().to_uppercase();
        let mut chars = s.chars();
        let c = chars.next()?;
        if !c.is_ascii_uppercase() {
            return None;
        }
        let row: usize = chars.as_str().parse().ok()?;
        let col = (c as u8 - b'A') as usize;
        (col < self.cols && row >= 1 && row <= self.rows).then_some((col, row - 1))
    }

    /// Centre of a cell as a fraction (0..1) of the image width / height.
    pub fn centre(&self, col: usize, row: usize) -> (f64, f64) {
        ((col as f64 + 0.5) / self.cols as f64, (row as f64 + 0.5) / self.rows as f64)
    }
}

/// Draw the grid onto a PNG. Returns the new PNG, or the input unchanged on any decode problem.
pub fn draw(png_bytes: &[u8], grid: Grid) -> Vec<u8> {
    draw_inner(png_bytes, grid).unwrap_or_else(|| png_bytes.to_vec())
}

fn draw_inner(png_bytes: &[u8], grid: Grid) -> Option<Vec<u8>> {
    let mut dec = png::Decoder::new(png_bytes);
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width as usize, info.height as usize);
    let ch = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        _ => return None,
    };
    let mut img = Img { buf, w, h, ch };

    let line = [255u8, 230, 0];
    for c in 1..grid.cols {
        let x = c * w / grid.cols;
        for y in 0..h {
            img.blend(x, y, line, 0.55);
        }
    }
    for r in 1..grid.rows {
        let y = r * h / grid.rows;
        for x in 0..w {
            img.blend(x, y, line, 0.55);
        }
    }
    let scale = if w.min(h) > 900 { 3 } else { 2 };
    for r in 0..grid.rows {
        for c in 0..grid.cols {
            let x0 = c * w / grid.cols + 2;
            let y0 = r * h / grid.rows + 2;
            img.text(x0, y0, &grid.label(c, r), scale);
        }
    }

    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w as u32, h as u32);
        enc.set_color(if ch == 4 { png::ColorType::Rgba } else { png::ColorType::Rgb });
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().ok()?;
        writer.write_image_data(&img.buf[..w * h * ch]).ok()?;
    }
    Some(out)
}

struct Img {
    buf: Vec<u8>,
    w: usize,
    h: usize,
    ch: usize,
}

impl Img {
    fn blend(&mut self, x: usize, y: usize, rgb: [u8; 3], a: f64) {
        if x >= self.w || y >= self.h {
            return;
        }
        let i = (y * self.w + x) * self.ch;
        for k in 0..3 {
            let v = self.buf[i + k] as f64 * (1.0 - a) + rgb[k] as f64 * a;
            self.buf[i + k] = v as u8;
        }
    }

    fn text(&mut self, x0: usize, y0: usize, s: &str, scale: usize) {
        let tw = s.len() * 6 * scale + scale;
        let th = 9 * scale;
        for y in y0..y0 + th {
            for x in x0..x0 + tw {
                self.blend(x, y, [0, 0, 0], 0.7);
            }
        }
        for (n, c) in s.chars().enumerate() {
            let g = glyph(c);
            for (ry, bits) in g.iter().enumerate() {
                for rx in 0..5 {
                    if bits & (0x10 >> rx) != 0 {
                        for dy in 0..scale {
                            for dx in 0..scale {
                                let x = x0 + scale + (n * 6 + rx) * scale + dx;
                                let y = y0 + scale + ry * scale + dy;
                                self.blend(x, y, [255, 255, 0], 1.0);
                            }
                        }
                    }
                }
            }
        }
    }
}
