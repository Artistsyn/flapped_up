use quartz::*;
use std::sync::Arc;
use crate::constants::*;
use crate::images;
use crate::state::SharedState;

pub fn build_gameover_scene(ctx: &mut Context, state: SharedState) -> Scene {
    // ── Background ─────────────────────────────────────────────────────────
    let mut bg = GameObject::new_rect(
        ctx,
        "go_bg".into(),
        Some(images::sky_image()),
        (VW, VH),
        (0.0, 0.0),
        vec![],
        (0.0, 0.0),
        (1.0, 1.0),
        0.0,
    );
    bg.layer = LAYER_BG;
    bg.ignore_zoom = true;

    // ── Title text ─────────────────────────────────────────────────────────
    let title = GameObject::build("go_title")
        .position(VW / 2.0 - 700.0, VH / 2.0 - 380.0)
        .size(1400.0, 240.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();

    // ── Score readout ──────────────────────────────────────────────────────
    let score = GameObject::build("go_score")
        .position(VW / 2.0 - 500.0, VH / 2.0 - 100.0)
        .size(1000.0, 160.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();

    // ── Hi-score readout ───────────────────────────────────────────────────
    let hi = GameObject::build("go_hi")
        .position(VW / 2.0 - 500.0, VH / 2.0 + 80.0)
        .size(1000.0, 100.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();

    // ── Retry button panel ─────────────────────────────────────────────────
    let mut btn = GameObject::new_rect(
        ctx,
        "go_btn".into(),
        Some(images::button_image(700, 160)),
        (700.0, 160.0),
        (VW / 2.0 - 350.0, VH / 2.0 + 220.0),
        vec![],
        (0.0, 0.0),
        (1.0, 1.0),
        0.0,
    );
    btn.layer = LAYER_HUD;
    btn.ignore_zoom = true;

    let btn_label = GameObject::build("go_btn_label")
        .position(VW / 2.0 - 350.0, VH / 2.0 + 228.0)
        .size(700.0, 140.0)
        .layer(LAYER_HUD + 1)
        .ignore_zoom()
        .finish();

    Scene::new("gameover")
        .with_object("go_bg",        bg)
        .with_object("go_title",     title)
        .with_object("go_score",     score)
        .with_object("go_hi",        hi)
        .with_object("go_btn",       btn)
        .with_object("go_btn_label", btn_label)
        .on_enter(move |canvas| {
            let font = Arc::new(Font::from_bytes(include_bytes!("../../assets/font.ttf")).expect("font"));

            let t = canvas.make_text("GAME OVER".into(), 200.0, Color(255, 63, 38, 255), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("go_title"), t));

            let t = canvas.make_text("RETRY".into(), 110.0, Color(255, 255, 255, 255), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("go_btn_label"), t));

            // Pull score/hi from shared state
            let (score_val, hi_val) = {
                let s = state.lock().unwrap();
                (s.score, s.hi_score)
            };
            let t = canvas.make_text(format!("Score: {score_val}"), 130.0, Color(255, 255, 255, 255), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("go_score"), t));

            let t = canvas.make_text(format!("Best: {hi_val}"), 80.0, Color(255, 216, 76, 242), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("go_hi"), t));

            canvas.register_custom_event("go_retry".into(), |c| c.load_scene("game"));
            canvas.register_custom_event("go_menu".into(),  |c| c.load_scene("menu"));
        })
        .with_event(
            GameEvent::KeyPress {
                key: Key::Named(NamedKey::Space),
                action: Action::Custom { name: "go_retry".into() },
                target: Target::name("go_btn"),
                modifiers: None,
            },
            Target::name("go_btn"),
        )
        .with_event(
            GameEvent::MousePress {
                action: Action::Custom { name: "go_retry".into() },
                target: Target::name("go_btn"),
                button: Some(MouseButton::Left),
            },
            Target::name("go_btn"),
        )
        .with_event(
            GameEvent::KeyPress {
                key: Key::Named(NamedKey::Escape),
                action: Action::Custom { name: "go_menu".into() },
                target: Target::name("go_btn"),
                modifiers: None,
            },
            Target::name("go_btn"),
        )
}
