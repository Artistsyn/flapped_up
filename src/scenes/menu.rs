use quartz::*;
use std::sync::Arc;
use crate::constants::*;
use crate::images;

pub fn build_menu_scene(ctx: &mut Context) -> Scene {
    // ── Background ─────────────────────────────────────────────────────────
    let mut bg = GameObject::new_rect(
        ctx,
        "menu_bg".into(),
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

    // ── Title text object (drawable set in on_enter) ───────────────────────
    let title = GameObject::build("menu_title")
        .position(VW / 2.0 - 1200.0, VH / 2.0 - 440.0)
        .size(2400.0, 220.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();

    // ── Subtitle ───────────────────────────────────────────────────────────
    let sub = GameObject::build("menu_sub")
        .position(VW / 2.0 - 1200.0, VH / 2.0 - 190.0)
        .size(2400.0, 110.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();

    // ── Controls hint ──────────────────────────────────────────────────────
    let hint = GameObject::build("menu_hint")
        .position(VW / 2.0 - 1400.0, VH / 2.0 - 50.0)
        .size(2800.0, 90.0)
        .layer(LAYER_HUD)
        .ignore_zoom()
        .finish();

    // ── Start button panel ─────────────────────────────────────────────────
    let mut btn = GameObject::new_rect(
        ctx,
        "menu_btn".into(),
        Some(images::button_image(700, 160)),
        (700.0, 160.0),
        (VW / 2.0 - 350.0, VH / 2.0 + 100.0),
        vec![],
        (0.0, 0.0),
        (1.0, 1.0),
        0.0,
    );
    btn.layer = LAYER_HUD;
    btn.ignore_zoom = true;

    let btn_label = GameObject::build("menu_btn_label")
        .position(VW / 2.0 - 350.0, VH / 2.0 + 120.0)
        .size(700.0, 140.0)
        .layer(LAYER_HUD + 1)
        .ignore_zoom()
        .finish();

    Scene::new("menu")
        .with_object("menu_bg",        bg)
        .with_object("menu_title",     title)
        .with_object("menu_sub",       sub)
        .with_object("menu_hint",      hint)
        .with_object("menu_btn",       btn)
        .with_object("menu_btn_label", btn_label)
        .on_enter(|canvas| {
            let font = Arc::new(Font::from_bytes(include_bytes!("../../assets/font.ttf")).expect("font"));

            let t = canvas.make_text("FLAPPED UP".into(), 130.0, Color(255, 242, 50, 255), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("menu_title"), t));

            let t = canvas.make_text("Tap SPACE or CLICK to flap".into(), 70.0, Color(255, 255, 255, 229), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("menu_sub"), t));

            let t = canvas.make_text("Double-tap for DASH  ·  Collect coins for bonus score  ·  Shields protect you".into(), 52.0, Color(178, 229, 255, 216), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("menu_hint"), t));

            let t = canvas.make_text("PLAY".into(), 110.0, Color(255, 255, 255, 255), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("menu_btn_label"), t));

            canvas.register_custom_event("menu_goto_game".into(), |c| c.load_scene("game"));
        })
        .with_event(
            GameEvent::KeyPress {
                key: Key::Named(NamedKey::Space),
                action: Action::Custom { name: "menu_goto_game".into() },
                target: Target::name("menu_btn"),
                modifiers: None,
            },
            Target::name("menu_btn"),
        )
        .with_event(
            GameEvent::MousePress {
                action: Action::Custom { name: "menu_goto_game".into() },
                target: Target::name("menu_btn"),
                button: Some(MouseButton::Left),
            },
            Target::name("menu_btn"),
        )
}
