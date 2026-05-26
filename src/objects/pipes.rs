use quartz::*;
use crate::constants::*;
use crate::images;

/// Returns the pipe pool objects for scene registration.
///
/// Creates PIPE_POOL × 4 objects:
///   - "pipe_body_top_{i}"  — body of the top pipe
///   - "pipe_cap_top_{i}"   — collar cap at the bottom edge of the top pipe
///   - "pipe_body_bot_{i}"  — body of the bottom pipe
///   - "pipe_cap_bot_{i}"   — collar cap at the top edge of the bottom pipe
///
/// All objects start invisible and off-screen.
pub fn objects(ctx: &mut Context) -> Vec<(String, GameObject)> {
    let mut result = Vec::new();

    let body_img = images::pipe_body_image();
    let cap_img  = images::pipe_cap_image();

    let body_arc = body_img.image.clone();
    let cap_arc  = cap_img.image.clone();
    let cap_w    = PIPE_W + 2.0 * PIPE_CAP_EXTRA_W;

    for i in 0..PIPE_POOL {
        let top_body_name  = format!("pipe_body_top_{i}");
        let top_cap_name   = format!("pipe_cap_top_{i}");
        let bot_body_name  = format!("pipe_body_bot_{i}");
        let bot_cap_name   = format!("pipe_cap_bot_{i}");

        // ── top pipe body ──────────────────────────────────────────────────
        let mut top_body = GameObject::new_rect(
            ctx,
            top_body_name.clone(),
            Some(Image {
                shape: ShapeType::Rectangle(0.0, (PIPE_W, VH), 0.0),
                image: body_arc.clone(),
                color: None,
            }),
            (PIPE_W, VH),
            (-PIPE_W, -VH),
            vec!["pipe".into(), "pipe_top".into()],
            (0.0, 0.0),
            (1.0, 1.0),
            0.0,
        );
        top_body.visible = false;
        top_body.layer = LAYER_PIPES;
        result.push((top_body_name, top_body));

        // ── top pipe cap ───────────────────────────────────────────────────
        let mut top_cap = GameObject::new_rect(
            ctx,
            top_cap_name.clone(),
            Some(Image {
                shape: ShapeType::Rectangle(0.0, (cap_w, PIPE_CAP_H), 0.0),
                image: cap_arc.clone(),
                color: None,
            }),
            (cap_w, PIPE_CAP_H),
            (-cap_w, -VH),
            vec!["pipe".into(), "pipe_top".into()],
            (0.0, 0.0),
            (1.0, 1.0),
            0.0,
        );
        top_cap.visible = false;
        top_cap.layer = LAYER_PIPES;
        result.push((top_cap_name, top_cap));

        // ── bottom pipe body ───────────────────────────────────────────────
        let mut bot_body = GameObject::new_rect(
            ctx,
            bot_body_name.clone(),
            Some(Image {
                shape: ShapeType::Rectangle(0.0, (PIPE_W, VH), 0.0),
                image: body_arc.clone(),
                color: None,
            }),
            (PIPE_W, VH),
            (-PIPE_W, VH * 2.0),
            vec!["pipe".into(), "pipe_bot".into()],
            (0.0, 0.0),
            (1.0, 1.0),
            0.0,
        );
        bot_body.visible = false;
        bot_body.layer = LAYER_PIPES;
        result.push((bot_body_name, bot_body));

        // ── bottom pipe cap ────────────────────────────────────────────────
        let mut bot_cap = GameObject::new_rect(
            ctx,
            bot_cap_name.clone(),
            Some(Image {
                shape: ShapeType::Rectangle(0.0, (cap_w, PIPE_CAP_H), 0.0),
                image: cap_arc.clone(),
                color: None,
            }),
            (cap_w, PIPE_CAP_H),
            (-cap_w, VH * 2.0),
            vec!["pipe".into(), "pipe_bot".into()],
            (0.0, 0.0),
            (1.0, 1.0),
            0.0,
        );
        bot_cap.visible = false;
        bot_cap.layer = LAYER_PIPES;
        result.push((bot_cap_name, bot_cap));
    }

    result
}
