use image::{Rgba, RgbaImage};
use quartz::*;
use crate::constants::*;

// ── Low-level drawing helpers ─────────────────────────────────────────────────

fn fill_circle(img: &mut RgbaImage, cx: i32, cy: i32, r: i32, color: Rgba<u8>) {
    let (w, h) = (img.width() as i32, img.height() as i32);
    for py in (cy - r).max(0)..(cy + r + 1).min(h) {
        for px in (cx - r).max(0)..(cx + r + 1).min(w) {
            let dx = px - cx;
            let dy = py - cy;
            if dx * dx + dy * dy <= r * r {
                img.put_pixel(px as u32, py as u32, color);
            }
        }
    }
}

fn fill_rect(img: &mut RgbaImage, x: u32, y: u32, w: u32, h: u32, color: Rgba<u8>) {
    let iw = img.width();
    let ih = img.height();
    for py in y..(y + h).min(ih) {
        for px in x..(x + w).min(iw) {
            img.put_pixel(px, py, color);
        }
    }
}

fn blend_pixel(img: &mut RgbaImage, px: u32, py: u32, color: Rgba<u8>) {
    if px >= img.width() || py >= img.height() { return; }
    let base = *img.get_pixel(px, py);
    let a = color[3] as f32 / 255.0;
    let r = (base[0] as f32 * (1.0 - a) + color[0] as f32 * a) as u8;
    let g = (base[1] as f32 * (1.0 - a) + color[1] as f32 * a) as u8;
    let b = (base[2] as f32 * (1.0 - a) + color[2] as f32 * a) as u8;
    img.put_pixel(px, py, Rgba([r, g, b, 255]));
}

fn blend_circle(img: &mut RgbaImage, cx: i32, cy: i32, r: i32, color: Rgba<u8>) {
    let (w, h) = (img.width() as i32, img.height() as i32);
    for py in (cy - r).max(0)..(cy + r + 1).min(h) {
        for px in (cx - r).max(0)..(cx + r + 1).min(w) {
            let dx = px - cx;
            let dy = py - cy;
            if dx * dx + dy * dy <= r * r {
                blend_pixel(img, px as u32, py as u32, color);
            }
        }
    }
}

// ── Bird image ────────────────────────────────────────────────────────────────

/// Creates the bird sprite: round body, white eye, orange beak, wing accent.
/// Output: BIRD_W × BIRD_H RGBA image.
pub fn bird_image() -> Image {
    let w = BIRD_W as u32;
    let h = BIRD_H as u32;
    let mut img = RgbaImage::new(w, h);

    let cx = (w / 2) as i32;
    let cy = (h / 2) as i32;
    let r  = (h as i32 / 2) - 2;

    // Body shadow (dark outline)
    fill_circle(&mut img, cx, cy, r, Rgba([40, 20, 0, 255]));
    // Main body (warm golden yellow)
    fill_circle(&mut img, cx, cy, r - 3, Rgba([255, 195, 10, 255]));
    // Belly highlight (lighter patch lower-left)
    blend_circle(&mut img, cx - 8, cy + 6, r / 2, Rgba([255, 230, 100, 120]));
    // Top highlight (sheen)
    blend_circle(&mut img, cx - 4, cy - 10, r / 3, Rgba([255, 255, 200, 90]));

    // Wing (darker orange-brown, on the left/back side)
    blend_circle(&mut img, cx - 18, cy + 4, 18, Rgba([200, 130, 0, 200]));

    // Eye white
    fill_circle(&mut img, cx + 18, cy - 8, 13, Rgba([255, 255, 255, 255]));
    // Eye dark iris
    fill_circle(&mut img, cx + 22, cy - 8, 8,  Rgba([30, 30, 30, 255]));
    // Eye pupil highlight
    fill_circle(&mut img, cx + 24, cy - 12, 3, Rgba([255, 255, 255, 200]));

    // Beak (orange wedge pointing right)
    let beak_base_y = cy - 2;
    for dy in -5i32..=5 {
        let length = 18 - dy.abs() * 2;
        for dx in 0..length {
            let bx = cx + r - 3 + dx;
            let by = beak_base_y + dy;
            if bx >= 0 && by >= 0 && (bx as u32) < w && (by as u32) < h {
                img.put_pixel(bx as u32, by as u32, Rgba([255, 110, 0, 255]));
            }
        }
    }

    Image {
        shape: ShapeType::Rectangle(0.0, (w as f32, h as f32), 0.0),
        image: img.into(),
        color: None,
    }
}

