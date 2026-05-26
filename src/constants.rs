#![allow(dead_code)]

// ── Virtual resolution ────────────────────────────────────────────────────────
pub const VW: f32 = 3840.0;
pub const VH: f32 = 2160.0;

// ── Render layers ─────────────────────────────────────────────────────────────
pub const LAYER_BG:     i32 = 0;
pub const LAYER_PIPES:  i32 = 1;
pub const LAYER_PICKUP: i32 = 2;
pub const LAYER_BIRD:   i32 = 3;
pub const LAYER_HUD:    i32 = 10;

// ── Physics ───────────────────────────────────────────────────────────────────
/// Per-frame gravity: adds this many pixels/frame to bird's vertical velocity.
pub const GRAVITY:         f32 = 0.9;
/// Upward impulse applied on each flap (negative = up in screen-space).
pub const FLAP_FORCE:      f32 = -14.0;
/// Maximum downward velocity (pixels/frame) before clamping.
pub const MAX_FALL_VY:     f32 = 24.0;
/// Air resistance multipliers (x, y). Y < 1 provides slight damping on the way up.
pub const BIRD_RESISTANCE: (f32, f32) = (1.0, 0.999);

// ── Bird ──────────────────────────────────────────────────────────────────────
pub const BIRD_W:  f32 = 90.0;
pub const BIRD_H:  f32 = 72.0;
/// Fixed horizontal position of the bird (22% from left edge).
pub const BIRD_X:  f32 = VW * 0.22;
/// Hitbox inset on each side (makes collision slightly forgiving).
pub const BIRD_HIT_MARGIN: f32 = 8.0;

// ── Pipes ─────────────────────────────────────────────────────────────────────
pub const PIPE_W:           f32 = 280.0;
/// Starting vertical gap height between top and bottom pipe.
pub const PIPE_GAP_START:   f32 = 680.0;
/// Minimum gap height as difficulty increases.
pub const PIPE_GAP_MIN:     f32 = 440.0;
/// Gap shrinks by this much per point scored.
pub const PIPE_GAP_SHRINK:  f32 = 3.0;
/// Starting horizontal scroll speed (pixels/frame).
pub const PIPE_SPEED_START: f32 = 9.5;
/// Maximum scroll speed.
pub const PIPE_SPEED_MAX:   f32 = 18.0;
/// Speed increase per point scored.
pub const PIPE_SPEED_INC:   f32 = 0.10;
/// Horizontal distance between consecutive pipe pairs.
pub const PIPE_INTERVAL:    f32 = 950.0;
/// Number of pipe-pair objects in the object pool.
pub const PIPE_POOL:        usize = 6;
/// Visual pipe cap height (the flared collar at the open end).
pub const PIPE_CAP_H:       f32 = 55.0;
pub const PIPE_CAP_EXTRA_W: f32 = 30.0;  // how much wider the cap is on each side

// ── Dash mechanic ─────────────────────────────────────────────────────────────
/// Two taps within this many seconds triggers a dash.
pub const DASH_TAP_WINDOW:  f32 = 0.30;
/// How long the world-speed boost lasts (seconds).
pub const DASH_DURATION:    f32 = 1.2;
/// Cooldown before another dash is allowed (seconds).
pub const DASH_COOLDOWN:    f32 = 4.0;
/// Extra scroll speed (px/frame) added to all world objects during a dash.
pub const DASH_SPEED_BOOST: f32 = 10.0;

// ── Shield pickup ─────────────────────────────────────────────────────────────
pub const PICKUP_SIZE:       f32 = 70.0;
pub const PICKUP_POOL:       usize = 4;
/// Horizontal spacing between pickup spawn events.
pub const PICKUP_SPAWN_INTERVAL: f32 = PIPE_INTERVAL * 3.5;

// ── Storm zone ────────────────────────────────────────────────────────────────
/// Score at which the first storm triggers, then every N points after.
pub const STORM_TRIGGER_SCORE:  u32 = 10;
pub const STORM_INTERVAL:       u32 = 10;
/// Storm lasts this many ticks (~4 seconds at 60 fps).
pub const STORM_DURATION_TICKS: u32 = 240;
/// Random vertical turbulence force per frame during storm.
pub const STORM_FORCE:          f32 = 1.8;
/// Ticks between storm direction flips.
pub const STORM_DIR_FLIP_TICKS: u32 = 20;

// ── Bullet hell ───────────────────────────────────────────────────────────────
pub const BULLET_POOL:               usize = 16;
/// Visual radius of each bullet in virtual pixels.
pub const BULLET_SIZE:               f32   = 44.0;
/// Horizontal speed (px/frame) bullets travel left.
pub const BULLET_SPEED:              f32   = 16.0;
/// Bullet hell phase lasts this many ticks (~7 s at 60 fps).
pub const BULLET_PHASE_TICKS:        i32   = 420;
/// Score at which the first bullet hell triggers.
pub const BULLET_HELL_TRIGGER_SCORE: u32   = 5;
/// Bullet hell repeats every N points after the first.
pub const BULLET_HELL_INTERVAL:      u32   = 10;
/// Ticks between bullet waves within a bullet hell phase.
pub const BULLET_WAVE_INTERVAL:      i32   = 52;
/// Number of bullets fired per wave.
pub const BULLET_WAVE_COUNT:         usize = 5;
pub const LAYER_BULLET:              i32   = 4;
