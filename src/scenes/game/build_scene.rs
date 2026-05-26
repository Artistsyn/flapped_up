use quartz::*;
use std::sync::{Arc, Mutex};

use crate::constants::*;
use crate::objects;
use crate::state::{GameState, SharedState};

use super::spawning;
use super::physics;
use super::collision;
use super::hud_update;

pub fn build_game_scene(ctx: &mut Context, state: SharedState) -> Scene {
    let mut scene = Scene::new("game");

    // â”€â”€ Register all scene objects via builder â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
    for (name, obj) in objects::background::objects(ctx) {
        scene = scene.with_object(name, obj);
    }
    scene = scene.with_object("bird", objects::bird::create());
    for (name, obj) in objects::pipes::objects(ctx) {
        scene = scene.with_object(name, obj);
    }
    for (name, obj) in objects::pickups::objects(ctx) {
        scene = scene.with_object(name, obj);
    }
    for (name, obj) in objects::pickups::wind_line_objects(ctx) {
        scene = scene.with_object(name, obj);
    }
    for (name, obj) in objects::bullets::objects(ctx) {
        scene = scene.with_object(name, obj);
    }
    for (name, obj) in objects::hud::objects(ctx) {
        scene = scene.with_object(name, obj);
    }
    // ── Pause overlay objects ─────────────────────────────────────────────
    {
        let overlay_img = tint_overlay(VW, VH, Color(0, 0, 20, 200));
        let mut overlay = GameObject::build("pause_overlay")
            .position(0.0, 0.0)
            .size(VW, VH)
            .image(overlay_img)
            .layer(LAYER_HUD + 1)
            .ignore_zoom()
            .finish();
        overlay.visible = false;
        scene = scene.with_object("pause_overlay", overlay);

        let mut pause_title = GameObject::build("pause_title")
            .position(VW / 2.0 - 300.0, VH / 2.0 - 160.0)
            .size(600.0, 220.0)
            .layer(LAYER_HUD + 2)
            .ignore_zoom()
            .finish();
        pause_title.visible = false;
        scene = scene.with_object("pause_title", pause_title);

        let mut pause_hint = GameObject::build("pause_hint")
            .position(VW / 2.0 - 600.0, VH / 2.0 + 100.0)
            .size(1200.0, 80.0)
            .layer(LAYER_HUD + 2)
            .ignore_zoom()
            .finish();
        pause_hint.visible = false;
        scene = scene.with_object("pause_hint", pause_hint);
    }
    // â”€â”€ on_enter: reset state, set initial HUD text, register on_update â”€â”€â”€
    let state_enter  = Arc::clone(&state);
    let state_update = Arc::clone(&state);

    scene
        .on_enter(move |canvas| {
            canvas.resume();
            canvas.run(Action::Hide { target: Target::name("pause_overlay") });
            canvas.run(Action::Hide { target: Target::name("pause_title") });
            canvas.run(Action::Hide { target: Target::name("pause_hint") });

            // Reset game state (preserve hi-score)
            {
                let mut s = state_enter.lock().unwrap();
                let hi = s.hi_score;
                *s = GameState::default();
                s.hi_score = hi;
            }

            // Reset bird position and momentum
            canvas.run(Action::set_position(Target::name("bird"), BIRD_X, VH / 2.0 - BIRD_H / 2.0));
            canvas.run(Action::SetMomentum { target: Target::name("bird"), value: (0.0, 0.0) });

            // Hide all pipe, pickup, and wind objects
            for i in 0..PIPE_POOL {
                canvas.run(Action::Hide { target: Target::name(&format!("pipe_body_top_{i}")) });
                canvas.run(Action::Hide { target: Target::name(&format!("pipe_cap_top_{i}"))  });
                canvas.run(Action::Hide { target: Target::name(&format!("pipe_body_bot_{i}")) });
                canvas.run(Action::Hide { target: Target::name(&format!("pipe_cap_bot_{i}"))  });
            }
            for i in 0..PICKUP_POOL {
                canvas.run(Action::Hide { target: Target::name(&format!("pickup_{i}")) });
            }
            for i in 0..6usize {
                canvas.run(Action::Hide { target: Target::name(&format!("wind_{i}")) });
            }
            for i in 0..BULLET_POOL {
                canvas.run(Action::Hide { target: Target::name(&format!("bullet_{i}")) });
            }
            canvas.run(Action::Hide { target: Target::name("storm_overlay") });
            canvas.run(Action::Hide { target: Target::name("hud_shield") });
            canvas.run(Action::Hide { target: Target::name("hud_storm")  });
            canvas.run(Action::Hide { target: Target::name("hud_bullet") });
            canvas.set_var("dash_active", Value::Bool(false));

            // Set initial HUD text
            let font = Arc::new(Font::from_bytes(include_bytes!("../../../assets/font.ttf")).expect("font"));
            let t = canvas.make_text("0".into(), 160.0, Color(255, 255, 255, 255), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("hud_score"), t));
            let t = canvas.make_text("BEST: 0".into(), 60.0, Color(255, 230, 100, 229), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("hud_hi"), t));
            let t = canvas.make_text("SHIELD".into(), 90.0, Color(255, 216, 0, 255), Align::Left, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("hud_shield"), t));
            let t = canvas.make_text("âš¡ STORM".into(), 80.0, Color(255, 153, 0, 255), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("hud_storm"), t));
            let t = canvas.make_text("DASH READY".into(), 55.0, Color(100, 229, 255, 229), Align::Left, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("hud_dash"), t));            let t = canvas.make_text("💥 BULLET HELL!".into(), 80.0, Color(255, 80, 30, 255), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("hud_bullet"), t));
            let t = canvas.make_text("PAUSED".into(), 200.0, Color(255, 255, 255, 255), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("pause_title"), t));
            let t = canvas.make_text("SPACE or CLICK to resume  \u{00b7}  R to restart".into(), 58.0, Color(200, 200, 200, 255), Align::Center, Arc::clone(&font));
            canvas.run(Action::set_text(Target::name("pause_hint"), t));
            // Per-object events are wiped when load_scene removes and re-creates
            // game objects.  Re-register every on_enter so they're always live.
            canvas.add_event(
                GameEvent::Tick {
                    action: Action::Conditional {
                        condition: Condition::Compare(
                            Expr::var("dash_active"),
                            CompOp::Eq,
                            Expr::bool(true),
                        ),
                        if_true: Box::new(Action::SetGlow {
                            target: Target::name("bird"),
                            color: Color(50, 210, 255, 200),
                            width: 18.0,
                        }),
                        if_false: Some(Box::new(Action::ClearGlow {
                            target: Target::name("bird"),
                        })),
                    },
                    target: Target::name("bird"),
                },
                Target::name("bird"),
            );
            canvas.add_event(
                GameEvent::Collision {
                    action: Action::Custom { name: "bird_overlap".into() },
                    target: Target::name("bird"),
                },
                Target::name("bird"),
            );
            // Register the per-frame game tick. Guard with a canvas var so
            // the callback is only added once across multiple game sessions.
            let tick_registered = matches!(canvas.get_var("game_tick_registered"), Some(Value::Bool(true)));
            if !tick_registered {
                let st = state_update.clone();
                let mut space_prev = false;

                // ── Mouse click → flap (shared flag) ────────────────────────
                let mouse_flag = Arc::new(Mutex::new(false));
                let mf_mouse   = Arc::clone(&mouse_flag);
                canvas.on_mouse_press(move |c, _btn, _pos| {
                    if !c.is_scene("game") { return; }
                    if c.is_paused() {
                        c.resume();
                        c.run(Action::Hide { target: Target::name("pause_overlay") });
                        c.run(Action::Hide { target: Target::name("pause_title") });
                        c.run(Action::Hide { target: Target::name("pause_hint") });
                        return;
                    }
                    if let Ok(mut f) = mf_mouse.lock() { *f = true; }
                });

                // ── Pause key: Escape to pause/resume, R to restart ─────────
                canvas.on_key_press(move |c, key| {
                    if !c.is_scene("game") { return; }
                    match key {
                        Key::Named(NamedKey::Escape) => {
                            if c.is_paused() {
                                c.resume();
                                c.run(Action::Hide { target: Target::name("pause_overlay") });
                                c.run(Action::Hide { target: Target::name("pause_title") });
                                c.run(Action::Hide { target: Target::name("pause_hint") });
                            } else {
                                c.pause();
                                c.run(Action::Show { target: Target::name("pause_overlay") });
                                c.run(Action::Show { target: Target::name("pause_title") });
                                c.run(Action::Show { target: Target::name("pause_hint") });
                            }
                        }
                        Key::Character(ch) if ch.as_str().eq_ignore_ascii_case("r") => {
                            if c.is_paused() {
                                c.resume();
                                c.load_scene("game");
                            }
                        }
                        _ => {}
                    }
                });

                canvas.on_update(move |c| {
                    if !c.is_scene("game") { return; }

                    let mut s = match st.lock() {
                        Ok(s)  => s,
                        Err(_) => return,
                    };

                    if !s.alive {
                        // Game over â€” wait for the scene to be switched by
                        // the out-of-bounds / collision path below.
                        return;
                    }

                    const DT: f32 = 1.0 / 60.0;
                    s.elapsed += DT;
                    s.ticks   += 1;

                    // â”€â”€ Input: detect new tap (flap / dash) â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
                    let space_now  = c.key("space");
                    let mouse_now  = mouse_flag.lock().map(|mut f| { let v = *f; *f = false; v }).unwrap_or(false);
                    let tapped     = (space_now && !space_prev) || mouse_now;
                    space_prev     = space_now;

                    if tapped && s.started {
                        let time_since_last = s.elapsed - s.last_tap_at;
                        let can_dash        = s.dash_cooldown <= 0.0 && !s.dash_active;

                        if time_since_last <= DASH_TAP_WINDOW && can_dash {
                            // Double-tap → DASH: speed up the world, no Y kick
                            s.dash_active   = true;
                            s.dash_timer    = DASH_DURATION;
                            s.dash_cooldown = DASH_COOLDOWN;
                            s.last_tap_at   = -999.0;
                            c.set_var("dash_active", Value::Bool(true));
                            drop(s);
                            c.run(Action::CameraZoomPunch { amount: 0.05, duration: 0.2 });
                            return;
                        } else {
                            // Normal flap
                            s.last_tap_at = s.elapsed;
                            drop(s);
                            c.run(Action::SetMomentum { target: Target::name("bird"), value: (0.0, FLAP_FORCE) });
                            return;
                        }
                    }

                    if tapped && !s.started {
                        s.started = true;
                    }

                    if !s.started {
                        // Pre-start hover: zero out momentum
                        drop(s);
                        c.run(Action::SetMomentum { target: Target::name("bird"), value: (0.0, 0.0) });
                        return;
                    }

                    // â”€â”€ Tick dash/cooldown timers â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
                    if s.dash_active {
                        s.dash_timer -= DT;
                        if s.dash_timer <= 0.0 {
                            s.dash_active = false;
                            c.set_var("dash_active", Value::Bool(false));
                        }
                    }
                    if s.dash_cooldown > 0.0 { s.dash_cooldown -= DT; }

                    // ── Shield flash timer ────────────────────────────────────
                    // â”€â”€ Shield flash timer â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
                    if s.shield_flash_ticks > 0 { s.shield_flash_ticks -= 1; }

                    // â”€â”€ Storm tick â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
                    physics::tick_storm(c, &mut s);

                    // â”€â”€ Pipe / pickup physics â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

                    // â”€â”€ Spawning â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
                    spawning::tick_pipes(c, &mut s);
                    spawning::tick_pickups(c, &mut s);
                    spawning::tick_bullet_wave(c, &mut s);
                    physics::tick_bullets(c, &mut s);

                    // â”€â”€ Collision â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
                    let bird_pos = c.get_game_object("bird").map(|o| o.position);
                    if let Some(bpos) = bird_pos {
                        let result = collision::check(bpos, &mut s);
                        match result {
                            collision::CollisionResult::Dead => {
                                s.alive = false;
                                drop(s);
                                c.run(Action::CameraShake { intensity: 14.0, duration: 0.5 });
                                c.run(Action::CameraFlashWith {
                                    color: Color(255, 40, 40, 255),
                                    duration: 0.4,
                                    mode: FlashMode::Pulse,
                                    ease: FlashEase::Sharp,
                                    intensity: 0.8,
                                    freeze_frame: 0.08,
                                });
                                c.load_scene("gameover");
                                return;
                            }
                            collision::CollisionResult::ShieldAbsorbed => {
                                s.has_shield          = false;
                                s.shield_flash_ticks  = 30;
                                drop(s);
                                c.run(Action::Hide { target: Target::name("hud_shield") });
                                c.run(Action::SetTint {
                                    target: Target::name("bird"),
                                    color:  Color(255, 255, 255, 204),
                                });
                                c.run(Action::CameraShake { intensity: 8.0, duration: 0.3 });
                                c.run(Action::CameraFlash { color: Color(255, 255, 255, 255), duration: 0.15 });
                                return;
                            }
                            collision::CollisionResult::None => {}
                        }
                    }

                    // -- Score check -----------------------------------------
                    let bird_cx = BIRD_X + BIRD_W / 2.0;
                    let mut scored_this_frame = false;
                    let mut score_delta = 0u32;
                    for slot in s.pipes.iter_mut() {
                        if slot.active && !slot.scored && bird_cx > slot.x + PIPE_W {
                            slot.scored = true;
                            score_delta += 1;
                        }
                    }
                    if score_delta > 0 {
                        s.score += score_delta;
                        if s.score > s.hi_score { s.hi_score = s.score; }
                        scored_this_frame = true;
                        s.pipe_speed = (s.pipe_speed + PIPE_SPEED_INC * score_delta as f32).min(PIPE_SPEED_MAX);
                        if s.score >= s.storm_next_at {
                            s.storm_active   = true;
                            s.storm_ticks    = STORM_DURATION_TICKS;
                            s.storm_next_at += STORM_INTERVAL;
                            c.run(Action::Show { target: Target::name("hud_storm") });
                            c.run(Action::Show { target: Target::name("storm_overlay") });
                            c.run(Action::CameraFlashWith {
                                color: Color(30, 60, 180, 255),
                                duration: 0.5,
                                mode: FlashMode::FadeOut,
                                ease: FlashEase::Smooth,
                                intensity: 0.55,
                                freeze_frame: 0.0,
                            });
                        }
                        if !s.bullet_phase && s.score >= s.next_bullet_score {
                            s.bullet_phase       = true;
                            s.bullet_phase_ticks = BULLET_PHASE_TICKS;
                            s.bullet_wave_ticks  = 0;
                            s.next_bullet_score += BULLET_HELL_INTERVAL;
                            c.run(Action::Show { target: Target::name("hud_bullet") });
                            c.run(Action::CameraFlashWith {
                                color: Color(220, 40, 20, 255),
                                duration: 0.45,
                                mode: FlashMode::Pulse,
                                ease: FlashEase::Sharp,
                                intensity: 0.7,
                                freeze_frame: 0.06,
                            });
                        }
                    }

                    if scored_this_frame {
                        let score_str = s.score.to_string();
                        let hi_str    = format!("BEST: {}", s.hi_score);
                        drop(s);
                        let font = Arc::new(Font::from_bytes(include_bytes!("../../../assets/font.ttf")).expect("font"));
                        let t = c.make_text(score_str, 160.0, Color(255, 255, 255, 255), Align::Center, Arc::clone(&font));
                        c.run(Action::set_text(Target::name("hud_score"), t));
                        let t = c.make_text(hi_str, 60.0, Color(255, 230, 100, 229), Align::Center, Arc::clone(&font));
                        c.run(Action::set_text(Target::name("hud_hi"), t));
                        return;
                    }

                    // -- HUD updates (dash label, storm label) ---------------
                    hud_update::tick(c, &mut s);

                    // -- Clamp bird velocity / lock X ------------------------
                    drop(s);
                    if let Some(bird) = c.get_game_object_mut("bird") {
                        if bird.momentum.1 > MAX_FALL_VY { bird.momentum.1 = MAX_FALL_VY; }
                        bird.momentum.0 = 0.0;
                    }

                    // -- OOB check -------------------------------------------
                    if let Some(bird) = c.get_game_object("bird") {
                        if bird.position.1 > VH + 100.0 || bird.position.1 < -200.0 {
                            let mut s = match st.lock() {
                                Ok(s)  => s,
                                Err(_) => return,
                            };
                            s.alive = false;
                            drop(s);
                            c.run(Action::CameraShake { intensity: 10.0, duration: 0.4 });
                            c.run(Action::CameraFlashWith {
                                color: Color(255, 40, 40, 255),
                                duration: 0.35,
                                mode: FlashMode::Pulse,
                                ease: FlashEase::Sharp,
                                intensity: 0.65,
                                freeze_frame: 0.05,
                            });
                            c.load_scene("gameover");
                        }
                    }
                });
                canvas.set_var("game_tick_registered", Value::Bool(true));

                // ── Pickup + bullet collision via engine AABB ─────────────────
                let st_col = state_update.clone();
                canvas.register_custom_event("bird_overlap".into(), move |c| {
                    let mut s = match st_col.lock() {
                        Ok(s)  => s,
                        Err(_) => return,
                    };
                    if !s.alive || !s.started || s.dash_active { return; }

                    // Check pickups
                    for i in 0..PICKUP_POOL {
                        if s.pickups[i].active
                            && c.collision_between(
                                &Target::name("bird"),
                                &Target::name(&format!("pickup_{i}")),
                            )
                        {
                            s.has_shield        = true;
                            s.pickups[i].active = false;
                            drop(s);
                            c.run(Action::Hide { target: Target::name(&format!("pickup_{i}")) });
                            c.run(Action::Show { target: Target::name("hud_shield") });
                            c.run(Action::CameraFlashWith {
                                color: Color(255, 210, 50, 255),
                                duration: 0.25,
                                mode: FlashMode::Pulse,
                                ease: FlashEase::Smooth,
                                intensity: 0.45,
                                freeze_frame: 0.0,
                            });
                            c.run(Action::CameraZoomPunch { amount: 0.08, duration: 0.3 });
                            return;
                        }
                    }

                    // Check bullets
                    for i in 0..BULLET_POOL {
                        if s.bullets[i].active
                            && c.collision_between(
                                &Target::name("bird"),
                                &Target::name(&format!("bullet_{i}")),
                            )
                        {
                            if s.has_shield {
                                s.has_shield          = false;
                                s.shield_flash_ticks  = 30;
                                s.bullets[i].active   = false;
                                drop(s);
                                c.run(Action::Hide { target: Target::name(&format!("bullet_{i}")) });
                                c.run(Action::Hide { target: Target::name("hud_shield") });
                                c.run(Action::SetTint { target: Target::name("bird"), color: Color(255, 255, 255, 204) });
                                c.run(Action::CameraShake { intensity: 8.0, duration: 0.3 });
                                c.run(Action::CameraFlash { color: Color(255, 255, 255, 255), duration: 0.15 });
                            } else {
                                s.alive             = false;
                                s.bullets[i].active = false;
                                drop(s);
                                c.run(Action::CameraShake { intensity: 14.0, duration: 0.5 });
                                c.run(Action::CameraFlashWith {
                                    color: Color(255, 40, 40, 255),
                                    duration: 0.4,
                                    mode: FlashMode::Pulse,
                                    ease: FlashEase::Sharp,
                                    intensity: 0.8,
                                    freeze_frame: 0.08,
                                });
                                c.run(Action::Hide { target: Target::name(&format!("bullet_{i}")) });
                                c.load_scene("gameover");
                            }
                            return;
                        }
                    }
                });
            }
        })
}