/// Same bird image but tinted blue-white for the dash invincibility state.
pub fn bird_dash_image() -> Image {
    let base = bird_image();
    Image {
        shape: base.shape,
        image: base.image,
        color: Some(Color(153, 230, 255, 255)),
    }
}

// ── Pipe images ───────────────────────────────────────────────────────────────

/// Creates the body texture for a pipe segment.
/// Width: PIPE_W. Height: a tall tile (512px) — engine scales to actual height.
pub fn pipe_body_image() -> Image {
    let w = PIPE_W as u32;
    let h = 512u32;
    let mut img = RgbaImage::new(w, h);

    // Base dark green fill
    fill_rect(&mut img, 0, 0, w, h, Rgba([34, 139, 34, 255]));

    // Left edge highlight (light strip)
    fill_rect(&mut img, 0, 0, 18, h, Rgba([80, 200, 80, 255]));
    // Second strip (softer)
    fill_rect(&mut img, 18, 0, 10, h, Rgba([55, 165, 55, 255]));
    // Right edge shadow
    fill_rect(&mut img, w - 18, 0, 18, h, Rgba([15, 80, 15, 255]));

    Image {
        shape: ShapeType::Rectangle(0.0, (w as f32, h as f32), 0.0),
        image: img.into(),
        color: None,
    }
}

/// Creates the cap texture for the open end of a pipe.
/// Width: PIPE_W + 2*PIPE_CAP_EXTRA_W. Height: PIPE_CAP_H.
pub fn pipe_cap_image() -> Image {
    let w = (PIPE_W + 2.0 * PIPE_CAP_EXTRA_W) as u32;
    let h = PIPE_CAP_H as u32;
    let mut img = RgbaImage::new(w, h);

    // Cap fill
    fill_rect(&mut img, 0, 0, w, h, Rgba([40, 160, 40, 255]));
    // Top highlight
    fill_rect(&mut img, 0, 0, w, 8, Rgba([90, 210, 90, 255]));
    // Left highlight
    fill_rect(&mut img, 0, 0, 22, h, Rgba([90, 210, 90, 255]));
    // Right shadow
    fill_rect(&mut img, w - 22, 0, 22, h, Rgba([15, 80, 15, 255]));
    // Bottom shadow
    fill_rect(&mut img, 0, h - 8, w, 8, Rgba([15, 80, 15, 255]));

    Image {
        shape: ShapeType::Rectangle(0.0, (w as f32, h as f32), 0.0),
        image: img.into(),
        color: None,
    }
}

// ── Background ────────────────────────────────────────────────────────────────

/// Sky gradient: bright blue at top fading to pale horizon at ~70%, then
/// a thin golden ground strip at the very bottom.
pub fn sky_image() -> Image {
    // Use a small tile that gets stretched — 64×256 is enough for a smooth gradient.
    let w = 64u32;
    let h = 256u32;
    let mut img = RgbaImage::new(w, h);

    for py in 0..h {
        let t = py as f32 / h as f32; // 0 = top, 1 = bottom
        let (r, g, b) = if t < 0.70 {
            // Sky: deep blue (top) → light cyan-blue (horizon)
            let u = t / 0.70;
            (
                (40.0 + u * 120.0) as u8,
                (120.0 + u * 100.0) as u8,
                (200.0 + u * 40.0) as u8,
            )
        } else if t < 0.85 {
            // Horizon haze: warm golden
            let u = (t - 0.70) / 0.15;
            (
                (160.0 + u * 60.0) as u8,
                (200.0 - u * 20.0) as u8,
                (240.0 - u * 120.0) as u8,
            )
        } else {
            // Ground strip: earthy green-brown
            let u = (t - 0.85) / 0.15;
            (
                (80.0 + u * 20.0) as u8,
                (140.0 - u * 60.0) as u8,
                (60.0 - u * 40.0) as u8,
            )
        };
        for px in 0..w {
            img.put_pixel(px, py, Rgba([r, g, b, 255]));
        }
    }

    Image {
        shape: ShapeType::Rectangle(0.0, (w as f32, h as f32), 0.0),
        image: img.into(),
        color: None,
    }
}

