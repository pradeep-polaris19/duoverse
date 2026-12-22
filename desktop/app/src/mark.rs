// SPDX-License-Identifier: GPL-3.0-or-later
//! The Duoverse logo: the gradient interlocking D on its honeycomb tile
//! (the confirmed final icon, also `desktop/app/duoverse.ico` and
//! `qml/duoverse-logo.png`). The colour mark is that bitmap, embedded as
//! zlib-compressed RGBA and box-averaged down to any size: the tray, window
//! and toast icons at runtime and the setup window's emblem.
//!
//! The one-colour glyph (tray, menu bar, symbolic icon, the app's own mark)
//! keeps the drop fused to the loops below 32 device pixels, where a gap
//! would break it into fragments, and from 32 up masks a gap around a
//! smaller drop so the drop reads as its own element ([`KNOCKOUT_FROM`]).

/// The loops in a 100×100 design grid, before the tilt: each is two cubic
/// Béziers (start, control, control, end, control, control, end).
const LEFT_LOOP: [(f32, f32); 7] =
    [(41.5, 42.5), (26.0, 24.0), (13.5, 31.0), (13.5, 50.0), (13.5, 69.0), (26.0, 76.0), (41.5, 57.5)];
const RIGHT_LOOP: [(f32, f32); 7] =
    [(58.5, 42.5), (74.0, 24.0), (86.5, 31.0), (86.5, 50.0), (86.5, 69.0), (74.0, 76.0), (58.5, 57.5)];
/// The tilt, degrees (counterclockwise on screen).
#[cfg(test)]
const TILT: f32 = -25.0;
/// sin and cos of `-TILT`, written out: the platform maths libraries may
/// round `sin_cos` differently in the last bit, and every system must draw
/// the same pixels (the build and `cargo xtask icons` compare them).
const TILT_SIN: f32 = 0.422_618_26;
const TILT_COS: f32 = 0.906_307_8;

/// The one-colour glyph's loops are scaled up from the tile's: without the
/// tile they span about 80 of the 100 units, scaled to about 96.
const GLYPH_SCALE: f32 = 1.18;
/// From this many device pixels up, the one-colour glyph masks a gap around
/// the drop (the knockout); below it the drop stays fused to the loops.
#[allow(dead_code)]
pub const KNOCKOUT_FROM: usize = 32;
/// The knockout's drop radius and the gap around it, design units.
const KNOCKOUT_DROP: f32 = 7.0;
const KNOCKOUT_GAP: f32 = 5.0;

/// Supersampling grid per pixel (SS×SS samples) for smooth edges.
const SS: usize = 4;

/// The final logo at 256×256, straight-alpha RGBA, zlib-compressed.
const LOGO_ZLIB: &[u8] = include_bytes!("duoverse-logo.rgba.zlib");
const LOGO_SIZE: usize = 256;

/// Renders the logo as straight-alpha RGBA, row by row, `size`×`size`:
/// area-averaged from the 256 px master (premultiplied, so the transparent
/// corners don't darken the tile's edge).
pub fn render(size: usize) -> Vec<u8> {
    let logo = miniz_oxide::inflate::decompress_to_vec_zlib(LOGO_ZLIB).expect("the embedded logo");
    debug_assert_eq!(logo.len(), LOGO_SIZE * LOGO_SIZE * 4);
    let mut out = vec![0u8; size * size * 4];
    let scale = LOGO_SIZE as f32 / size as f32;
    for py in 0..size {
        for px in 0..size {
            let (x0, y0) = (px as f32 * scale, py as f32 * scale);
            let (x1, y1) = (x0 + scale, y0 + scale);
            let mut acc = [0f32; 4];
            let mut sy = y0.floor() as usize;
            while (sy as f32) < y1 && sy < LOGO_SIZE {
                let wy = (y1.min(sy as f32 + 1.0) - y0.max(sy as f32)).max(0.0);
                let mut sx = x0.floor() as usize;
                while (sx as f32) < x1 && sx < LOGO_SIZE {
                    let wx = (x1.min(sx as f32 + 1.0) - x0.max(sx as f32)).max(0.0);
                    let i = (sy * LOGO_SIZE + sx) * 4;
                    let a = f32::from(logo[i + 3]) / 255.0;
                    for c in 0..3 {
                        acc[c] += f32::from(logo[i + c]) * a * wx * wy;
                    }
                    acc[3] += a * wx * wy;
                    sx += 1;
                }
                sy += 1;
            }
            let area = scale * scale;
            let alpha = acc[3] / area;
            let i = (py * size + px) * 4;
            if alpha > 0.0 {
                for c in 0..3 {
                    out[i + c] = (acc[c] / area / alpha).round().clamp(0.0, 255.0) as u8;
                }
                out[i + 3] = (alpha * 255.0).round() as u8;
            }
        }
    }
    out
}

