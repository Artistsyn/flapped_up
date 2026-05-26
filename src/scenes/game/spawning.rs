use quartz::*;
use crate::constants::*;
use crate::state::GameState;

/// Scroll existing active pipes left via momentum; deactivate ones that have left the screen.
/// Spawns new pipes when needed. During bullet hell, new pipes are not spawned.
pub fn tick_pipes(c: &mut Canvas, s: &mut GameState) {
    let speed = s.pipe_speed + if s.dash_active { DASH_SPEED_BOOST } else { 0.0 };
    let mx = -speed;

    for i in 0..PIPE_POOL {
        let slot = &mut s.pipes[i];
        if !slot.active { continue; }
        // Advance logical position (used by collision::check and score tracking).
        slot.x -= speed;
        if slot.x + PIPE_W < 0.0 {
            slot.active = false;
            // Zero momentum so hidden objects stay parked.
            for part in ["pipe_body_top", "pipe_cap_top", "pipe_body_bot", "pipe_cap_bot"] {
                c.run(Action::SetMomentum { target: Target::name(&format!("{part}_{i}")), value: (0.0, 0.0) });
                c.run(Action::Hide        { target: Target::name(&format!("{part}_{i}")) });
            }
        } else {
            // Keep engine momentum in sync with logical speed every frame.
            for part in ["pipe_body_top", "pipe_cap_top", "pipe_body_bot", "pipe_cap_bot"] {
                c.run(Action::SetMomentum { target: Target::name(&format!("{part}_{i}")), value: (mx, 0.0) });
            }
        }
    }

    // Pause new-pipe spawning during bullet hell
    if s.bullet_phase { return; }

    if s.next_pipe_x < VW + PIPE_W {
        if let Some(i) = free_pipe_slot(s) {
            spawn_pipe_slot(c, s, i);
        }
    }
    s.next_pipe_x -= speed;
}

