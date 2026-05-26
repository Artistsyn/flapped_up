use crate::constants::*;
use crate::state::GameState;

#[derive(Debug, PartialEq)]
pub enum CollisionResult {
    None,
    Dead,
    ShieldAbsorbed,
}

/// Check the bird AABB against all active pipes, pickups, and bullets.
/// `bird_pos` is the top-left corner of the bird sprite.
/// During a dash, the bird is invincible — all hits are ignored.
pub fn check(bird_pos: (f32, f32), s: &mut GameState) -> CollisionResult {
    // Invincible during dash
    if s.dash_active { return CollisionResult::None; }

    let bx = bird_pos.0 + 4.0; // small inset makes collision feel fair
    let by = bird_pos.1 + 4.0;
    let bw = BIRD_W - 8.0;
    let bh = BIRD_H - 8.0;

    // ── Pipe collision ─────────────────────────────────────────────────────
    for slot in s.pipes.iter() {
        if !slot.active { continue; }

        let px  = slot.x;
        let cap_x = px - PIPE_CAP_EXTRA_W;
        let cap_w = PIPE_W + 2.0 * PIPE_CAP_EXTRA_W;

        // Top pipe (y=0 to gap_y)
        let top_h = slot.gap_y;
        if top_h > 0.0 && aabb_overlap(bx, by, bw, bh, cap_x, 0.0, cap_w, top_h) {
            return handle_hit(s);
        }

        // Bottom pipe (gap_y + gap_h to VH)
        let bot_y = slot.gap_y + slot.gap_h;
        let bot_h = (VH - bot_y).max(0.0);
        if bot_h > 0.0 && aabb_overlap(bx, by, bw, bh, cap_x, bot_y, cap_w, bot_h) {
            return handle_hit(s);
        }
    }

    CollisionResult::None
}

fn handle_hit(s: &GameState) -> CollisionResult {
    if s.has_shield {
        CollisionResult::ShieldAbsorbed
    } else {
        CollisionResult::Dead
    }
}

#[inline]
fn aabb_overlap(ax: f32, ay: f32, aw: f32, ah: f32,
                bx: f32, by: f32, bw: f32, bh: f32) -> bool {
    ax < bx + bw && ax + aw > bx &&
    ay < by + bh && ay + ah > by
}