/// The one-colour glyph's sizes in the design grid, before [`GLYPH_SCALE`].
struct GlyphGeometry {
    stroke: f32,
    drop: f32,
    /// The radius of the gap masked around the drop (0: none, fused).
    gap: f32,
}

impl GlyphGeometry {
    fn for_size(size: usize) -> Self {
        if size < KNOCKOUT_FROM {
            GlyphGeometry { stroke: 13.0, drop: 9.6, gap: 0.0 }
        } else {
            GlyphGeometry { stroke: 11.6, drop: KNOCKOUT_DROP, gap: KNOCKOUT_DROP + KNOCKOUT_GAP }
        }
    }
}

/// The mark in one colour, for the tray (#479): the two loops and the drop
/// only, no tile, a little larger so it fills the square like other tray
/// icons. From [`KNOCKOUT_FROM`] pixels up, a gap separates the drop from
/// the loop ends. Straight-alpha RGBA, `size`×`size`.
// Only the Windows tray and the macOS menu bar draw it; the build script and
// the other systems compile this file too.
#[allow(dead_code)]
pub fn render_glyph(size: usize, color: [u8; 3]) -> Vec<u8> {
    let g = GlyphGeometry::for_size(size);
    let unit = 100.0 / size as f32;
    let left = Stroke::new(&LEFT_LOOP);
    let right = Stroke::new(&RIGHT_LOOP);
    let (sin, cos) = (TILT_SIN, TILT_COS);
    let half = g.stroke / 2.0;
    let mut out = vec![0u8; size * size * 4];
    for py in 0..size {
        for px in 0..size {
            let mut inside = 0usize;
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = (px as f32 + (sx as f32 + 0.5) / SS as f32) * unit;
                    let y = (py as f32 + (sy as f32 + 0.5) / SS as f32) * unit;
                    // Back into the design grid, then undo the tilt.
                    let (dx, dy) = ((x - 50.0) / GLYPH_SCALE, (y - 50.0) / GLYPH_SCALE);
                    let (ux, uy) = (50.0 + dx * cos - dy * sin, 50.0 + dx * sin + dy * cos);
                    let centre = (dx * dx + dy * dy).sqrt();
                    if centre <= g.drop
                        || centre >= g.gap && (left.within((ux, uy), half) || right.within((ux, uy), half))
                    {
                        inside += 1;
                    }
                }
            }
            if inside == 0 {
                continue;
            }
            let i = (py * size + px) * 4;
            out[i..i + 3].copy_from_slice(&color);
            out[i + 3] = ((inside as f32 / (SS * SS) as f32) * 255.0).round() as u8;
        }
    }
    out
}

/// The red of an unread badge.
const BADGE_RED: [u8; 3] = [0xE5, 0x39, 0x35];

