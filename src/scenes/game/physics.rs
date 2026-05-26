use quartz::*;
use crate::constants::*;
use crate::state::GameState;

// tick_pipes removed: pipe objects scroll via engine momentum set in spawning::tick_pipes.

/// Apply lateral wind force during an active storm.  The storm direction
/// flips every `storm_dir_ticks` frames for variety.
pub fn tick_storm(c: &mut Canvas, s: &mut GameState) {
    if !s.storm_active { return; }

    s.storm_ticks -= 1;
    if s.storm_ticks <= 0 {
        s.storm_active = false;
        c.run(Action::Hide { target: Target::name("hud_storm") });
        c.run(Action::Hide { target: Target::name("storm_overlay") });
        // Clear any tint added while storm was active
        c.run(Action::ClearTint { target: Target::name("bird") });
        return;
    }

    // Flip direction every `storm_dir_ticks` frames
    s.storm_dir_ticks -= 1;
    if s.storm_dir_ticks <= 0 {
        s.storm_dir       = -s.storm_dir;
        s.storm_dir_ticks = STORM_DIR_FLIP_TICKS;
    }

    // Apply a small lateral impulse to simulate cross-wind
    c.run(Action::ApplyMomentum {
        target: Target::name("bird"),
        value:  (STORM_FORCE * s.storm_dir, 0.0),
    });

    // Clamp bird's horizontal position back to a narrow column so the bird
    // doesn't fly off-screen — the storm should jostle, not teleport.
    if let Some(bird) = c.get_game_object_mut("bird") {
        let min_x = BIRD_X - 120.0;
        let max_x = BIRD_X + 120.0;
        if bird.position.0 < min_x {
            bird.position.0 = min_x;
            if bird.momentum.0 < 0.0 { bird.momentum.0 = 0.0; }
        } else if bird.position.0 > max_x {
            bird.position.0 = max_x;
            if bird.momentum.0 > 0.0 { bird.momentum.0 = 0.0; }
        }
    }
}

/// Update bullet momentum each frame for dash-speed adjustment and sine-wave drift.
/// The engine integrates position from momentum — no SetPosition needed.
pub fn tick_bullets(c: &mut Canvas, s: &mut GameState) {
    let dash_boost = if s.dash_active { DASH_SPEED_BOOST } else { 0.0 };
    for i in 0..BULLET_POOL {
        let slot = &mut s.bullets[i];
        if !slot.active { continue; }

        // Advance logical tracking (used for off-screen detection).
        let mx = slot.vx - dash_boost;
        let my = (slot.phase * 3.5).sin() * 2.0;
        slot.x += mx;
        slot.y += my;
        slot.phase += 0.08;

        // Sync engine momentum — engine integrates position automatically.
        c.run(Action::SetMomentum {
            target: Target::name(&format!("bullet_{i}")),
            value:  (mx, my),
        });

        if slot.x + BULLET_SIZE < 0.0 {
            slot.active = false;
            c.run(Action::SetMomentum { target: Target::name(&format!("bullet_{i}")), value: (0.0, 0.0) });
            c.run(Action::Hide        { target: Target::name(&format!("bullet_{i}")) });
        }
    }
}
