//! Pure paper-throw physics and state machine (no UI dependencies).

/// How long the ball rests on the bin bottom before the overlay hides and the
/// Recycle Bin operation starts.
pub const SCORE_HOLD: f64 = 0.22;

/// Minimum impact speed (points per second) that plays a bounce sound.
const BOUNCE_CUE_MIN_SPEED: f32 = 110.0;
/// How long the target file takes to crumple into the paper ball.
pub const INTRO_DURATION: f32 = 1.32;
/// Rotation the ball starts with after the crumple animation.
const INTRO_BALL_SPIN: f32 = 1.15;

/// Reference layout for previews and physics tests.
pub const BALL_START: [f32; 2] = [0.5, 0.84];
/// Normalised x of the bin centre: the bin sits on the right side of the screen.
pub const BIN_X: f32 = 0.78;
/// Normalised y of the bin mouth.
pub const BIN_MOUTH_Y: f32 = 0.32;
/// Half the outer rim width, normalised by the viewport width.
pub const BIN_HALF_W: f32 = 0.058;
/// Bin body height relative to the outer rim width (matches the basket artwork).
const BIN_BODY_ASPECT: f32 = 135.0 / 140.0;
/// Gravity in normalised viewport units per second squared.
const GRAVITY: f32 = 2.15;
/// Linear air drag per second. Gravity and drag give a terminal fall speed.
const AIR_DRAG: f32 = 0.82;
const FLIGHT_SPIN: f32 = 0.36;

// Discrete distances and heights let us test every shot with the actual solver.
const BIN_COLUMNS: [f32; 4] = [0.65, 0.72, 0.79, 0.85];
const BIN_HEIGHTS: [f32; 4] = [0.32, 0.38, 0.44, 0.50];
const BALL_HEIGHTS: [f32; 4] = [0.69, 0.75, 0.81, 0.87];
const DISTANCES: [f32; 4] = [0.25, 0.34, 0.43, 0.52];

/// Swipe distance to launch velocity conversion.
const SWIPE_GAIN: f32 = 5.0;
/// Minimum upward swipe (normalised height) that actually throws the ball.
const MIN_UP: f32 = 0.035;
/// Clamps on drag components so flicks cannot produce unbounded speeds.
const MAX_SIDE: f32 = 0.35;
const MAX_UP: f32 = 0.55;
/// Ball size relative to the viewport height, in logical points.
const BALL_HEIGHT_FRACTION: f32 = 0.075;
/// Fraction of the rim width that stays open for the ball.
const OPENING_WIDTH_RATIO: f32 = 0.82;
/// Relative width of the bin body (matches the basket artwork).
const BODY_WIDTH_RATIO: f32 = 108.0 / 140.0;
/// Bounciness and friction of the ball against the screen and the bin.
const WALL_RESTITUTION: f32 = 0.45;
const FLOOR_RESTITUTION: f32 = 0.32;
const BIN_RESTITUTION: f32 = 0.36;
const FLOOR_FRICTION: f32 = 0.71;
const BIN_FRICTION: f32 = 0.86;
/// Below this speed, while touching a surface, the ball settles.
const REST_SPEED: f32 = 55.0;
const REST_TIME: f32 = 0.22;
/// Inset of the playable area from the screen edges, in points.
const EDGE_MARGIN: f32 = 6.0;

/// What the throw overlay reports back to the file manager.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThrowOutcome {
    /// The ball went into the bin: move the selection to the Trash/Recycle Bin.
    Scored,
    /// The user cancelled with Esc or the close button.
    Cancelled,
}

/// Phase of the mini-game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThrowPhase {
    /// The document is crumpling into the paper ball.
    Intro,
    /// Waiting for a swipe; the ball may be resting wherever it last stopped.
    Ready,
    /// The pointer is down and the trajectory preview is visible.
    Aiming,
    /// The ball is in flight and physics is stepping.
    Flying,
    /// The ball went into the bin; showing the result before reporting.
    Scored,
    /// The attempt was cancelled or reported; ignores further input.
    Done,
}

/// Sound cue emitted by one physics step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThrowCueKind {
    /// Floor or screen-edge bounce.
    Surface,
    /// Bin rim bar.
    Rim,
    /// Bin body wall inside the mesh.
    BinWall,
    /// Ball passed down through the open bin mouth.
    BinEntry,
    /// Ball reached the bin bottom.
    BinBottom,
}

/// One sound cue and its impact speed in points per second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThrowCue {
    pub kind: ThrowCueKind,
    pub speed: f32,
}

/// Geometry of the bin for one viewport, shared by the physics and the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BinLayout {
    /// Horizontal centre in points.
    pub cx: f32,
    /// Centre of the rim opening in points.
    pub mouth_y: f32,
    /// Outer rim width in points.
    pub bin_w: f32,
    /// Body width in points.
    pub body_w: f32,
    /// Body height in points.
    pub body_h: f32,
    /// Rim thickness in points.
    pub rim_h: f32,
    /// Open gap between the two rim bars in points.
    pub opening_w: f32,
}

