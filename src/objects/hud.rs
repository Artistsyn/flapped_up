use quartz::*;
use crate::constants::*;
use crate::images;

/// Returns the HUD objects for scene registration.
/// Objects are plain transparent rects; text drawables are set in on_enter.
pub fn objects(ctx: &mut Context) -> Vec<(String, GameObject)> {
    let mut result = Vec::new();

    // ── Score label ────────────────────────────────────────────────────────
    let score_obj = GameObject::build("hud_score")
        .position(VW / 2.0 - 80.0, 40.0)
        .size(160.0, 160.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();
    result.push(("hud_score".into(), score_obj));

    // ── Hi-score label ─────────────────────────────────────────────────────
    let hi_obj = GameObject::build("hud_hi")
        .position(VW / 2.0 - 120.0, 220.0)
        .size(240.0, 70.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();
    result.push(("hud_hi".into(), hi_obj));

    // ── Shield indicator ───────────────────────────────────────────────────
    let mut shield_obj = GameObject::build("hud_shield")
        .position(60.0, 40.0)
        .size(100.0, 100.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();
    shield_obj.visible = false;
    result.push(("hud_shield".into(), shield_obj));

    // ── Storm warning label ─────────────────────────────────────────────────
    let mut storm_obj = GameObject::build("hud_storm")
        .position(VW / 2.0 - 200.0, VH - 140.0)
        .size(400.0, 100.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();
    storm_obj.visible = false;
    result.push(("hud_storm".into(), storm_obj));

    // ── Dash cooldown label ────────────────────────────────────────────────
    let dash_obj = GameObject::build("hud_dash")
        .position(60.0, 160.0)
        .size(400.0, 60.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();
    result.push(("hud_dash".into(), dash_obj));

    // ── Storm full-screen overlay ──────────────────────────────────────────
    // Dark blue tinted rect that covers the whole virtual canvas.
    // Shown and pulsed during storm phases to give a visual thunderstorm feel.
    let storm_img = images::storm_overlay_image();
    let mut storm_overlay = GameObject::new_rect(
        ctx,
        "storm_overlay".into(),
        Some(Image {
            shape: ShapeType::Rectangle(0.0, (VW, VH), 0.0),
            image: storm_img.image.clone(),
            color: None,
        }),
        (VW, VH),
        (0.0, 0.0),
        vec![],
        (0.0, 0.0),
        (1.0, 1.0),
        0.0,
    );
    storm_overlay.visible = false;
    storm_overlay.layer = LAYER_PIPES - 1; // render behind pipes but above bg
    storm_overlay.ignore_zoom = true;
    result.push(("storm_overlay".into(), storm_overlay));

    // ── Bullet hell warning label ──────────────────────────────────────────
    let mut bullet_obj = GameObject::build("hud_bullet")
        .position(VW / 2.0 - 400.0, VH - 280.0)
        .size(800.0, 110.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();
    bullet_obj.visible = false;
    result.push(("hud_bullet".into(), bullet_obj));

    result
}