/// Draws the unread dot in the top right corner of straight-alpha RGBA,
/// `size`×`size`: a red disc over what's there, its edge smoothed. Where an
/// icon can't show a number (a tray icon is 16 pixels at 100%), the dot says
/// that something's waiting.
// Only the Windows and Linux tray icons draw it.
#[allow(dead_code)]
pub fn draw_badge_dot(rgba: &mut [u8], size: usize) {
    let radius = size as f32 * 0.22;
    let edge = radius + size as f32 * 0.04;
    fill_disc(rgba, size, (size as f32 - edge, edge), radius);
}

/// A red disc filling a `size`×`size` icon: the badge on a Windows taskbar
/// button, which Windows draws over the button's corner.
#[allow(dead_code)]
pub fn badge_disc(size: usize) -> Vec<u8> {
    let mut rgba = vec![0u8; size * size * 4];
    fill_disc(&mut rgba, size, (size as f32 / 2.0, size as f32 / 2.0), size as f32 * 0.46);
    rgba
}

/// Paints a red disc at `centre` (pixels from the top left) over straight-alpha
/// RGBA, `size`×`size`.
fn fill_disc(rgba: &mut [u8], size: usize, centre: (f32, f32), radius: f32) {
    debug_assert_eq!(rgba.len(), size * size * 4);
    for py in 0..size {
        for px in 0..size {
            let (dx, dy) = (px as f32 + 0.5 - centre.0, py as f32 + 0.5 - centre.1);
            let cover = (radius + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
            if cover == 0.0 {
                continue;
            }
            let i = (py * size + px) * 4;
            let below = f32::from(rgba[i + 3]) / 255.0;
            let alpha = cover + below * (1.0 - cover);
            for (channel, red) in rgba[i..i + 3].iter_mut().zip(BADGE_RED) {
                let mixed = (f32::from(red) * cover + f32::from(*channel) * below * (1.0 - cover)) / alpha;
                *channel = mixed.round() as u8;
            }
            rgba[i + 3] = (alpha * 255.0).round() as u8;
        }
    }
}

/// The one-colour glyph as closed outlines in the 100×100 grid (y down),
/// tilted and scaled as [`render_glyph`] draws it, for vector uses: the
/// Linux symbolic icon and the app's own mark (`cargo xtask icons` writes
/// both). `large` picks the form drawn from [`KNOCKOUT_FROM`] device pixels
/// up. Every outline winds the same way, so a nonzero fill unites them.
#[allow(dead_code)]
pub fn glyph_outlines(large: bool) -> Vec<Vec<(f32, f32)>> {
    let g = GlyphGeometry::for_size(if large { KNOCKOUT_FROM } else { 16 });
    let half = g.stroke / 2.0;
    let mut outlines = Vec::new();
    for loop_points in [&LEFT_LOOP, &RIGHT_LOOP] {
        let mut outline = stroke_outline(&polyline(loop_points), half);
        if g.gap > 0.0 {
            outline = cut_circle(&outline, (50.0, 50.0), g.gap);
        }
        outlines.push(outline);
    }
    outlines.push(circle((50.0, 50.0), g.drop, 64));
    // Upright design grid → the tilted, scaled glyph.
    for outline in &mut outlines {
        for p in outline.iter_mut() {
            let (ux, uy) = (p.0 - 50.0, p.1 - 50.0);
            let (dx, dy) = (ux * TILT_COS + uy * TILT_SIN, -ux * TILT_SIN + uy * TILT_COS);
            *p = (50.0 + dx * GLYPH_SCALE, 50.0 + dy * GLYPH_SCALE);
        }
        if signed_area(outline) < 0.0 {
            outline.reverse();
        }
    }
    outlines
}

/// The outlines as SVG path data, scaled from the 100-unit grid to `grid`
/// units, with two decimals.
#[allow(dead_code)]
pub fn svg_path(outlines: &[Vec<(f32, f32)>], grid: f32) -> String {
    let scale = grid / 100.0;
    let mut d = String::new();
    for outline in outlines {
        for (i, p) in outline.iter().enumerate() {
            let command = if i == 0 { "M" } else { "L" };
            let x = number(p.0 * scale);
            let y = number(p.1 * scale);
            d.push_str(&format!("{command}{x} {y}"));
        }
        d.push('Z');
    }
    d
}

/// A coordinate with at most two decimals and no trailing zeros.
fn number(v: f32) -> String {
    let text = format!("{v:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".to_owned() } else { text.to_owned() }
}

/// The Linux symbolic icon (`desktop/packaging/linux/nectarlink-symbolic.svg`):
/// the fused glyph, since panels draw it at 16 to 24 px, as a fill that
/// panels recolor (GNOME by its #bebebe, KDE Plasma by `ColorScheme-Text`).
#[allow(dead_code)]
pub fn symbolic_svg() -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" viewBox=\"0 0 100 100\">\n\
         \x20 <style type=\"text/css\" id=\"current-color-scheme\">.ColorScheme-Text {{ color: #bebebe; }}</style>\n\
         \x20 <path class=\"ColorScheme-Text\" fill=\"currentColor\" d=\"{}\"/>\n\
         </svg>\n",
        svg_path(&glyph_outlines(false), 100.0)
    )
}