/// Diameter of the paper ball in logical points with space to clear the rim on narrow screens.
pub fn ball_diameter(width: f32, height: f32) -> f32 {
    (height * BALL_HEIGHT_FRACTION)
        .clamp(34.0, 72.0)
        .min(width * 0.064)
}

/// Bin layout for the current viewport.
pub fn bin_layout(bin_x: f32, bin_y: f32, width: f32, height: f32) -> BinLayout {
    let unit = width.min(height * 1.6);
    // Keep the opening playable on portrait screens too.
    let bin_w = (BIN_HALF_W * 2.0 * unit)
        .max(2.5 * ball_diameter(width, height))
        .max((width * 0.072).min(height * 0.28));
    BinLayout {
        cx: bin_x * width,
        mouth_y: bin_y * height,
        bin_w,
        body_w: bin_w * BODY_WIDTH_RATIO,
        body_h: bin_w * BIN_BODY_ASPECT,
        rim_h: (bin_w * 0.14).clamp(10.0, 24.0),
        opening_w: bin_w * OPENING_WIDTH_RATIO,
    }
}

/// Pure, testable physics and state machine for one throw attempt.
#[derive(Clone, Debug)]
pub struct ThrowEngine {
    /// Current phase.
    pub phase: ThrowPhase,
    /// Normalised x of the bin mouth centre.
    pub bin_x: f32,
    pub bin_y: f32,
    start: [f32; 2],
    /// Ball position in normalised viewport coordinates.
    pub ball: [f32; 2],
    /// Ball velocity in normalised viewport coordinates per second.
    pub velocity: [f32; 2],
    /// Ball rotation in radians.
    pub spin: f32,
    /// Recent flight positions for the faint trail.
    pub trail: Vec<[f32; 2]>,
    drag_start: Option<[f32; 2]>,
    drag_end: [f32; 2],
    /// Seconds since the last launch.
    pub flight_time: f32,
    /// Progress of the document-to-ball animation in seconds.
    pub intro_t: f32,
    /// Throws that came to rest without scoring.
    pub misses: u32,
    /// Set once the attempt is final (only a scored throw finishes an attempt).
    pub outcome: Option<ThrowOutcome>,
    /// True after the ball passed down through the open bin mouth; it keeps
    /// falling inside the bin until it touches the bottom.
    pub inside_bin: bool,
    /// Bounce and bin cues produced by the most recent physics step.
    cues: Vec<ThrowCue>,
    rest_time: f32,
}

impl ThrowEngine {
    /// Start with the bin on the right side, waiting for the first throw.
    pub fn new() -> Self {
        Self::with_bin(BIN_X)
    }

    /// Start with an explicit normalised bin centre (tests).
    pub fn with_bin(bin_x: f32) -> Self {
        Self {
            phase: ThrowPhase::Ready,
            bin_x: bin_x.clamp(0.1, 0.9),
            bin_y: BIN_MOUTH_Y,
            start: BALL_START,
            ball: BALL_START,
            velocity: [0.0, 0.0],
            spin: 0.0,
            trail: Vec::new(),
            drag_start: None,
            drag_end: BALL_START,
            flight_time: 0.0,
            intro_t: 0.0,
            misses: 0,
            outcome: None,
            inside_bin: false,
            cues: Vec::new(),
            rest_time: 0.0,
        }
    }

    /// Only a new menu action changes the layout. Excluding the previous
    /// heights guarantees that neither object can repeat its last position.
    pub fn next_layout(&mut self) {
        let different = |mut heights: [f32; 4], previous: f32| {
            fastrand::shuffle(&mut heights);
            if heights[0] == previous {
                heights[1]
            } else {
                heights[0]
            }
        };
        self.bin_x = BIN_COLUMNS[fastrand::usize(..BIN_COLUMNS.len())];
        self.bin_y = different(BIN_HEIGHTS, self.bin_y);
        self.start = [
            self.bin_x - DISTANCES[fastrand::usize(..DISTANCES.len())],
            different(BALL_HEIGHTS, self.start[1]),
        ];
    }

    /// Restart the attempt at the intro animation.
    pub fn start_intro(&mut self) {
        self.phase = ThrowPhase::Intro;
        self.ball = self.start;
        self.velocity = [0.0, 0.0];
        self.spin = 0.0;
        self.trail.clear();
        self.drag_start = None;
        self.drag_end = self.ball;
        self.flight_time = 0.0;
        self.intro_t = 0.0;
        self.misses = 0;
        self.outcome = None;
        self.inside_bin = false;
        self.cues.clear();
        self.rest_time = 0.0;
    }