// ── Cloud decorations ─────────────────────────────────────────────────────────

/// A single fluffy cloud: a cluster of overlapping ellipses, white with soft edges.
pub fn cloud_image(w: u32, h: u32) -> Image {
    let mut img = RgbaImage::new(w, h);
    let cx = (w / 2) as i32;
    let cy = (h / 2) as i32;

    // Shadow pass (slightly grey, offset down-right)
    blend_circle(&mut img, cx + 6, cy + 4, (h as i32 / 2) - 2, Rgba([180, 190, 200, 120]));
    blend_circle(&mut img, cx + w as i32 / 4 + 6, cy + 6, h as i32 / 3, Rgba([180, 190, 200, 120]));
    blend_circle(&mut img, cx - w as i32 / 4 + 6, cy + 4, h as i32 / 3, Rgba([180, 190, 200, 100]));

    // White cloud body
    blend_circle(&mut img, cx,                    cy,     (h as i32 / 2) - 2, Rgba([255, 255, 255, 230]));
    blend_circle(&mut img, cx + w as i32 / 4,     cy + 4, h as i32 / 3,       Rgba([255, 255, 255, 220]));
    blend_circle(&mut img, cx - w as i32 / 4,     cy + 2, h as i32 / 3,       Rgba([255, 255, 255, 210]));
    blend_circle(&mut img, cx + w as i32 / 8,     cy - 6, h as i32 / 3,       Rgba([255, 255, 255, 200]));

    Image {
        shape: ShapeType::Rectangle(0.0, (w as f32, h as f32), 0.0),
        image: img.into(),
        color: None,
    }
}

// ── Shield pickup image ───────────────────────────────────────────────────────

/// Golden shield orb with a glow ring.
pub fn shield_image() -> Image {
    let sz = PICKUP_SIZE as u32 + 20; // extra for glow
    let mut img = RgbaImage::new(sz, sz);
    let cx = (sz / 2) as i32;
    let cy = (sz / 2) as i32;
    let r  = (PICKUP_SIZE as i32) / 2;

    // Outer glow
    blend_circle(&mut img, cx, cy, r + 8, Rgba([255, 215, 0, 60]));
    blend_circle(&mut img, cx, cy, r + 4, Rgba([255, 215, 0, 100]));

    // Main orb body (gold gradient approximation)
    fill_circle(&mut img, cx, cy, r, Rgba([200, 140, 0, 255]));
    blend_circle(&mut img, cx, cy, r - 3, Rgba([255, 200, 0, 255]));
    // Highlight
    blend_circle(&mut img, cx - 7, cy - 10, r / 3, Rgba([255, 240, 150, 180]));

    // Inner shield icon: a small white "S" chevron
    blend_circle(&mut img, cx, cy, r / 3, Rgba([255, 255, 255, 180]));

    Image {
        shape: ShapeType::Rectangle(0.0, (sz as f32, sz as f32), 0.0),
        image: img.into(),
        color: None,
    }
}

// ── Storm wind-line image ─────────────────────────────────────────────────────

/// A thin translucent horizontal streak used to animate storm turbulence.
pub fn wind_line_image(w: u32, thickness: u32) -> Image {
    let mut img = RgbaImage::new(w, thickness);
    for py in 0..thickness {
        for px in 0..w {
            let t = px as f32 / w as f32;
            let alpha = (120.0 * (1.0 - (t * 2.0 - 1.0).abs())).min(255.0) as u8;
            img.put_pixel(px, py, Rgba([200, 220, 255, alpha]));
        }
    }
    Image {
        shape: ShapeType::Rectangle(0.0, (w as f32, thickness as f32), 0.0),
        image: img.into(),
        color: None,
    }
}

