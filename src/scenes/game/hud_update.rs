use quartz::*;
use std::sync::Arc;
use crate::state::GameState;
use crate::constants::GRAVITY;
/// Update the per-frame HUD elements that change over time:
/// - Dash status label (cooldown countdown vs "READY")
/// - Storm warning flash
///
/// Called once per tick from `build_scene.rs` on_update.
/// Score / hi-score labels are updated in `build_scene.rs` directly when a
/// score event occurs (to avoid rebuilding text every frame).
pub fn tick(c: &mut Canvas, s: &mut GameState) {
    let font = Arc::new(Font::from_bytes(include_bytes!("../../../assets/font.ttf")).expect("font"));

    // ── Dash label ────────────────────────────────────────────────────────
    let dash_text = if s.dash_active {
        "DASHING!".to_string()
    } else if s.dash_cooldown > 0.0 {
        format!("DASH {:.1}s", s.dash_cooldown)
    } else {
        "DASH READY".to_string()
    };

    let dash_color = if s.dash_active {
        Color(100, 229, 255, 255)
    } else if s.dash_cooldown > 0.0 {
        Color(180, 180, 180, 180)
    } else {
        Color(100, 229, 255, 229)
    };

    let t = c.make_text(dash_text, 55.0, dash_color, Align::Left, Arc::clone(&font));
    c.run(Action::set_text(Target::name("hud_dash"), t));

    // ── Storm warning (flash the label) ──────────────────────────────────
    if s.storm_active {
        // Flash hud label by toggling every 15 frames (0.25s at 60fps)
        if (s.ticks / 15) % 2 == 0 {
            c.run(Action::Show { target: Target::name("hud_storm") });
        } else {
            c.run(Action::Hide { target: Target::name("hud_storm") });
        }
        // Pulse the full-screen overlay: visible 5/6 of the time for a
        // subtle flickering thunderstorm atmosphere.
        if (s.ticks / 5) % 6 != 0 {
            c.run(Action::Show { target: Target::name("storm_overlay") });
        } else {
            c.run(Action::Hide { target: Target::name("storm_overlay") });
        }
    }

    // ── Bullet hell warning (flash the label) ────────────────────────────
    if s.bullet_phase {
        if (s.ticks / 10) % 2 == 0 {
            c.run(Action::Show { target: Target::name("hud_bullet") });
        } else {
            c.run(Action::Hide { target: Target::name("hud_bullet") });
        }
    }

    // ── Shield tint flash ─────────────────────────────────────────────────
    // (shield_flash_ticks is decremented in build_scene; just drive the tint here)
    if s.has_shield {
        c.run(Action::Show { target: Target::name("hud_shield") });
    }
}
