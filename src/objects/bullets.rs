use quartz::*;
use crate::constants::*;
use crate::images;

/// Returns the bullet pool objects for scene registration.
/// Creates BULLET_POOL objects named "bullet_{i}", all invisible and off-screen.
pub fn objects(ctx: &mut Context) -> Vec<(String, GameObject)> {
    let mut result = Vec::new();
    let sz = BULLET_SIZE as u32;
    let bullet_img = images::bullet_image(sz);
    let img_arc = bullet_img.image.clone();

    for i in 0..BULLET_POOL {
        let name = format!("bullet_{i}");
        let mut obj = GameObject::new_rect(
            ctx,
            name.clone(),
            Some(Image {
                shape: ShapeType::Rectangle(0.0, (BULLET_SIZE, BULLET_SIZE), 0.0),
                image: img_arc.clone(),
                color: None,
            }),
            (BULLET_SIZE, BULLET_SIZE),
            (-BULLET_SIZE * 4.0, -BULLET_SIZE * 4.0),
            vec!["bullet".into()],
            (0.0, 0.0),
            (1.0, 1.0),
            0.0,
        );
        obj.visible = false;
        obj.layer = LAYER_BULLET;
        result.push((name, obj));
    }

    result
}