    /// Advance the crumple animation; it ends in `Ready` at the ball start.
    pub fn advance_intro(&mut self, dt: f32) {
        if self.phase != ThrowPhase::Intro || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.intro_t = (self.intro_t + dt).min(INTRO_DURATION);
        if self.intro_t >= INTRO_DURATION {
            self.phase = ThrowPhase::Ready;
            self.spin = INTRO_BALL_SPIN;
        }
    }

    /// Begin aiming from a normalised press point.
    pub fn begin_drag(&mut self, x: f32, y: f32) {
        if self.phase != ThrowPhase::Ready || !x.is_finite() || !y.is_finite() {
            return;
        }
        self.phase = ThrowPhase::Aiming;
        self.drag_start = Some([x, y]);
        self.drag_end = [x, y];
    }

    /// Move the aim point.
    pub fn update_drag(&mut self, x: f32, y: f32) {
        if self.phase == ThrowPhase::Aiming && x.is_finite() && y.is_finite() {
            self.drag_end = [x, y];
        }
    }

    /// Abort the current drag without throwing.
    pub fn abort_drag(&mut self) {
        if self.phase == ThrowPhase::Aiming {
            self.phase = ThrowPhase::Ready;
            self.drag_start = None;
            self.drag_end = self.ball;
        }
    }

    /// Velocity that releasing now would launch, if the swipe is upward enough.
    pub fn aim_velocity(&self) -> Option<[f32; 2]> {
        if self.phase != ThrowPhase::Aiming {
            return None;
        }
        let start = self.drag_start?;
        let dx = (self.drag_end[0] - start[0]).clamp(-MAX_SIDE, MAX_SIDE);
        let dy = (self.drag_end[1] - start[1]).clamp(-MAX_UP, MAX_SIDE);
        (dy <= -MIN_UP).then_some([dx * SWIPE_GAIN, dy * SWIPE_GAIN])
    }

    /// Launch on release from the ball's current position. Returns whether the
    /// ball actually started flying.
    pub fn end_drag(&mut self) -> bool {
        if self.phase != ThrowPhase::Aiming {
            return false;
        }
        let velocity = self.aim_velocity();
        self.drag_start = None;
        self.drag_end = self.ball;
        let Some(velocity) = velocity else {
            self.phase = ThrowPhase::Ready;
            return false;
        };
        self.velocity = velocity;
        self.flight_time = 0.0;
        self.rest_time = 0.0;
        self.trail.clear();
        self.outcome = None;
        self.phase = ThrowPhase::Flying;
        true
    }

    /// Current pointer point of the aim gesture, if aiming.
    pub fn drag_point(&self) -> Option<[f32; 2]> {
        (self.phase == ThrowPhase::Aiming).then_some(self.drag_end)
    }

    /// Dotted trajectory preview for the current drag, including bounces.
    pub fn preview_path(&self, viewport: (f32, f32)) -> Vec<[f32; 2]> {
        let Some(velocity) = self.aim_velocity() else {
            return Vec::new();
        };
        let mut sim = self.clone();
        sim.velocity = velocity;
        sim.phase = ThrowPhase::Flying;
        sim.flight_time = 0.0;
        sim.rest_time = 0.0;
        sim.outcome = None;
        sim.inside_bin = false;
        sim.cues.clear();
        sim.trail.clear();
        let mut points = Vec::new();
        for _ in 0..44 {
            sim.step(0.04, viewport);
            if sim.phase != ThrowPhase::Flying {
                if sim.phase == ThrowPhase::Scored {
                    points.push(sim.ball);
                }
                break;
            }
            points.push(sim.ball);
        }
        points
    }

