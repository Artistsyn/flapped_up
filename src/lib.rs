use quartz::*;
use ramp::prism;

mod constants;
mod images;
mod state;
mod objects;
mod scenes;

use state::new_state;
use scenes::menu::build_menu_scene;
use scenes::game::build_game_scene;
use scenes::gameover::build_gameover_scene;

pub struct App;

impl App {
    fn new(ctx: &mut Context) -> impl Drawable {
        let mut canvas = Canvas::new(ctx, CanvasMode::Landscape);
        // Single shared state for game + gameover scenes
        let shared = new_state();
        canvas.add_scene(build_menu_scene(ctx));
        canvas.add_scene(build_game_scene(ctx, std::sync::Arc::clone(&shared)));
        canvas.add_scene(build_gameover_scene(ctx, std::sync::Arc::clone(&shared)));
        canvas.load_scene("menu");
        canvas
    }
}

ramp::run! { []; |ctx: &mut Context| { App::new(ctx) } }
