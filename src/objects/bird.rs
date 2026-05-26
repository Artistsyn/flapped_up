use quartz::*;
use crate::constants::*;
use crate::images;

/// Returns the bird GameObject.
///
/// The bird is placed at its fixed horizontal position (BIRD_X) and
/// vertically centred. Engine gravity is set so the physics loop
/// accumulates gravity automatically each frame.
pub fn create() -> GameObject {
    let start_y = VH / 2.0 - BIRD_H / 2.0;

    GameObject::build("bird")
        .position(BIRD_X, start_y)
        .size(BIRD_W, BIRD_H)
        .tag("bird")
        .gravity(GRAVITY)
        .resistance(BIRD_RESISTANCE.0, BIRD_RESISTANCE.1)
        .layer(LAYER_BIRD)
        .image(images::bird_image())
        .finish()
}