    /// Advance the flight by `dt` seconds and resolve all bounces.
    pub fn step(&mut self, dt: f32, viewport: (f32, f32)) {
        if self.phase != ThrowPhase::Flying || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.cues.clear();
        let dt = dt.min(0.05);
        let width = viewport.0.max(1.0);
        let height = viewport.1.max(1.0);
        self.flight_time += dt;
        let substeps = (dt * 300.0).ceil().max(1.0) as usize;
        let h = dt / substeps as f32;
        let radius = ball_diameter(width, height) * 0.5;
        let bin = bin_layout(self.bin_x, self.bin_y, width, height);
        let opening_half = bin.opening_w * 0.5;
        let max_score_offset = (opening_half - radius).max(0.0);
        // Exact integration of dv/dt = gravity - drag * v between impacts.
        // The dotted preview and real frames can use different step lengths.
        let terminal = GRAVITY * height / AIR_DRAG;
        let travel = -(-AIR_DRAG * h).exp_m1() / AIR_DRAG;
        let decay = 1. - AIR_DRAG * travel;
        let left = EDGE_MARGIN + radius;
        let right = width - EDGE_MARGIN - radius;
        let top = EDGE_MARGIN + radius;
        let floor = height - EDGE_MARGIN - radius;

        let mut pos = [self.ball[0] * width, self.ball[1] * height];
        let mut vel = [self.velocity[0] * width, self.velocity[1] * height];
        let mut spin = self.spin;

        for _ in 0..substeps {
            let prev = pos;
            pos[0] += vel[0] * travel;
            pos[1] += terminal * h + (vel[1] - terminal) * travel;
            vel[0] *= decay;
            vel[1] = terminal + (vel[1] - terminal) * decay;

            // The ball enters the bin only while descending through the open
            // mouth. It then keeps falling inside until it touches the bottom.
            if !self.inside_bin && prev[1] <= bin.mouth_y && pos[1] > bin.mouth_y && vel[1] > 0.0 {
                let frac = ((bin.mouth_y - prev[1]) / (pos[1] - prev[1])).clamp(0.0, 1.0);
                let x_at = prev[0] + (pos[0] - prev[0]) * frac;
                if (x_at - bin.cx).abs() <= max_score_offset {
                    self.inside_bin = true;
                    self.outcome = Some(ThrowOutcome::Scored);
                    self.trail.clear();
                    self.cues.push(ThrowCue {
                        kind: ThrowCueKind::BinEntry,
                        speed: vel[1],
                    });
                }
            }

            let mut contacted = false;
            let mut bottom_hit = false;
            let mut bottom_speed = 0.0;
            for (index, rect) in bin_colliders(&bin).into_iter().enumerate() {
                if let Some(impact) = collide_rect(
                    &mut pos,
                    &mut vel,
                    radius,
                    rect,
                    BIN_RESTITUTION,
                    BIN_FRICTION,
                ) {
                    contacted = true;
                    match index {
                        0 | 1 if impact > BOUNCE_CUE_MIN_SPEED => {
                            self.cues.push(ThrowCue {
                                kind: ThrowCueKind::Rim,
                                speed: impact,
                            });
                        }
                        2 | 3 if impact > BOUNCE_CUE_MIN_SPEED => {
                            self.cues.push(ThrowCue {
                                kind: ThrowCueKind::BinWall,
                                speed: impact,
                            });
                        }
                        4 if self.inside_bin => {
                            bottom_hit = true;
                            bottom_speed = impact;
                        }
                        4 if impact > BOUNCE_CUE_MIN_SPEED => {
                            self.cues.push(ThrowCue {
                                kind: ThrowCueKind::Surface,
                                speed: impact,
                            });
                        }
                        _ => {}
                    }
                }
            }
            if bottom_hit {
                self.cues.push(ThrowCue {
                    kind: ThrowCueKind::BinBottom,
                    speed: bottom_speed,
                });
                self.phase = ThrowPhase::Scored;
                self.outcome = Some(ThrowOutcome::Scored);
                self.ball = [pos[0] / width, pos[1] / height];
                self.velocity = [0.0, 0.0];
                self.spin = spin + FLIGHT_SPIN * (vel[0] / radius) * h;
                self.rest_time = 0.0;
                self.trail.clear();
                return;
            }
            if pos[0] < left {
                pos[0] = left;
                if vel[0] < 0.0 {
                    let impact = -vel[0];
                    vel[0] = -vel[0] * WALL_RESTITUTION;
                    contacted = true;
                    if impact > BOUNCE_CUE_MIN_SPEED {
                        self.cues.push(ThrowCue {
                            kind: ThrowCueKind::Surface,
                            speed: impact,
                        });
                    }
                }
            } else if pos[0] > right {
                pos[0] = right;
                if vel[0] > 0.0 {
                    let impact = vel[0];
                    vel[0] = -vel[0] * WALL_RESTITUTION;
                    contacted = true;
                    if impact > BOUNCE_CUE_MIN_SPEED {
                        self.cues.push(ThrowCue {
                            kind: ThrowCueKind::Surface,
                            speed: impact,
                        });
                    }
                }
            }
            if pos[1] < top {
                pos[1] = top;
                if vel[1] < 0.0 {
                    let impact = -vel[1];
                    vel[1] = -vel[1] * WALL_RESTITUTION;
                    contacted = true;
                    if impact > BOUNCE_CUE_MIN_SPEED {
                        self.cues.push(ThrowCue {
                            kind: ThrowCueKind::Surface,
                            speed: impact,
                        });
                    }
                }
            }
            if pos[1] > floor {
                pos[1] = floor;
                if vel[1] > 0.0 {
                    let impact = vel[1];
                    vel[1] = -vel[1] * FLOOR_RESTITUTION;
                    vel[0] *= FLOOR_FRICTION;
                    contacted = true;
                    if impact > BOUNCE_CUE_MIN_SPEED {
                        self.cues.push(ThrowCue {
                            kind: ThrowCueKind::Surface,
                            speed: impact,
                        });
                    }
                }
            }
            spin += FLIGHT_SPIN * (vel[0] / radius) * h;

            if contacted {
                let speed = (vel[0] * vel[0] + vel[1] * vel[1]).sqrt();
                if speed < REST_SPEED {
                    self.rest_time += h;
                    if self.rest_time >= REST_TIME {
                        self.phase = ThrowPhase::Ready;
                        self.ball = [pos[0] / width, pos[1] / height];
                        self.velocity = [0.0, 0.0];
                        self.spin = spin;
                        self.misses = self.misses.saturating_add(1);
                        self.rest_time = 0.0;
                        self.trail.clear();
                        return;
                    }
                } else {
                    self.rest_time = 0.0;
                }
            } else {
                self.rest_time = 0.0;
            }
        }

        self.ball = [pos[0] / width, pos[1] / height];
        self.velocity = [vel[0] / width, vel[1] / height];
        self.spin = spin;
        if !self.inside_bin {
            let current = self.ball;
            let push = self.trail.last().is_none_or(|last| {
                ((last[0] - current[0]).powi(2) + (last[1] - current[1]).powi(2)).sqrt() > 0.018
            });
            if push {
                if self.trail.len() >= 14 {
                    self.trail.remove(0);
                }
                self.trail.push(current);
            }
        }
    }

