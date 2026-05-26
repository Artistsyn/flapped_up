use quartz::*;
use crate::constants::*;
use crate::images;

/// Returns the shield pickup pool objects for scene registration.
/// Creates PICKUP_POOL objects named "pickup_{i}", all invisible and off-screen.
pub fn objects(ctx: &mut Context) -> Vec<(String, GameObject)> {
    let mut result = Vec::new();
    let shield_img = images::shield_image();
    let sz = PICKUP_SIZE + 20.0;
    let img_arc = shield_img.image.clone();

    for i in 0..PICKUP_POOL {
        let name = format!("pickup_{i}");
        let mut obj = GameObject::new_rect(
            ctx,
            name.clone(),
            Some(Image {
                shape: ShapeType::Rectangle(0.0, (sz, sz), 0.0),
                image: img_arc.clone(),
                color: None,
            }),
            (sz, sz),
            (-sz * 2.0, -sz * 2.0),
            vec!["pickup".into()],
            (0.0, 0.0),
            (1.0, 1.0),
            0.0,
        );
        obj.visible = false;
        obj.layer = LAYER_PICKUP;
        result.push((name, obj));
    }

    result
}

/// Returns the storm wind-line objects for scene registration.
/// Creates 6 wind lines named "wind_{i}", all invisible at start.
pub fn wind_line_objects(ctx: &mut Context) -> Vec<(String, GameObject)> {
    let mut result = Vec::new();
    let line_img = images::wind_line_image(800, 8);
    let img_arc = line_img.image.clone();

    for i in 0..6usize {
        let name = format!("wind_{i}");
        let mut obj = GameObject::new_rect(
            ctx,
            name.clone(),
            Some(Image {
                shape: ShapeType::Rectangle(0.0, (800.0, 8.0), 0.0),
                image: img_arc.clone(),
                color: None,
            }),
            (800.0, 8.0),
            (-2000.0, VH * 0.2 + i as f32 * VH * 0.12),
            vec!["wind_line".into()],
            (0.0, 0.0),
            (1.0, 1.0),
            0.0,
        );
        obj.visible = false;
        obj.layer = LAYER_BIRD;
        obj.ignore_zoom = true;
        result.push((name, obj));
    }

    result
}