/// A stroke of half-width `half` along an open polyline, with round caps,
/// as one closed outline: out along one side, around the end, back along
/// the other side, around the start.
fn stroke_outline(points: &[(f32, f32)], half: f32) -> Vec<(f32, f32)> {
    const CAP_STEPS: usize = 12;
    let n = points.len();
    let normal = |a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt();
        (-dy / len, dx / len)
    };
    // Each point's normal: the average of its segments' (they turn slowly,
    // so the width stays within a fraction of a percent).
    let normals: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let a = normal(points[i.saturating_sub(1)], points[(i + 1).min(n - 1)]);
            if i == 0 || i == n - 1 {
                return a;
            }
            let (b, c) = (normal(points[i - 1], points[i]), normal(points[i], points[i + 1]));
            let (x, y) = (b.0 + c.0, b.1 + c.1);
            let len = (x * x + y * y).sqrt();
            (x / len, y / len)
        })
        .collect();
    let mut outline = Vec::with_capacity(n * 2 + CAP_STEPS * 2);
    outline.extend(points.iter().zip(&normals).map(|(p, m)| (p.0 + m.0 * half, p.1 + m.1 * half)));
    let cap = |outline: &mut Vec<(f32, f32)>, centre: (f32, f32), from: (f32, f32)| {
        let start = from.1.atan2(from.0);
        for step in 1..CAP_STEPS {
            // Half a turn, clockwise in a y-down grid from `from` to its opposite.
            let angle = start - std::f32::consts::PI * step as f32 / CAP_STEPS as f32;
            outline.push((centre.0 + angle.cos() * half, centre.1 + angle.sin() * half));
        }
    };
    cap(&mut outline, points[n - 1], normals[n - 1]);
    outline.extend(points.iter().zip(&normals).rev().map(|(p, m)| (p.0 - m.0 * half, p.1 - m.1 * half)));
    cap(&mut outline, points[0], (-normals[0].0, -normals[0].1));
    outline
}