    /// Drain the bounce and bin cues produced by the latest physics step.
    pub fn take_cues(&mut self) -> Vec<ThrowCue> {
        std::mem::take(&mut self.cues)
    }
}

impl Default for ThrowEngine {
    fn default() -> Self {
        Self::new()
    }
}

fn bin_colliders(bin: &BinLayout) -> [[f32; 4]; 5] {
    let rim_top = bin.mouth_y - bin.rim_h * 0.5;
    let rim_left = bin.cx - bin.bin_w * 0.5;
    let rim_right = bin.cx + bin.bin_w * 0.5;
    let opening_half = bin.opening_w * 0.5;
    let body_left = bin.cx - bin.body_w * 0.5;
    let body_right = bin.cx + bin.body_w * 0.5;
    let body_bottom = bin.mouth_y + bin.body_h;
    let wall = (bin.body_w * 0.14).clamp(6.0, 16.0);
    [
        // Left and right rim bars around the open mouth.
        [
            rim_left,
            rim_top,
            (bin.cx - opening_half) - rim_left,
            bin.rim_h,
        ],
        [
            bin.cx + opening_half,
            rim_top,
            rim_right - (bin.cx + opening_half),
            bin.rim_h,
        ],
        // Hollow body: left wall, right wall and bottom.
        [body_left, bin.mouth_y, wall, bin.body_h],
        [body_right - wall, bin.mouth_y, wall, bin.body_h],
        [body_left, body_bottom - wall, bin.body_w, wall],
    ]
}

