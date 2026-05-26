use std::sync::{Arc, Mutex};
use crate::constants::*;

// ── Per-pipe tracking ─────────────────────────────────────────────────────────

/// Runtime data for one pipe pair slot in the pool.
#[derive(Clone, Debug)]
pub struct PipeSlot {
    /// Left edge X position of this pipe pair.
    pub x: f32,
    /// Center Y of the vertical passage gap.
    pub gap_y: f32,
    /// Total height of the passage gap.
    pub gap_h: f32,
    /// True once the bird has passed this pipe (score already counted).
    pub scored: bool,
    /// Whether this slot is currently on-screen and active.
    pub active: bool,
}

impl Default for PipeSlot {
    fn default() -> Self {
        PipeSlot {
            x: VW + PIPE_W + 9999.0,
            gap_y: VH * 0.5,
            gap_h: PIPE_GAP_START,
            scored: false,
            active: false,
        }
    }
}

// ── Per-pickup tracking ───────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct PickupSlot {
    pub x: f32,
    pub y: f32,
    pub active: bool,
}

impl Default for PickupSlot {
    fn default() -> Self {
        PickupSlot { x: -9999.0, y: VH * 0.5, active: false }
    }
}

// ── Per-bullet tracking ───────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct BulletSlot {
    pub x: f32,
    pub y: f32,
    /// Horizontal velocity (negative = moving left).
    pub vx: f32,
    /// Vertical drift per frame (for wavy shots).
    pub vy: f32,
    /// Phase offset used for sine-wave vertical motion.
    pub phase: f32,
    pub active: bool,
}

impl Default for BulletSlot {
    fn default() -> Self {
        BulletSlot { x: -9999.0, y: VH * 0.5, vx: 0.0, vy: 0.0, phase: 0.0, active: false }
    }
}

// ── Main game state ───────────────────────────────────────────────────────────

pub struct GameState {
    pub alive: bool,
    pub started: bool,
    pub score: u32,
    /// Best score, kept across game-over resets.
    pub hi_score: u32,

    // ── Tap / dash ──────────────────────────────────────────────────────────
    /// Elapsed time (seconds) at which the last tap occurred.
    pub last_tap_at: f32,
    pub dash_active: bool,
    pub dash_timer: f32,
    pub dash_cooldown: f32,

    // ── Shield ──────────────────────────────────────────────────────────────
    pub has_shield: bool,
    /// Countdown (ticks) for the white shield-hit flash overlay.
    pub shield_flash_ticks: u32,

    // ── Pipes ───────────────────────────────────────────────────────────────
    pub pipes: [PipeSlot; PIPE_POOL],
    /// Current horizontal scroll speed (pixels/frame).
    pub pipe_speed: f32,
    /// X position where the next pipe pair should appear.
    pub next_pipe_x: f32,

    // ── Pickups ─────────────────────────────────────────────────────────────
    pub pickups: [PickupSlot; PICKUP_POOL],
    /// Spawn the next pickup when the world scroll crosses this X.
    pub next_pickup_scroll: f32,
    /// Gap center Y of the most recently spawned pipe (used to position pickups).
    pub last_pipe_gap_y: f32,
    pub last_pipe_gap_h: f32,

    // ── Storm zone ──────────────────────────────────────────────────────────
    pub storm_active: bool,
    pub storm_ticks: u32,
    /// Score at which the next storm triggers.
    pub storm_next_at: u32,
    /// Current turbulence direction (+1 = push down, -1 = push up).
    pub storm_dir: f32,
    /// Ticks until next storm direction flip.
    pub storm_dir_ticks: u32,

    // ── Time / misc ─────────────────────────────────────────────────────────
    /// Elapsed seconds since game started (or last reset).
    pub elapsed: f32,
    /// Frame counter.
    pub ticks: u32,

    // ── Bullet hell ─────────────────────────────────────────────────────────
    pub bullets: [BulletSlot; BULLET_POOL],
    pub bullet_phase: bool,
    pub bullet_phase_ticks: i32,
    /// Score at which the next bullet hell phase triggers.
    pub next_bullet_score: u32,
    /// Countdown (ticks) until the next bullet wave fires within a phase.
    pub bullet_wave_ticks: i32,

    // ── HUD rebuild flags ───────────────────────────────────────────────────
    pub score_dirty: bool,
}

impl Default for GameState {
    fn default() -> Self {
        // Place all pipe slots far off-screen to the right so they stream in
        // as the first PIPE_POOL pipes are spawned.
        let pipes = {
            let mut arr: [PipeSlot; PIPE_POOL] = Default::default();
            for (i, slot) in arr.iter_mut().enumerate() {
                slot.x = VW + PIPE_W + i as f32 * 9999.0; // inactive, off-screen
            }
            arr
        };

        GameState {
            alive: true,
            started: false,
            score: 0,
            hi_score: 0,

            last_tap_at: -999.0,
            dash_active: false,
            dash_timer: 0.0,
            dash_cooldown: 0.0,

            has_shield: false,
            shield_flash_ticks: 0,

            pipes,
            pipe_speed: PIPE_SPEED_START,
            next_pipe_x: VW + PIPE_INTERVAL,

            pickups: Default::default(),
            next_pickup_scroll: PICKUP_SPAWN_INTERVAL,
            last_pipe_gap_y: VH * 0.5,
            last_pipe_gap_h: PIPE_GAP_START,

            storm_active: false,
            storm_ticks: 0,
            storm_next_at: STORM_TRIGGER_SCORE,
            storm_dir: 1.0,
            storm_dir_ticks: STORM_DIR_FLIP_TICKS,

            elapsed: 0.0,
            ticks: 0,

            bullets: Default::default(),
            bullet_phase: false,
            bullet_phase_ticks: 0,
            next_bullet_score: BULLET_HELL_TRIGGER_SCORE,
            bullet_wave_ticks: 0,

            score_dirty: false,
        }
    }
}

impl GameState {
    /// Returns the current pipe gap height, clamped to PIPE_GAP_MIN.
    pub fn current_gap_h(&self) -> f32 {
        (PIPE_GAP_START - self.score as f32 * PIPE_GAP_SHRINK).max(PIPE_GAP_MIN)
    }

    /// Returns the next free (inactive) pipe slot index, or None if all busy.
    pub fn free_pipe_slot(&self) -> Option<usize> {
        self.pipes.iter().position(|s| !s.active)
    }

    /// Returns the next free pickup slot index, or None if all busy.
    pub fn free_pickup_slot(&self) -> Option<usize> {
        self.pickups.iter().position(|s| !s.active)
    }
}

// ── Shared-state alias ────────────────────────────────────────────────────────

pub type SharedState = Arc<Mutex<GameState>>;

pub fn new_state() -> SharedState {
    Arc::new(Mutex::new(GameState::default()))
}