/// `outline` with the disc of `radius` around `centre` taken out: each run
/// of points inside the disc becomes an arc along its edge. Holds for
/// outlines that cross the edge cleanly, as the loop ends do.
fn cut_circle(outline: &[(f32, f32)], centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    let inside = |p: (f32, f32)| ((p.0 - centre.0).powi(2) + (p.1 - centre.1).powi(2)).sqrt() < radius;
    let n = outline.len();
    let Some(start) = (0..n).find(|&i| !inside(outline[i])) else {
        return Vec::new();
    };
    // Where segment a→b crosses the circle.
    let crossing = |a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (fx, fy) = (a.0 - centre.0, a.1 - centre.1);
        let (qa, qb, qc) =
            (dx * dx + dy * dy, 2.0 * (fx * dx + fy * dy), fx * fx + fy * fy - radius * radius);
        let root = (qb * qb - 4.0 * qa * qc).max(0.0).sqrt();
        let t1 = (-qb - root) / (2.0 * qa);
        let t = if (0.0..=1.0).contains(&t1) { t1 } else { (-qb + root) / (2.0 * qa) };
        (a.0 + dx * t, a.1 + dy * t)
    };
    let mut out = Vec::with_capacity(n);
    let mut entered: Option<(f32, f32)> = None;
    for k in 0..n {
        let (a, b) = (outline[(start + k) % n], outline[(start + k + 1) % n]);
        match (inside(a), inside(b)) {
            (false, false) => out.push(a),
            (false, true) => {
                out.push(a);
                entered = Some(crossing(a, b));
            }
            (true, false) => {
                let exit = crossing(a, b);
                if let Some(entry) = entered.take() {
                    out.push(entry);
                    out.extend(arc_between(centre, radius, entry, exit));
                }
                out.push(exit);
            }
            (true, true) => {}
        }
    }
    out
}

/// Points along the shorter arc of the circle from `from` to `to`, both ends
/// left out, about every 6 degrees.
fn arc_between(centre: (f32, f32), radius: f32, from: (f32, f32), to: (f32, f32)) -> Vec<(f32, f32)> {
    use std::f32::consts::{PI, TAU};
    let a0 = (from.1 - centre.1).atan2(from.0 - centre.0);
    let mut sweep = (to.1 - centre.1).atan2(to.0 - centre.0) - a0;
    if sweep > PI {
        sweep -= TAU;
    } else if sweep < -PI {
        sweep += TAU;
    }
    let steps = (sweep.abs() / 6f32.to_radians()).ceil() as usize;
    (1..steps)
        .map(|i| {
            let a = a0 + sweep * i as f32 / steps as f32;
            (centre.0 + a.cos() * radius, centre.1 + a.sin() * radius)
        })
        .collect()
}

fn circle(centre: (f32, f32), radius: f32, steps: usize) -> Vec<(f32, f32)> {
    (0..steps)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / steps as f32;
            (centre.0 + a.cos() * radius, centre.1 + a.sin() * radius)
        })
        .collect()
}