fn collide_rect(
    pos: &mut [f32; 2],
    vel: &mut [f32; 2],
    radius: f32,
    rect: [f32; 4],
    restitution: f32,
    friction: f32,
) -> Option<f32> {
    let [rx, ry, rw, rh] = rect;
    let closest_x = pos[0].clamp(rx, rx + rw);
    let closest_y = pos[1].clamp(ry, ry + rh);
    let dx = pos[0] - closest_x;
    let dy = pos[1] - closest_y;
    let dist2 = dx * dx + dy * dy;
    if dist2 >= radius * radius {
        return None;
    }
    let (nx, ny, penetration) = if dist2 > 1e-6 {
        let dist = dist2.sqrt();
        (dx / dist, dy / dist, radius - dist)
    } else {
        let left = pos[0] - rx;
        let right = rx + rw - pos[0];
        let top = pos[1] - ry;
        let bottom = ry + rh - pos[1];
        let min = left.min(right).min(top).min(bottom);
        if min == left {
            (-1.0, 0.0, left + radius)
        } else if min == right {
            (1.0, 0.0, right + radius)
        } else if min == top {
            (0.0, -1.0, top + radius)
        } else {
            (0.0, 1.0, bottom + radius)
        }
    };
    pos[0] += nx * penetration;
    pos[1] += ny * penetration;
    let vn = vel[0] * nx + vel[1] * ny;
    let mut impact = 0.0;
    if vn < 0.0 {
        impact = -vn;
        vel[0] -= (1.0 + restitution) * vn * nx;
        vel[1] -= (1.0 + restitution) * vn * ny;
        let tx = -ny;
        let ty = nx;
        let vt = vel[0] * tx + vel[1] * ty;
        vel[0] -= vt * tx * (1.0 - friction);
        vel[1] -= vt * ty * (1.0 - friction);
    }
    Some(impact)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: (f32, f32) = (1200.0, 800.0);

    fn swipe(engine: &mut ThrowEngine, dx: f32, dy: f32) -> bool {
        engine.begin_drag(engine.ball[0], engine.ball[1] - 0.24);
        engine.update_drag(engine.ball[0] + dx, engine.ball[1] - 0.24 + dy);
        engine.end_drag()
    }

    fn fly_until_settled(engine: &mut ThrowEngine, viewport: (f32, f32)) -> Option<ThrowOutcome> {
        for _ in 0..800 {
            if engine.phase != ThrowPhase::Flying {
                return engine.outcome;
            }
            engine.step(293.0 / 1000.0, viewport);
        }
        engine.outcome
    }

    #[test]
    fn intro_plays_before_the_ball_is_ready() {
        let mut engine = ThrowEngine::new();
        assert_eq!(engine.phase, ThrowPhase::Ready);
        engine.start_intro();
        assert_eq!(engine.phase, ThrowPhase::Intro);
        engine.advance_intro(0.4);
        assert_eq!(engine.phase, ThrowPhase::Intro);
        engine.advance_intro(INTRO_DURATION);
        assert_eq!(engine.phase, ThrowPhase::Ready);
        assert_eq!(engine.spin, INTRO_BALL_SPIN);
        assert_eq!(engine.ball, BALL_START);
        assert_eq!(engine.misses, 0);
    }

    #[test]
    fn aiming_during_intro_is_ignored() {
        let mut engine = ThrowEngine::new();
        engine.start_intro();
        engine.begin_drag(0.5, 0.6);
        assert_eq!(engine.phase, ThrowPhase::Intro);
        assert!(engine.aim_velocity().is_none());
    }

    #[test]
    fn bin_sits_on_the_right_side_of_the_viewport() {
        let width = 1200.6567_f32;
        let layout = bin_layout(BIN_X, BIN_MOUTH_Y, width, 800.0);
        assert!(layout.cx > width * 0.7);
        assert!(layout.mouth_y == BIN_MOUTH_Y * 800.0);
        assert!(layout.opening_w < layout.bin_w);
    }

    #[test]
    fn every_layout_has_a_direct_scoring_swipe() {
        for viewport in [
            (1200., 800.),
            (1920., 1080.),
            (3440., 1440.),
            (720., 1280.),
            (800., 600.),
            (2560., 720.),
            (1080., 1920.),
            (1366., 768.),
        ] {
            for x in BIN_COLUMNS {
                for y in BIN_HEIGHTS {
                    for start_y in BALL_HEIGHTS {
                        for distance in DISTANCES {
                            let mut engine = ThrowEngine::with_bin(x);
                            engine.bin_y = y;
                            engine.start = [x - distance, start_y];
                            engine.start_intro();
                            engine.advance_intro(INTRO_DURATION);
                            let bin = bin_layout(x, y, viewport.0, viewport.1);
                            assert!(
                                bin.cx - bin.bin_w / 2.
                                    > engine.ball[0] * viewport.0
                                        + ball_diameter(viewport.0, viewport.1) / 2.
                            );
                            assert!(bin.cx + bin.bin_w / 2. < viewport.0);
                            // Invert the drag equation for a high arc and check the
                            // actual gesture, rim collisions and scoring at 60 Hz.
                            let time = 1.12 + (start_y - 0.69) * 0.5 + (y - 0.32) * 1.1;
                            let travel = (1. - (-AIR_DRAG * time).exp()) / AIR_DRAG;
                            let terminal = GRAVITY / AIR_DRAG;
                            let dy =
                                ((y - start_y - terminal * time) / travel + terminal) / SWIPE_GAIN;
                            let dx = distance / travel / SWIPE_GAIN;
                            assert!(dx < MAX_SIDE && -dy < MAX_UP && start_y + dy > 0.);
                            engine.begin_drag(engine.ball[0], start_y);
                            engine.update_drag(engine.ball[0] + dx, start_y + dy);
                            assert!(engine.end_drag());
                            for _ in 0..95 {
                                engine.step(1. / 60., viewport);
                            }
                            assert_eq!(
                                engine.outcome,
                                Some(ThrowOutcome::Scored),
                                "{viewport:?} {x} {y} {start_y} {distance} {dx} {dy}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn new_round_moves_both_objects_but_a_miss_keeps_the_target() {
        let mut engine = ThrowEngine::new();
        for _ in 0..32 {
            let old = (engine.start, engine.bin_y);
            engine.next_layout();
            engine.start_intro();
            assert_ne!(engine.ball, old.0);
            assert_ne!(engine.bin_y, old.1);
            let bin = (engine.bin_x, engine.bin_y);
            engine.advance_intro(INTRO_DURATION);
            assert!(swipe(&mut engine, 0., -0.1));
            assert_eq!(fly_until_settled(&mut engine, VIEWPORT), None);
            assert_eq!((engine.bin_x, engine.bin_y), bin);
            assert_eq!(engine.phase, ThrowPhase::Ready);
        }
    }

    #[test]
    fn paper_slows_in_flight_and_the_preview_matches_the_throw() {
        let mut engine = ThrowEngine::new();
        engine.begin_drag(0.5, 0.84);
        engine.update_drag(0.575, 0.413);
        let path = engine.preview_path(VIEWPORT);
        assert!(engine.end_drag());
        let initial = engine.velocity[0];
        for point in path.iter().take(25) {
            for _ in 0..4 {
                engine.step(0.01, VIEWPORT);
            }
            assert!((engine.ball[0] - point[0]).abs() < 0.001);
            assert!((engine.ball[1] - point[1]).abs() < 0.001);
        }
        assert_eq!(engine.phase, ThrowPhase::Flying);
        assert!(engine.velocity[0] > 0. && engine.velocity[0] < initial * 0.5);
        assert_eq!(
            fly_until_settled(&mut engine, VIEWPORT),
            Some(ThrowOutcome::Scored)
        );
    }

    #[test]
    fn aimed_throw_scores_in_the_right_side_bin() {
        let mut engine = ThrowEngine::with_bin(BIN_X);
        assert!(swipe(&mut engine, 0.075, -0.427));
        assert_eq!(
            fly_until_settled(&mut engine, VIEWPORT),
            Some(ThrowOutcome::Scored)
        );
        assert_eq!(engine.phase, ThrowPhase::Scored);
        assert_eq!(engine.misses, 0);
    }

    #[test]
    fn weak_throw_settles_on_screen_and_can_be_thrown_again() {
        let mut engine = ThrowEngine::with_bin(BIN_X);
        assert!(swipe(&mut engine, 0.0, -0.18));
        assert_eq!(fly_until_settled(&mut engine, VIEWPORT), None);
        assert_eq!(engine.phase, ThrowPhase::Ready);
        assert_eq!(engine.misses, 1);
        assert_eq!(engine.outcome, None);
        assert_ne!(engine.ball, BALL_START, "the ball stays where it bounced");
        let rest = engine.ball;
        assert!(
            rest[1] > 0.8,
            "the miss should rest near the bottom: {rest:?}"
        );

        assert!(swipe(&mut engine, 0.0725, -0.47));
        assert_eq!(engine.phase, ThrowPhase::Flying);
        assert_eq!(
            fly_until_settled(&mut engine, VIEWPORT),
            Some(ThrowOutcome::Scored)
        );
        assert_eq!(engine.phase, ThrowPhase::Scored);
        assert_eq!(engine.misses, 1, "the earlier miss is remembered");
    }

    #[test]
    fn ball_bounces_off_the_screen_edges() {
        let mut engine = ThrowEngine::with_bin(BIN_X);
        assert!(swipe(&mut engine, 0.3, -0.42));
        let (width, height) = VIEWPORT;
        let radius = ball_diameter(width, height) * 0.5;
        let mut bounced_x = false;
        for _ in 0..50 {
            if engine.phase != ThrowPhase::Flying {
                break;
            }
            engine.step(0.01, VIEWPORT);
            let x = engine.ball[0] * width;
            let y = engine.ball[1] * height;
            assert!(
                (EDGE_MARGIN + radius - 0.5..=width - EDGE_MARGIN - radius + 0.5).contains(&x),
                "ball left the horizontal screen bounds: {x}"
            );
            assert!(
                (EDGE_MARGIN + radius - 0.5..=height - EDGE_MARGIN - radius + 0.5).contains(&y),
                "ball left the vertical screen bounds: {y}"
            );
            if engine.velocity[0] < -0.01 {
                bounced_x = true;
            }
        }
        assert!(bounced_x, "the ball should bounce off the right wall");
    }

    #[test]
    fn ball_bounces_on_a_bin_rim_edge() {
        let mut engine = ThrowEngine::with_bin(0.5);
        let (width, height) = VIEWPORT;
        let layout = bin_layout(0.5, BIN_MOUTH_Y, width, height);
        let radius = ball_diameter(width, height) * 0.5;
        let rim_left_center =
            ((layout.cx - layout.bin_w * 0.5) + (layout.cx - layout.opening_w * 0.5)) * 0.5;
        let rim_top = layout.mouth_y - layout.rim_h * 0.5;
        engine.phase = ThrowPhase::Flying;
        engine.ball = [rim_left_center / width, (rim_top - radius - 3.0) / height];
        engine.velocity = [0.0, 0.3];
        let mut bounced_up = false;
        for _ in 0..60 {
            engine.step(0.01, VIEWPORT);
            if engine.velocity[1] < -0.05 {
                bounced_up = true;
                break;
            }
        }
        assert!(bounced_up, "the ball should bounce upward off the rim");
    }

    #[test]
    fn ball_bounces_on_the_bin_body_wall() {
        let mut engine = ThrowEngine::with_bin(0.5);
        let (width, height) = VIEWPORT;
        let layout = bin_layout(0.5, BIN_MOUTH_Y, width, height);
        let radius = ball_diameter(width, height) * 0.5;
        let body_left = layout.cx - layout.body_w * 0.5;
        engine.phase = ThrowPhase::Flying;
        engine.ball = [
            (body_left - radius - 2.0) / width,
            (layout.mouth_y + layout.body_h * 0.35) / height,
        ];
        engine.velocity = [0.4, 0.0];
        let mut bounced_back = false;
        for _ in 0..30 {
            engine.step(0.01, VIEWPORT);
            if engine.velocity[0] < -0.01 {
                bounced_back = true;
                break;
            }
        }
        assert!(bounced_back, "the ball should bounce off the bin wall");
    }

    #[test]
    fn circle_rect_collision_reflects_and_pushes_out() {
        let mut pos = [15.0, 0.0];
        let mut vel = [100.0, 0.0];
        let hit = collide_rect(
            &mut pos,
            &mut vel,
            6.0,
            [20.0, -50.0, 40.0, 100.0],
            0.5,
            1.0,
        );
        assert!(hit.is_some());
        assert!(pos[0] <= 14.0 + 1e-4, "pushed out: {}", pos[0]);
        assert!(vel[0] < 0.0, "normal velocity reversed: {}", vel[0]);
    }

    #[test]
    fn scored_ball_falls_to_the_bin_bottom_before_finishing() {
        let (width, height) = VIEWPORT;
        let mut engine = ThrowEngine::with_bin(BIN_X);
        engine.bin_y = 0.5;
        engine.phase = ThrowPhase::Flying;
        let layout = bin_layout(engine.bin_x, engine.bin_y, width, height);
        engine.ball = [layout.cx / width, (layout.mouth_y - 2.0) / height];
        engine.velocity = [0.0, 0.6];
        let radius = ball_diameter(width, height) * 0.5;
        let wall = (layout.body_w * 0.14).clamp(6.0, 16.0);
        let bottom_y = layout.mouth_y + layout.body_h - wall - radius;
        let mut entered_at = None;
        let mut scored_at = None;
        for frame in 0..120 {
            engine.step(1.0 / 60.0, VIEWPORT);
            let cues = engine.take_cues();
            if entered_at.is_none() && cues.iter().any(|cue| cue.kind == ThrowCueKind::BinEntry) {
                entered_at = Some(frame);
                assert_eq!(
                    engine.phase,
                    ThrowPhase::Flying,
                    "still falling inside the bin"
                );
                assert_eq!(engine.outcome, Some(ThrowOutcome::Scored));
                assert!(
                    engine.ball[1] * height > layout.mouth_y
                        && engine.ball[1] * height < bottom_y - 5.0,
                    "ball is between the mouth and bottom: {}",
                    engine.ball[1] * height
                );
            }
            if engine.phase == ThrowPhase::Scored {
                scored_at = Some(frame);
                assert_eq!(engine.outcome, Some(ThrowOutcome::Scored));
                assert!(
                    cues.iter().any(|cue| cue.kind == ThrowCueKind::BinBottom),
                    "bottom impact cue"
                );
                assert!(
                    (engine.ball[1] * height - bottom_y).abs() < 1.5,
                    "ball at bottom: {} vs {bottom_y}",
                    engine.ball[1] * height
                );
                assert_eq!(engine.velocity, [0.0, 0.0]);
                break;
            }
        }
        let entered_at = entered_at.expect("the ball entered the bin");
        let scored_at = scored_at.expect("the ball reached the bin bottom");
        assert!(
            scored_at > entered_at + 1,
            "ball falls before finishing ({entered_at} -> {scored_at})"
        );
    }

    #[test]
    fn missed_throw_emits_surface_bounce_cues() {
        let mut engine = ThrowEngine::with_bin(BIN_X);
        assert!(swipe(&mut engine, 0.0, -0.18));
        let mut bounces = 0;
        for _ in 0..400 {
            if engine.phase != ThrowPhase::Flying {
                break;
            }
            engine.step(1.0 / 60.0, VIEWPORT);
            bounces += engine
                .take_cues()
                .iter()
                .filter(|cue| cue.kind == ThrowCueKind::Surface)
                .count();
        }
        assert_eq!(engine.phase, ThrowPhase::Ready);
        assert!(bounces >= 1, "the settling miss bounced {bounces} times");
    }

    #[test]
    fn aiming_shows_a_preview_and_abort_returns_to_ready() {
        let mut engine = ThrowEngine::with_bin(BIN_X);
        assert!(engine.preview_path(VIEWPORT).is_empty());
        engine.begin_drag(0.5, 0.6);
        assert_eq!(engine.phase, ThrowPhase::Aiming);
        engine.update_drag(0.53, 0.2);
        assert!(engine.aim_velocity().is_some());
        assert!(!engine.preview_path(VIEWPORT).is_empty());
        assert_eq!(engine.drag_point(), Some([0.53, 0.2]));
        engine.abort_drag();
        assert_eq!(engine.phase, ThrowPhase::Ready);
        assert!(engine.preview_path(VIEWPORT).is_empty());
    }
}