/// Spawn a pipe slot at the next scheduled x.
fn spawn_pipe_slot(c: &mut Canvas, s: &mut GameState, idx: usize) {
    let gap_h = s.current_gap_h();
    // Randomise gap_y using elapsed as a simple seed (no std::random needed)
    let pseudo_rand = ((s.elapsed * 137.5 + idx as f32 * 53.0).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
    let margin = gap_h * 0.5 + 80.0;
    let gap_y  = margin + pseudo_rand * (VH - margin * 2.0 - gap_h);

    let x = s.next_pipe_x.max(VW);
    s.next_pipe_x = x + PIPE_INTERVAL;

    // Track gap position so pickups can spawn within the gap
    s.last_pipe_gap_y = gap_y;
    s.last_pipe_gap_h = gap_h;

    let slot = &mut s.pipes[idx];
    slot.active = true;
    slot.scored = false;
    slot.x      = x;
    slot.gap_y  = gap_y;
    slot.gap_h  = gap_h;

    let cap_x = x - PIPE_CAP_EXTRA_W;
    let speed = s.pipe_speed + if s.dash_active { DASH_SPEED_BOOST } else { 0.0 };
    let mx = -speed;

    // Top pipe body: fills from y=0 down to gap_y - PIPE_CAP_H
    let top_body_h = (gap_y - PIPE_CAP_H).max(0.0);
    c.run(Action::set_position(Target::name(&format!("pipe_body_top_{idx}")), x, 0.0));
    c.run(Action::SetMomentum { target: Target::name(&format!("pipe_body_top_{idx}")), value: (mx, 0.0) });
    c.run(Action::SetSize { target: Target::name(&format!("pipe_body_top_{idx}")), value: (PIPE_W, top_body_h.max(1.0)) });
    c.run(Action::Show { target: Target::name(&format!("pipe_body_top_{idx}")) });

    // Top cap: sits just above the gap
    let top_cap_y = gap_y - PIPE_CAP_H;
    c.run(Action::set_position(Target::name(&format!("pipe_cap_top_{idx}")), cap_x, top_cap_y.max(0.0)));
    c.run(Action::SetMomentum { target: Target::name(&format!("pipe_cap_top_{idx}")), value: (mx, 0.0) });
    c.run(Action::Show { target: Target::name(&format!("pipe_cap_top_{idx}")) });

    // Bottom cap: sits just below the gap
    let bot_cap_y = gap_y + gap_h;
    c.run(Action::set_position(Target::name(&format!("pipe_cap_bot_{idx}")), cap_x, bot_cap_y));
    c.run(Action::SetMomentum { target: Target::name(&format!("pipe_cap_bot_{idx}")), value: (mx, 0.0) });
    c.run(Action::Show { target: Target::name(&format!("pipe_cap_bot_{idx}")) });

    // Bottom pipe body: fills from bot_cap_y + PIPE_CAP_H to VH
    let bot_body_y = bot_cap_y + PIPE_CAP_H;
    let bot_body_h = (VH - bot_body_y).max(0.0);
    c.run(Action::set_position(Target::name(&format!("pipe_body_bot_{idx}")), x, bot_body_y));
    c.run(Action::SetMomentum { target: Target::name(&format!("pipe_body_bot_{idx}")), value: (mx, 0.0) });
    c.run(Action::SetSize { target: Target::name(&format!("pipe_body_bot_{idx}")), value: (PIPE_W, bot_body_h.max(1.0)) });
    c.run(Action::Show { target: Target::name(&format!("pipe_body_bot_{idx}")) });
}

fn free_pipe_slot(s: &GameState) -> Option<usize> {
    s.pipes.iter().position(|p| !p.active)
}

/// Move all active pickup objects left and deactivate off-screen ones.
/// Spawns pickups near the last known pipe gap center so they are easy to collect.
pub fn tick_pickups(c: &mut Canvas, s: &mut GameState) {
    let speed = s.pipe_speed + if s.dash_active { DASH_SPEED_BOOST } else { 0.0 };
    let mx = -speed;
    for i in 0..PICKUP_POOL {
        let slot = &mut s.pickups[i];
        if !slot.active { continue; }
        slot.x -= speed;
        if slot.x < -PICKUP_SIZE {
            slot.active = false;
            c.run(Action::SetMomentum { target: Target::name(&format!("pickup_{i}")), value: (0.0, 0.0) });
            c.run(Action::Hide        { target: Target::name(&format!("pickup_{i}")) });
        } else {
            c.run(Action::SetMomentum { target: Target::name(&format!("pickup_{i}")), value: (mx, 0.0) });
        }
    }

    s.next_pickup_scroll -= speed;
    if s.next_pickup_scroll <= 0.0 {
        // Pickups appear every 1.5–3 pipe spacings (more frequent than before)
        let pseudo_rand = ((s.elapsed * 97.3).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        s.next_pickup_scroll = PIPE_INTERVAL * (1.5 + pseudo_rand * 1.5);

        // Only spawn if the bird doesn't already have a shield
        if !s.has_shield {
            if let Some(i) = s.pickups.iter().position(|p| !p.active) {
                // Spawn near the center of the last pipe gap for easy collection.
                // Add a small random offset so it doesn't always sit dead-center.
                let offset_rand = ((s.elapsed * 61.7).cos() * 0.5 + 0.5).clamp(0.0, 1.0);
                let gap_center  = s.last_pipe_gap_y + s.last_pipe_gap_h * 0.5;
                let half_gap    = (s.last_pipe_gap_h * 0.35).min(200.0);
                let y = (gap_center - half_gap + offset_rand * half_gap * 2.0)
                    .clamp(PICKUP_SIZE * 2.0, VH - PICKUP_SIZE * 2.0);
                s.pickups[i].active = true;
                s.pickups[i].x      = VW + PICKUP_SIZE;
                s.pickups[i].y      = y;
                let spawn_mx = -speed;
                c.run(Action::set_position(Target::name(&format!("pickup_{i}")), s.pickups[i].x, y));
                c.run(Action::SetMomentum { target: Target::name(&format!("pickup_{i}")), value: (spawn_mx, 0.0) });
                c.run(Action::Show { target: Target::name(&format!("pickup_{i}")) });
            }
        }
    }
}

/// Advance the bullet hell phase timer and fire bullet waves.
/// Called every frame; manages entering / exiting bullet phase and wave timing.
pub fn tick_bullet_wave(c: &mut Canvas, s: &mut GameState) {
    if !s.bullet_phase { return; }

    s.bullet_phase_ticks -= 1;
    if s.bullet_phase_ticks <= 0 {
        // End bullet hell phase — hide label only; active bullets scroll off naturally
        s.bullet_phase = false;
        c.run(Action::Hide { target: Target::name("hud_bullet") });
        return;
    }

    // Fire a wave of bullets every BULLET_WAVE_INTERVAL ticks
    s.bullet_wave_ticks -= 1;
    if s.bullet_wave_ticks > 0 { return; }
    s.bullet_wave_ticks = BULLET_WAVE_INTERVAL;

    // Spread BULLET_WAVE_COUNT bullets across the screen height
    let free_indices: Vec<usize> = (0..BULLET_POOL)
        .filter(|&i| !s.bullets[i].active)
        .take(BULLET_WAVE_COUNT)
        .collect();

    for (spawn_i, &slot_i) in free_indices.iter().enumerate() {
        // Evenly distribute bullets across 20%–80% of screen height, with small random offset
        let t = spawn_i as f32 / (BULLET_WAVE_COUNT as f32 - 1.0).max(1.0);
        let base_y = VH * 0.15 + t * VH * 0.70;
        // Small pseudo-random wobble per wave to vary patterns
        let wobble = (s.elapsed * 73.1 + spawn_i as f32 * 17.3).sin() * VH * 0.07;
        let y = (base_y + wobble).clamp(BULLET_SIZE * 2.0, VH - BULLET_SIZE * 2.0);

        // Sine-wave vertical drift — each bullet has a different phase
        let vy = ((s.elapsed * 2.5 + spawn_i as f32 * 1.1).sin()) * 3.5;

        s.bullets[slot_i].active = true;
        s.bullets[slot_i].x      = VW + BULLET_SIZE;
        s.bullets[slot_i].y      = y;
        s.bullets[slot_i].vx     = -BULLET_SPEED;
        s.bullets[slot_i].vy     = vy;
        s.bullets[slot_i].phase  = s.elapsed + spawn_i as f32 * 0.6;

        c.run(Action::set_position(
            Target::name(&format!("bullet_{slot_i}")),
            s.bullets[slot_i].x,
            y,
        ));
        // Kick off with initial momentum; tick_bullets refines it every frame.
        c.run(Action::SetMomentum {
            target: Target::name(&format!("bullet_{slot_i}")),
            value:  (-BULLET_SPEED, vy),
        });
        c.run(Action::Show { target: Target::name(&format!("bullet_{slot_i}")) });
    }
    // Shake on each wave fire
    c.run(Action::CameraShake { intensity: 3.0, duration: 0.2 });
}