/// Twice the signed area (positive: clockwise on a y-down screen).
fn signed_area(points: &[(f32, f32)]) -> f32 {
    let n = points.len();
    (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum()
}

/// The mark as a PNG at `size` (zlib-compressed RGBA): the `.exe` icon's
/// 256 px frame and the Linux packages' hicolor icons.
#[allow(dead_code)]
pub fn render_png(size: usize) -> Vec<u8> {
    encode_png(&render(size), size)
}

/// Straight-alpha RGBA rows as a PNG.
#[allow(dead_code)]
pub fn encode_png(rgba: &[u8], size: usize) -> Vec<u8> {
    let side = u32::try_from(size).expect("an icon size");
    let mut raw = Vec::with_capacity((size * 4 + 1) * size);
    for row in rgba.chunks_exact(size * 4) {
        // Filter type 0: the row as is.
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&side.to_be_bytes());
    ihdr.extend_from_slice(&side.to_be_bytes());
    // 8 bits per channel, RGBA, deflate, no filter variants, not interlaced.
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    for (kind, data) in [
        (b"IHDR", ihdr),
        (b"IDAT", miniz_oxide::deflate::compress_to_vec_zlib(&raw, 9)),
        (b"IEND", Vec::new()),
    ] {
        png.extend_from_slice(&u32::try_from(data.len()).expect("small").to_be_bytes());
        let start = png.len();
        png.extend_from_slice(kind);
        png.extend_from_slice(&data);
        let crc = crc32(&png[start..]);
        png.extend_from_slice(&crc.to_be_bytes());
    }
    png
}

/// CRC-32 (ISO 3309), as PNG chunks use.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// A loop's two Béziers as points close enough together to measure against.
fn polyline(loop_points: &[(f32, f32); 7]) -> Vec<(f32, f32)> {
    const STEPS: usize = 32;
    let mut points = Vec::with_capacity(STEPS * 2 + 1);
    for segment in [&loop_points[0..4], &loop_points[3..7]] {
        for step in 0..=STEPS {
            if step == 0 && !points.is_empty() {
                continue;
            }
            let t = step as f32 / STEPS as f32;
            let u = 1.0 - t;
            let (a, b, c, d) = (segment[0], segment[1], segment[2], segment[3]);
            let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            points.push((
                w[0] * a.0 + w[1] * b.0 + w[2] * c.0 + w[3] * d.0,
                w[0] * a.1 + w[1] * b.1 + w[2] * c.1 + w[3] * d.1,
            ));
        }
    }
    points
}

/// A loop as a polyline, with the box around its points. Most samples are
/// far from a loop, and the box rules them out without measuring every
/// segment. Drawing the icon at every size, as the app does at startup, took
/// about 375 ms that way and takes about 90 ms now.
struct Stroke {
    points: Vec<(f32, f32)>,
    min: (f32, f32),
    max: (f32, f32),
}

impl Stroke {
    fn new(loop_points: &[(f32, f32); 7]) -> Self {
        let points = polyline(loop_points);
        let mut min = (f32::INFINITY, f32::INFINITY);
        let mut max = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        for &(x, y) in &points {
            min = (min.0.min(x), min.1.min(y));
            max = (max.0.max(x), max.1.max(y));
        }
        Stroke { points, min, max }
    }

    /// Whether `p` is at most `half` from the loop. Every segment lies in the
    /// box, so a point more than `half` outside it is too far. The extra unit
    /// is far more than any rounding, so the answer is always the one
    /// measuring every segment gives.
    fn within(&self, p: (f32, f32), half: f32) -> bool {
        let margin = half + 1.0;
        if p.0 < self.min.0 - margin
            || p.0 > self.max.0 + margin
            || p.1 < self.min.1 - margin
            || p.1 > self.max.1 + margin
        {
            return false;
        }
        self.points.windows(2).any(|w| {
            // The same test for each segment's own box.
            let (a, b) = (w[0], w[1]);
            if p.0 < a.0.min(b.0) - margin
                || p.0 > a.0.max(b.0) + margin
                || p.1 < a.1.min(b.1) - margin
                || p.1 > a.1.max(b.1) + margin
            {
                return false;
            }
            dist_to_segment(p, a, b) <= half
        })
    }
}

fn dist_to_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0) };
    let (qx, qy) = (a.0 + t * dx, a.1 + t * dy);
    ((p.0 - qx).powi(2) + (p.1 - qy).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(img: &[u8], size: usize, x: usize, y: usize) -> [u8; 4] {
        let i = (y * size + x) * 4;
        [img[i], img[i + 1], img[i + 2], img[i + 3]]
    }

    #[test]
    fn the_unread_dot_is_red_in_the_top_right_and_leaves_the_rest() {
        let size = 32;
        let mut img = vec![0u8; size * size * 4];
        draw_badge_dot(&mut img, size);
        assert_eq!(pixel(&img, size, 25, 6), [0xE5, 0x39, 0x35, 255], "the dot's middle");
        assert_eq!(pixel(&img, size, 2, 2)[3], 0, "top left");
        assert_eq!(pixel(&img, size, 16, 28)[3], 0, "bottom");
    }

    #[test]
    fn the_taskbar_badge_is_a_red_disc_with_clear_corners() {
        let size = 16;
        let img = badge_disc(size);
        assert_eq!(pixel(&img, size, 8, 8), [0xE5, 0x39, 0x35, 255]);
        assert_eq!(pixel(&img, size, 0, 0)[3], 0);
        assert_eq!(pixel(&img, size, 15, 15)[3], 0);
    }

    #[test]
    fn the_unread_dot_covers_the_icon_under_it() {
        let size = 16;
        let mut img = render(size);
        let before = pixel(&img, size, 2, 8);
        draw_badge_dot(&mut img, size);
        assert_eq!(pixel(&img, size, 2, 8), before, "outside the dot");
        assert_eq!(pixel(&img, size, 12, 3), [0xE5, 0x39, 0x35, 255]);
    }

    #[test]
    fn corners_are_transparent_and_the_tile_is_opaque_inside() {
        let size = 64;
        let img = render(size);
        assert_eq!(img.len(), size * size * 4);
        assert_eq!(pixel(&img, size, 0, 0)[3], 0, "transparent corner");
        assert_eq!(pixel(&img, size, 32, 32)[3], 255, "the logo's middle");
        assert_eq!(pixel(&img, size, 32, 8)[3], 255, "the honeycomb tile");
    }

    #[test]
    fn the_logo_has_its_gradient_colours() {
        let size = 128;
        let img = render(size);
        // The cyan D on the left, the purple/orange D on the right.
        let cyan = (8..56).any(|x| {
            let p = pixel(&img, size, x, 64);
            p[2] > 0xC0 && p[0] < 0x80
        });
        let warm = (72..120).any(|x| {
            let p = pixel(&img, size, x, 80);
            p[0] > 0xC0 && p[2] < 0x80
        });
        assert!(cyan && warm);
    }

    #[test]
    fn the_glyph_is_one_colour_on_nothing() {
        for size in [16, 20, 24, 32] {
            let img = render_glyph(size, [255, 255, 255]);
            assert_eq!(pixel(&img, size, 0, 0)[3], 0, "corner at {size}");
            let c = size / 2;
            assert_eq!(pixel(&img, size, c, c), [255, 255, 255, 255], "drop at {size}");
            assert!(img.chunks(4).all(|p| p[3] == 0 || p[..3] == [255, 255, 255]));
            // Both loops: something drawn in the left and the right third.
            let drawn =
                |x0: usize, x1: usize| (0..size).any(|y| (x0..x1).any(|x| pixel(&img, size, x, y)[3] > 128));
            assert!(drawn(0, size / 3) && drawn(size * 2 / 3, size), "loops at {size}");
        }
    }

    #[test]
    fn the_tilt_constants_match_the_angle() {
        let (sin, cos) = (-TILT.to_radians()).sin_cos();
        assert!((sin - TILT_SIN).abs() < 1e-6 && (cos - TILT_COS).abs() < 1e-6);
    }

    /// Alpha of every pixel whose centre lies `from`..`to` design units from
    /// the middle (before the glyph scale).
    fn ring_alpha(img: &[u8], size: usize, from: f32, to: f32) -> Vec<u8> {
        let unit = 100.0 / size as f32;
        let mut alphas = Vec::new();
        for y in 0..size {
            for x in 0..size {
                let (dx, dy) = ((x as f32 + 0.5) * unit - 50.0, (y as f32 + 0.5) * unit - 50.0);
                let d = (dx * dx + dy * dy).sqrt() / GLYPH_SCALE;
                if (from..to).contains(&d) {
                    alphas.push(pixel(img, size, x, y)[3]);
                }
            }
        }
        alphas
    }

    #[test]
    fn the_glyph_masks_a_gap_around_the_drop_from_32_px() {
        // Small: no gap, so the loop ends touch the drop. At 16 px no pixel
        // centre falls in that thin ring, so the drawn check runs where it can.
        for size in [16, 20, 24] {
            assert_eq!(GlyphGeometry::for_size(size).gap, 0.0, "no gap at {size}");
            let img = render_glyph(size, [255, 255, 255]);
            let ring = ring_alpha(&img, size, 8.6, 10.4);
            assert!(size < 20 || !ring.is_empty(), "ring sampled at {size}");
            assert!(ring.is_empty() || ring.iter().any(|&a| a > 0), "fused at {size}");
        }
        // Large: nothing in the gap, and the drop and both loops are there.
        for size in [32, 48, 64, 128] {
            let img = render_glyph(size, [255, 255, 255]);
            let ring = ring_alpha(&img, size, KNOCKOUT_DROP + 1.0, KNOCKOUT_DROP + KNOCKOUT_GAP - 1.0);
            assert!(!ring.is_empty() && ring.iter().all(|&a| a == 0), "gap at {size}");
            let c = size / 2;
            assert_eq!(pixel(&img, size, c, c)[3], 255, "drop at {size}");
            let drawn =
                |x0: usize, x1: usize| (0..size).any(|y| (x0..x1).any(|x| pixel(&img, size, x, y)[3] > 128));
            assert!(drawn(0, size / 3) && drawn(size * 2 / 3, size), "loops at {size}");
        }
    }

    /// Whether `p` is inside `outline` (even-odd).
    fn contains(outline: &[(f32, f32)], p: (f32, f32)) -> bool {
        let mut inside = false;
        for i in 0..outline.len() {
            let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                inside = !inside;
            }
        }
        inside
    }

    #[test]
    fn the_outlines_cover_what_the_raster_glyph_fills() {
        for (large, size) in [(false, 24), (true, 64)] {
            let outlines = glyph_outlines(large);
            assert_eq!(outlines.len(), 3, "two loops and the drop");
            assert!(outlines.iter().all(|o| signed_area(o) > 0.0), "one winding");
            let img = render_glyph(size, [255, 255, 255]);
            let unit = 100.0 / size as f32;
            for y in 0..size {
                for x in 0..size {
                    let p = ((x as f32 + 0.5) * unit, (y as f32 + 0.5) * unit);
                    let filled = outlines.iter().any(|o| contains(o, p));
                    let alpha = pixel(&img, size, x, y)[3];
                    // Edge pixels may go either way; solid ones must agree.
                    if alpha == 255 {
                        assert!(filled, "({x}, {y}) at {size}: raster ink, no outline");
                    } else if alpha == 0 {
                        assert!(!filled, "({x}, {y}) at {size}: outline, no raster ink");
                    }
                }
            }
        }
    }

    #[test]
    fn the_symbolic_icon_is_a_recolourable_fill() {
        let svg = symbolic_svg();
        assert!(svg.contains("ColorScheme-Text") && svg.contains("#bebebe") && svg.contains("currentColor"));
        assert!(!svg.contains("stroke"));
        assert_eq!(svg.matches('Z').count(), 3);
        // The checked-in copy (packages and the Linux tray use it) is current;
        // `cargo xtask icons` rewrites it.
        let checked_in = include_str!("../../packaging/linux/nectarlink-symbolic.svg");
        assert_eq!(checked_in.replace("\r\n", "\n"), svg, "run `cargo xtask icons`");
    }

    #[test]
    fn the_png_holds_the_rendered_pixels() {
        let size = 48;
        let png = render_png(size);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 48);
        // Every chunk's CRC checks out, and the image data inflates to the rows.
        let mut at = 8;
        let mut data = Vec::new();
        while at < png.len() {
            let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            let body = &png[at + 4..at + 8 + len];
            let crc = u32::from_be_bytes(png[at + 8 + len..at + 12 + len].try_into().unwrap());
            assert_eq!(crc32(body), crc);
            if &body[..4] == b"IDAT" {
                data.extend_from_slice(&body[4..]);
            }
            at += 12 + len;
        }
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&data).unwrap();
        let rgba = render(size);
        assert_eq!(raw.len(), (size * 4 + 1) * size);
        for (row, pixels) in raw.chunks(size * 4 + 1).zip(rgba.chunks(size * 4)) {
            assert_eq!(row[0], 0);
            assert_eq!(&row[1..], pixels);
        }
    }

    #[test]
    fn renders_every_tray_size() {
        for size in [16, 20, 24, 32, 48, 64, 256] {
            let img = render(size);
            assert!(img.chunks(4).any(|p| p[3] == 255), "{size}px has an opaque tile");
        }
    }
}