// ── HUD panel image ───────────────────────────────────────────────────────────

/// Semi-transparent dark panel for the score HUD area.
pub fn hud_panel_image(w: u32, h: u32) -> Image {
    let mut img = RgbaImage::new(w, h);
    // Dark rounded panel
    let r = (h / 4) as i32;
    fill_rect(&mut img, r as u32, 0, w - 2 * r as u32, h, Rgba([0, 0, 0, 140]));
    fill_rect(&mut img, 0, r as u32, w, h - 2 * r as u32, Rgba([0, 0, 0, 140]));
    for (corner_x, corner_y) in [(r, r), (w as i32 - r, r), (r, h as i32 - r), (w as i32 - r, h as i32 - r)] {
        blend_circle(&mut img, corner_x, corner_y, r, Rgba([0, 0, 0, 140]));
    }
    Image {
        shape: ShapeType::Rectangle(0.0, (w as f32, h as f32), 0.0),
        image: img.into(),
        color: None,
    }
}

// ── Menu title image ──────────────────────────────────────────────────────────

/// Bold title banner: dark gradient background.
pub fn title_panel_image() -> Image {
    let w = 1400u32;
    let h = 260u32;
    let mut img = RgbaImage::new(w, h);

    for py in 0..h {
        let t = py as f32 / h as f32;
        let alpha = (200.0 * (1.0 - (t * 2.0 - 1.0).powi(2))) as u8;
        for px in 0..w {
            img.put_pixel(px, py, Rgba([0, 20, 60, alpha]));
        }
    }
    Image {
        shape: ShapeType::Rectangle(0.0, (w as f32, h as f32), 0.0),
        image: img.into(),
        color: None,
    }
}

/// Simple start button: rounded dark rectangle.
pub fn button_image(w: u32, h: u32) -> Image {
    let mut img = RgbaImage::new(w, h);
    fill_rect(&mut img, 0, 0, w, h, Rgba([20, 80, 160, 220]));
    // highlight top edge
    fill_rect(&mut img, 0, 0, w, 6, Rgba([80, 160, 255, 200]));
    // shadow bottom
    fill_rect(&mut img, 0, h - 6, w, 6, Rgba([5, 30, 80, 200]));
    Image {
        shape: ShapeType::Rectangle(0.0, (w as f32, h as f32), 0.0),
        image: img.into(),
        color: None,
    }
}

// ── Bullet image ──────────────────────────────────────────────────────────────

/// Fiery projectile: orange-red glow with bright yellow core.
pub fn bullet_image(size: u32) -> Image {
    let mut img = RgbaImage::new(size, size);
    let c = (size / 2) as i32;
    let r = (size / 2) as i32 - 1;
    // Outer glow (dark red)
    fill_circle(&mut img, c, c, r,       Rgba([200, 40, 10, 255]));
    // Bright orange body
    fill_circle(&mut img, c, c, r - 3,   Rgba([255, 100, 20, 255]));
    // Hot yellow core
    fill_circle(&mut img, c, c, r / 3,   Rgba([255, 230, 80, 255]));
    Image {
        shape: ShapeType::Rectangle(0.0, (size as f32, size as f32), 0.0),
        image: img.into(),
        color: None,
    }
}

// ── Storm overlay image ───────────────────────────────────────────────────────

/// Full-screen semi-transparent dark blue tint used during storm phases.
/// Uses a tiny 4×4 tile that the engine will stretch to VW×VH.
pub fn storm_overlay_image() -> Image {
    let mut img = RgbaImage::new(4, 4);
    for py in 0..4u32 {
        for px in 0..4u32 {
            img.put_pixel(px, py, Rgba([10, 20, 60, 90]));
        }
    }
    Image {
        shape: ShapeType::Rectangle(0.0, (4.0, 4.0), 0.0),
        image: img.into(),
        color: None,
    }
}
