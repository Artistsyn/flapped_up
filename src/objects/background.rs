use quartz::*;
use crate::constants::*;
use crate::images;

/// Returns the sky background and cloud objects for scene registration.
pub fn objects(ctx: &mut Context) -> Vec<(String, GameObject)> {
    let mut result = Vec::new();

    // ── Sky background ─────────────────────────────────────────────────────
    let mut sky = GameObject::new_rect(
        ctx,
        "background".into(),
        Some(images::sky_image()),
        (VW, VH),
        (0.0, 0.0),
        vec!["bg".into()],
        (0.0, 0.0),
        (1.0, 1.0),
        0.0,
    );
    sky.layer = LAYER_BG;
    sky.ignore_zoom = true;
    result.push(("background".into(), sky));

    // ── Clouds ─────────────────────────────────────────────────────────────
    let cloud_defs: &[(f32, f32, u32, u32)] = &[
        (400.0,  180.0, 600, 200),
        (1100.0, 120.0, 480, 160),
        (2000.0, 240.0, 700, 220),
        (2800.0, 100.0, 520, 170),
        (3400.0, 200.0, 580, 190),
    ];

    for (idx, &(x, y, w, h)) in cloud_defs.iter().enumerate() {
        let name = format!("cloud_{idx}");
        let img = images::cloud_image(w, h);
        let mut obj = GameObject::new_rect(
            ctx,
            name.clone(),
            Some(img),
            (w as f32, h as f32),
            (x, y),
            vec!["cloud".into()],
            (0.0, 0.0),
            (1.0, 1.0),
            0.0,
        );
        obj.layer = LAYER_BG;
        obj.ignore_zoom = true;
        result.push((name, obj));
    }

    result
}
