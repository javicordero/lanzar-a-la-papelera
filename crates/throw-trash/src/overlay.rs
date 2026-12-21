use std::cell::Cell;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rune::{
    AppHandle, AudioClip, AudioClipPlayer, Availability, Cx, Drag, El, Key, KeyEvent, OverlayInput,
    OverlayOptions, OverlayPlacement, OverlaySpec, Phase, Pixels, PointerPress, SurfaceFit, Tx,
    WaylandLayer, col, el, row,
};
use throw_trash_core::i18n::{Locale, text};
use throw_trash_core::{
    SCORE_HOLD, ThrowCue, ThrowCueKind, ThrowEngine, ThrowOutcome, ThrowPhase, ball_diameter,
    bin_layout,
};

use crate::theme::{self, Appearance};
use crate::ui::{Ink, glyph, icons, txt};

thread_local! {
    static BALL: Pixels = artwork(include_bytes!("../../../assets/throw/paper.png"));
    static INTERIOR: Pixels = artwork(include_bytes!("../../../assets/throw/interior.png"));
    static BIN: Pixels = artwork(include_bytes!("../../../assets/throw/basket.png"));
    static BIN_PAPERS: [Pixels; BIN_PAPER_COLORS.len()] = decorative_papers();
}

/// Tints for the crumpled paper balls already lying at the bottom of the bin.
const BIN_PAPER_COLORS: [[f32; 3]; 5] = [
    [1.00, 0.53, 0.46], // coral
    [0.42, 0.90, 0.74], // mint
    [1.00, 0.80, 0.38], // butter
    [0.66, 0.56, 1.00], // lavender
    [0.42, 0.70, 1.00], // sky
];

fn artwork(bytes: &[u8]) -> Pixels {
    let (w, h, rgba) = rune::image::png_rgba_bytes(bytes).expect("bundled throw artwork");
    Pixels::from_rgba(w, h, rgba)
}

/// Recolour the paper texture while keeping its creases and highlights.
fn tinted_paper(width: u32, height: u32, rgba: &[u8], color: [f32; 3]) -> Pixels {
    let mut tinted = Vec::with_capacity(rgba.len());
    for pixel in rgba.as_chunks::<4>().0 {
        let r = f32::from(pixel[0]) / 255.0;
        let g = f32::from(pixel[1]) / 255.0;
        let b = f32::from(pixel[2]) / 255.0;
        let lum = 0.299 * r + 0.587 * g + 0.114 * b;
        // Keep the shadows cool and let the raised folds catch white light.
        let shade = 0.13 + 0.94 * lum;
        let highlight = 0.38 * smoothstep(0.74, 1.0, lum);
        let channel = |c: f32| ((c * shade + (1.0 - c) * highlight).min(1.0) * 255.0).round() as u8;
        tinted.extend_from_slice(&[
            channel(color[0]),
            channel(color[1]),
            channel(color[2]),
            pixel[3],
        ]);
    }
    Pixels::from_rgba(width, height, tinted)
}

fn decorative_papers() -> [Pixels; BIN_PAPER_COLORS.len()] {
    let textures = [
        &include_bytes!("../../../assets/throw/fold.png")[..],
        &include_bytes!("../../../assets/throw/scrap.png")[..],
    ]
    .map(|bytes| rune::image::png_rgba_bytes(bytes).expect("bundled throw artwork"));
    std::array::from_fn(|index| {
        let (w, h, rgba) = &textures[index % textures.len()];
        tinted_paper(*w, *h, rgba, BIN_PAPER_COLORS[index])
    })
}
/// Duration of the actual-icon-to-paper-ball intro.
pub const INTRO_DURATION: f32 = 1.32;
const INTRO_BALL_SPIN: f32 = 1.15;

fn load_sound_player(bytes: &[u8]) -> Option<AudioClipPlayer> {
    let clip = AudioClip::from_wav_bytes(bytes).ok()?;
    AudioClipPlayer::open(clip).ok()
}

/// One-shot players for the paper throw sound effects.
struct SfxPlayers {
    crumple: Option<AudioClipPlayer>,
    whoosh: Option<AudioClipPlayer>,
    bounce: Option<AudioClipPlayer>,
    rim: Option<AudioClipPlayer>,
    bin_entry: Option<AudioClipPlayer>,
    bin_bottom: Option<AudioClipPlayer>,
}

impl SfxPlayers {
    fn open() -> Self {
        Self {
            crumple: load_sound_player(&include_bytes!("../../../assets/throw/crumple.wav")[..]),
            whoosh: load_sound_player(&include_bytes!("../../../assets/throw/whoosh.wav")[..]),
            bounce: load_sound_player(&include_bytes!("../../../assets/throw/bounce.wav")[..]),
            rim: load_sound_player(&include_bytes!("../../../assets/throw/rim.wav")[..]),
            bin_entry: load_sound_player(
                &include_bytes!("../../../assets/throw/bin-entry.wav")[..],
            ),
            bin_bottom: load_sound_player(
                &include_bytes!("../../../assets/throw/bin-bottom.wav")[..],
            ),
        }
    }

    fn players(&self) -> [&Option<AudioClipPlayer>; 6] {
        [
            &self.crumple,
            &self.whoosh,
            &self.bounce,
            &self.rim,
            &self.bin_entry,
            &self.bin_bottom,
        ]
    }

    fn stop_all(&self) {
        for player in self.players().into_iter().flatten() {
            player.stop();
        }
    }

    fn replay(player: &Option<AudioClipPlayer>, volume: f32) {
        if let Some(player) = player {
            player.stop();
            player.set_volume(volume.clamp(0.0, 1.0));
            player.play();
        }
    }

    fn play_cues(&self, cues: Vec<ThrowCue>) {
        for cue in cues {
            match cue.kind {
                ThrowCueKind::Surface => {
                    Self::replay(&self.bounce, (cue.speed / 900.0).clamp(0.28, 1.0));
                }
                ThrowCueKind::Rim => {
                    Self::replay(&self.rim, (cue.speed / 700.0).clamp(0.55, 1.0));
                }
                ThrowCueKind::BinWall => {
                    Self::replay(&self.rim, (cue.speed / 1100.0).clamp(0.25, 0.62));
                }
                ThrowCueKind::BinEntry => Self::replay(&self.bin_entry, 1.0),
                ThrowCueKind::BinBottom => Self::replay(&self.bin_bottom, 1.0),
            }
        }
    }
}

/// Lazily opened overlay sound effects; previews and tests keep it absent.
#[derive(Default)]
struct ThrowSfx {
    players: Option<SfxPlayers>,
}

impl ThrowSfx {
    fn start_intro(&mut self) {
        let players = self.players.get_or_insert_with(SfxPlayers::open);
        players.stop_all();
        SfxPlayers::replay(&players.crumple, 1.0);
    }

    fn play_whoosh(&self) {
        if let Some(players) = &self.players {
            SfxPlayers::replay(&players.whoosh, 1.0);
        }
    }

    fn play_cues(&self, cues: Vec<ThrowCue>) {
        if let Some(players) = &self.players {
            players.play_cues(cues);
        }
    }

    fn stop_all(&self) {
        if let Some(players) = &self.players {
            players.stop_all();
        }
    }
}

/// Live state of the overlay surface.
pub struct ThrowGame {
    engine: ThrowEngine,
    appearance: Appearance,
    /// Normalised anchor of the file/folder that opened the overlay.
    origin: [f32; 2],
    file_icon: Option<Pixels>,
    target_is_dir: bool,
    locale: Locale,
    outcome: Arc<Mutex<Option<ThrowOutcome>>>,
    app: Option<AppHandle<()>>,
    clock: Option<f64>,
    result_since: Option<f64>,
    result_age: f32,
    reported: bool,
    sfx: Option<ThrowSfx>,
    viewport: Cell<(f32, f32)>,
}

impl ThrowGame {
    pub fn new(
        appearance: Appearance,
        anchor: [f32; 2],
        file_icon: Option<Pixels>,
        target_is_dir: bool,
        locale: Locale,
        outcome: Arc<Mutex<Option<ThrowOutcome>>>,
    ) -> Self {
        let mut engine = ThrowEngine::new();
        engine.next_layout();
        engine.start_intro();
        Self {
            engine,
            appearance,
            origin: [anchor[0].clamp(0.05, 0.95), anchor[1].clamp(0.05, 0.95)],
            file_icon,
            target_is_dir,
            locale,
            outcome,
            app: None,
            clock: None,
            result_since: None,
            result_age: 0.0,
            reported: false,
            sfx: None,
            viewport: Cell::new((1200.0, 800.0)),
        }
    }

    fn start_audio(&mut self) {
        let sfx = self.sfx.get_or_insert_with(ThrowSfx::default);
        sfx.start_intro();
    }

    fn report(&mut self, outcome: ThrowOutcome) {
        if self.reported {
            return;
        }
        self.reported = true;
        if let Ok(mut slot) = self.outcome.lock() {
            *slot = Some(outcome);
        }
        if let Some(app) = &self.app {
            app.quit();
        }
    }

    fn cancel(&mut self) {
        if self.engine.outcome.is_some() || self.reported {
            return;
        }
        if let Some(sfx) = &self.sfx {
            sfx.stop_all();
        }
        self.engine.phase = ThrowPhase::Done;
        self.report(ThrowOutcome::Cancelled);
    }

    #[cfg(test)]
    fn preview(appearance: Appearance, bin_x: f32) -> Self {
        Self {
            engine: ThrowEngine::with_bin(bin_x),
            appearance,
            origin: [0.5, 0.84],
            file_icon: None,
            target_is_dir: false,
            locale: Locale::En,
            outcome: Arc::new(Mutex::new(None)),
            app: None,
            clock: None,
            result_since: None,
            result_age: 0.0,
            reported: false,
            sfx: None,
            viewport: Cell::new((1200.0, 800.0)),
        }
    }
}

fn overlay_spec() -> OverlaySpec<ThrowGame> {
    OverlaySpec::new("throw-trash", (1.0, 1.0), view)
        .options(OverlayOptions {
            placement: Some(OverlayPlacement::FullScreen),
            display: rune::DisplayTarget::UnderPointer,
            input: OverlayInput::All,
            keys: rune::KeyPolicy::OnDemand,
            ..Default::default()
        })
        .wayland_layer(WaylandLayer::Overlay)
        .on_key(on_key)
        .poll(poll)
        .on_availability(on_availability)
}

pub fn create(app: &mut rune::App<()>, mut game: ThrowGame) -> rune::OverlayHandle<ThrowGame> {
    game.app = Some(app.handle());
    game.start_audio();
    app.overlay(overlay_spec(), game)
}

/// Interactive layer surfaces aren't supported by every Wayland compositor.
pub fn run_window(mut game: ThrowGame, real_selection: bool) {
    let mut spec = rune::AppSpec::new("Throw to Trash", (1024., 720.), || unreachable!(), view);
    spec.poll = Some(|game, now, tx| {
        let changed = poll(game, now, tx);
        if game.reported {
            tx.quit();
        }
        changed
    });
    spec.on_key = Some(on_key);
    game.start_audio();
    let mut app = rune::App::new(spec)
        .init(move || game)
        .transparent(true)
        .full_screen(true);
    if real_selection {
        app = app.args([]);
    }
    app.run();
}

fn on_availability(game: &mut ThrowGame, availability: Availability, _tx: &mut Tx) {
    if availability == Availability::Unavailable {
        eprintln!("throw-trash: overlay surface is unavailable on this desktop");
        if let Some(app) = &game.app {
            app.quit();
        }
    }
}

fn on_key(game: &mut ThrowGame, event: &KeyEvent, _tx: &mut Tx) -> bool {
    if event.key == Key::Escape {
        game.cancel();
        true
    } else {
        false
    }
}

fn on_secondary(game: &mut ThrowGame, _press: PointerPress, _tx: &mut Tx) {
    game.cancel();
}

fn on_drag(game: &mut ThrowGame, drag: &mut Drag, tx: &mut Tx) {
    if drag.cancelled() {
        if drag.escaped() {
            game.cancel();
        } else {
            game.engine.abort_drag();
        }
        return;
    }
    if drag.w <= 0.0 || drag.h <= 0.0 {
        return;
    }
    let x = drag.x / drag.w;
    let y = drag.y / drag.h;
    match drag.phase {
        Phase::Down => {
            if game.engine.phase == ThrowPhase::Ready {
                game.engine.begin_drag(x, y);
            }
        }
        Phase::Move => game.engine.update_drag(x, y),
        Phase::Up => {
            if game.engine.phase == ThrowPhase::Aiming {
                game.engine.update_drag(x, y);
                if game.engine.end_drag() {
                    if let Some(sfx) = &game.sfx {
                        sfx.play_whoosh();
                    }
                    game.clock = None;
                    tx.wake_after(Duration::ZERO);
                }
            }
        }
    }
}

fn frame_dt(game: &mut ThrowGame, now: f64) -> f32 {
    let dt = game
        .clock
        .map(|previous| (now - previous).clamp(0.0, 0.05) as f32)
        .unwrap_or(0.0);
    game.clock = Some(now);
    dt
}

fn poll(game: &mut ThrowGame, now: f64, tx: &mut Tx) -> bool {
    match game.engine.phase {
        ThrowPhase::Intro => {
            let dt = frame_dt(game, now);
            if dt > 0.0 {
                game.engine.advance_intro(dt);
            }
            tx.instant();
            if game.engine.phase == ThrowPhase::Intro {
                tx.wake_after(Duration::ZERO);
            } else {
                game.clock = None;
            }
            true
        }
        ThrowPhase::Flying => {
            let dt = frame_dt(game, now);
            let viewport = game.viewport.get();
            let viewport = if viewport.0 > 1.0 && viewport.1 > 1.0 {
                viewport
            } else {
                (1200.0, 800.0)
            };
            if dt > 0.0 {
                game.engine.step(dt, viewport);
                let cues = game.engine.take_cues();
                if let Some(sfx) = &game.sfx {
                    sfx.play_cues(cues);
                }
            }
            tx.instant();
            match game.engine.phase {
                ThrowPhase::Flying => {
                    tx.wake_after(Duration::ZERO);
                }
                ThrowPhase::Scored => {
                    game.result_since = Some(now);
                    game.result_age = 0.0;
                    game.clock = None;
                    tx.wake_after(Duration::ZERO);
                }
                ThrowPhase::Ready => {
                    // The ball settled after a miss; it stays on screen and can be
                    // thrown again. No frame is needed until the next input.
                    game.clock = None;
                }
                _ => game.clock = None,
            }
            true
        }
        ThrowPhase::Scored => {
            let Some(since) = game.result_since else {
                game.result_since = Some(now);
                game.result_age = 0.0;
                tx.instant();
                tx.wake_after(Duration::ZERO);
                return true;
            };
            game.result_age = (now - since).max(0.0) as f32;
            if now - since >= SCORE_HOLD {
                if !game.reported {
                    game.report(ThrowOutcome::Scored);
                }
                false
            } else {
                tx.instant();
                tx.wake_after(Duration::ZERO);
                true
            }
        }
        _ => false,
    }
}

fn ease_in_cubic(t: f32) -> f32 {
    t * t * t
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Overlay root view.
fn view(game: &ThrowGame, cx: &mut Cx<ThrowGame>) -> El {
    let p = game.appearance.palette();
    let (width, height) = cx.window_size();
    let width = width.max(1.0);
    let height = height.max(1.0);
    game.viewport.set((width, height));
    let paper = match game.appearance {
        Appearance::Dark => p.text_primary,
        Appearance::Light => p.surface_overlay,
    };
    let ball_d = ball_diameter(width, height);

    let mut root = el()
        .key("throw/root")
        .w_full()
        .h_full()
        .hit()
        .role("group")
        .label(text(game.locale, "overlay.title"))
        .on_drag(on_drag)
        .touch_drags_at_once()
        .on_secondary_press(on_secondary);

    let bin_in_front = game.engine.inside_bin || game.engine.phase == ThrowPhase::Scored;
    root = root.child(bin_papers_view(game, width, height));
    if !bin_in_front {
        root = root.child(bin_view(game, width, height));
    }

    let trail_len = game.engine.trail.len();
    for (index, point) in game.engine.trail.iter().enumerate() {
        let frac = (index + 1) as f32 / trail_len.max(1) as f32;
        let d = ball_d * (0.16 + 0.16 * frac);
        root = root.child(
            el().key(format!("throw/trail-{index}"))
                .pin(
                    Some(point[0] * width - d / 2.0),
                    Some(point[1] * height - d / 2.0),
                    None,
                    None,
                )
                .size(d, d)
                .radius(d / 2.0)
                .fill(paper.ink().alpha(0.08 + 0.22 * frac)),
        );
    }

    if game.engine.phase == ThrowPhase::Aiming {
        let points = game.engine.preview_path((width, height));
        let count = points.len();
        for (index, point) in points.iter().enumerate() {
            let frac = (index + 1) as f32 / count.max(1) as f32;
            let d = 4.0 + 4.0 * frac;
            root = root.child(
                el().key(format!("throw/aim-{index}"))
                    .pin(
                        Some(point[0] * width - d / 2.0),
                        Some(point[1] * height - d / 2.0),
                        None,
                        None,
                    )
                    .size(d, d)
                    .radius(d / 2.0)
                    .fill(p.accent.ink().alpha(0.22 + 0.55 * frac)),
            );
        }
        if let Some(point) = game.engine.drag_point() {
            let px = point[0] * width;
            let py = point[1] * height;
            root = root.child(
                el().key("throw/aim-point")
                    .pin(Some(px - 9.0), Some(py - 9.0), None, None)
                    .size(18.0, 18.0)
                    .radius(9.0)
                    .border(2.0, p.accent.ink().alpha(0.7)),
            );
        }
    }

    if matches!(game.engine.phase, ThrowPhase::Ready | ThrowPhase::Aiming) {
        let shadow_w = ball_d * 0.95;
        root = root.child(
            el().key("throw/ball-shadow")
                .pin(
                    Some(game.engine.ball[0] * width - shadow_w / 2.0),
                    Some(game.engine.ball[1] * height + ball_d * 0.38),
                    None,
                    None,
                )
                .size(shadow_w, ball_d * 0.2)
                .radius(ball_d * 0.1)
                .fill(p.shadow.ink().alpha(0.32)),
        );
    }

    if game.engine.phase == ThrowPhase::Intro {
        root = root.child(intro_scene(game, width, height, ball_d));
    } else if matches!(
        game.engine.phase,
        ThrowPhase::Ready | ThrowPhase::Aiming | ThrowPhase::Flying | ThrowPhase::Scored
    ) {
        root = root.child(ball_shape(
            game.engine.ball,
            (width, height),
            ball_d,
            game.engine.spin,
            1.0,
        ));
    }

    // Once the ball passes the rim, the mesh basket is drawn in front of it so
    // the paper ball visibly falls to the bottom inside the bin.
    if bin_in_front {
        root = root.child(bin_view(game, width, height));
    }

    // Minimal chrome: only the exit button and its Esc hint, above the playfield.
    if matches!(
        game.engine.phase,
        ThrowPhase::Intro | ThrowPhase::Ready | ThrowPhase::Aiming | ThrowPhase::Flying
    ) && !game.engine.inside_bin
    {
        root = root.child(exit_controls(width, p, game.locale));
    }

    root
}

fn intro_scene(game: &ThrowGame, width: f32, height: f32, d: f32) -> El {
    let t = (game.engine.intro_t / INTRO_DURATION).clamp(0.0, 1.0);
    let ax = game.origin[0] * width;
    let ay = game.origin[1] * height;
    let mut scene = el()
        .key("throw/intro")
        .pin(Some(0.0), Some(0.0), None, None)
        .size(width, height);

    let icon_size = (height * 0.13).clamp(64.0, 120.0).min(width * 0.18);
    let appear = ease_out_cubic((t / 0.15).min(1.0));
    let crush = ease_in_cubic(((t - 0.14) / 0.50).clamp(0.0, 1.0));
    let squash = (t * 38.0).sin() * crush * (1.0 - crush);
    let scale_x = (0.82 + 0.18 * appear) * (1.0 - 0.88 * crush) * (1.0 + 0.18 * squash);
    let scale_y = (0.82 + 0.18 * appear) * (1.0 - 0.88 * crush) * (1.0 - 0.12 * squash);
    let icon_alpha = if t > 0.62 {
        (1.0 - smoothstep(0.62, 0.78, t)).clamp(0.0, 1.0)
    } else {
        appear
    };
    if icon_alpha > 0.01 && scale_x > 0.02 {
        let p = game.appearance.palette();
        let art = if let Some(pixels) = &game.file_icon {
            el().size(icon_size, icon_size)
                .pixels_fit(pixels, SurfaceFit::Fit)
        } else if game.target_is_dir {
            el().size(icon_size, icon_size).center().child(glyph(
                &icons::FOLDER_SOLID,
                icon_size,
                p.accent.ink(),
            ))
        } else {
            el().size(icon_size, icon_size)
                .center()
                .radius(12.0)
                .fill(p.surface_overlay.ink().alpha(0.96))
                .border(1.5, p.border.ink())
                .child(glyph(
                    &icons::DOCUMENT,
                    icon_size * 0.62,
                    p.text_primary.ink(),
                ))
        };
        let rotation = crush * std::f32::consts::TAU * 1.55 + squash * 0.25;
        scene = scene.child(
            el().key("throw/source-icon")
                .pin(
                    Some(ax - icon_size / 2.0),
                    Some(ay - icon_size / 2.0),
                    None,
                    None,
                )
                .size(icon_size, icon_size)
                .rotate(rotation)
                .origin(0.5, 0.5)
                .scale_xy(scale_x, scale_y)
                .opacity(icon_alpha)
                .child(el().size(icon_size, icon_size).center().child(art)),
        );
    }

    if t > 0.28 {
        let travel = smoothstep(0.40, 1.0, t);
        let arc = (std::f32::consts::PI * travel).sin();
        let dest = game.engine.ball;
        let center = [
            (ax / width) * (1.0 - travel) + dest[0] * travel,
            (ay / height) * (1.0 - travel) + dest[1] * travel
                - arc * (ay / height * 0.40).clamp(0.0, 0.10),
        ];
        let seed = (icon_size / d * 0.72).clamp(0.28, 1.0);
        let scale = seed + (1.0 - seed) * smoothstep(0.34, 0.72, t) + 0.07 * arc;
        scene = scene.child(ball_shape(
            center,
            (width, height),
            d,
            INTRO_BALL_SPIN * travel,
            scale,
        ));
    }
    scene
}

fn exit_controls(width: f32, p: &theme::Palette, locale: Locale) -> El {
    let controls_w = 260.0_f32.min((width - 16.0).max(140.0));
    let left = ((width - controls_w) / 2.0).max(0.0);
    col()
        .key("throw/exit-controls")
        .pin(Some(left), Some(20.0), None, None)
        .w(controls_w)
        .items_center()
        .gap(6.0)
        .child(
            row()
                .key("throw/exit")
                .size(34.0, 34.0)
                .center()
                .radius(theme::RADIUS_PILL)
                .focusable(true)
                .role("button")
                .label(text(locale, "overlay.exit"))
                .fill(p.surface_overlay.ink().alpha(0.92))
                .border(1.0, p.border.ink())
                .focus_ring(2.0, 1.0, p.focus_ring.ink())
                .hover_fill(p.surface_hover.ink())
                .press_fill(p.surface_active.ink())
                .on_press(|game: &mut ThrowGame, _: &mut Tx| game.cancel())
                .child(glyph(&icons::CLOSE, 14.0, p.text_primary.ink())),
        )
        .child(
            row()
                .h(22.0)
                .px(9.0)
                .center()
                .radius(theme::RADIUS_PILL)
                .fill(p.surface_overlay.ink().alpha(0.86))
                .border(1.0, p.border.ink())
                .child(
                    txt(
                        text(locale, "overlay.exit_hint"),
                        theme::TYPE_MICRO,
                        p.text_secondary.ink(),
                    )
                    .key("throw/exit-hint"),
                ),
        )
}

fn bin_wobble(game: &ThrowGame) -> f32 {
    if game.engine.phase == ThrowPhase::Scored {
        (game.result_age * 28.0).sin() * (-game.result_age * 4.5).exp() * 0.14
    } else {
        0.0
    }
}

fn bin_view(game: &ThrowGame, width: f32, height: f32) -> El {
    let layout = bin_layout(game.engine.bin_x, game.engine.bin_y, width, height);
    let scale = layout.bin_w / 140.0;
    let side = 200.0 * scale;
    let left = layout.cx - 100.0 * scale;
    let top = layout.mouth_y - 30.0 * scale;
    BIN.with(|img| el().size(side, side).pixels_fit(img, SurfaceFit::Fit))
        .key("throw/bin")
        .pin(Some(left), Some(top), None, None)
        .rotate(bin_wobble(game))
        .origin(0.5, 0.84)
}

/// Upper resting point for a circle of radius `radius` on top of two other circles.
fn rest_on_pair(a: [f32; 3], b: [f32; 3], radius: f32) -> [f32; 2] {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let distance = (dx * dx + dy * dy).sqrt().max(1e-4);
    let ra = a[2] + radius;
    let rb = b[2] + radius;
    let along = (ra * ra - rb * rb + distance * distance) / (2.0 * distance);
    let height = (ra * ra - along * along).max(0.0).sqrt();
    let mid_x = a[0] + along * dx / distance;
    let mid_y = a[1] + along * dy / distance;
    let first = [
        mid_x - height * dy / distance,
        mid_y + height * dx / distance,
    ];
    let second = [
        mid_x + height * dy / distance,
        mid_y - height * dx / distance,
    ];
    if first[1] <= second[1] { first } else { second }
}

/// Decorative crumpled paper balls already piled at the bottom of the bin:
/// (tint index, centre x, centre y, diameter, spin).
fn bin_decor_balls(
    layout: &throw_trash_core::BinLayout,
    ball_d: f32,
) -> [(usize, f32, f32, f32, f32); 5] {
    let wall = (layout.body_w * 0.14).clamp(6.0, 16.0);
    let inner_left = layout.cx - layout.body_w * 0.5 + wall;
    let inner_w = (layout.body_w - 2.0 * wall).max(1.0);
    let floor_y = layout.mouth_y + layout.body_h - wall;

    let r_a = ball_d * 0.335;
    let r_b = ball_d * 0.30;
    let r_c = ball_d * 0.26;
    let r_d = ball_d * 0.19;
    let r_e = ball_d * 0.18;

    let a = [inner_left + inner_w * 0.28, floor_y - r_a, r_a];
    let b = [inner_left + inner_w * 0.73, floor_y - r_b, r_b];
    let c = rest_on_pair(a, b, r_c);
    let d = rest_on_pair(a, [c[0], c[1], r_c], r_d);
    let e = rest_on_pair(b, [c[0], c[1], r_c], r_e);

    [
        (0, a[0], a[1], r_a * 2.0, -0.28),
        (1, b[0], b[1], r_b * 2.0, 0.38),
        (2, c[0], c[1], r_c * 2.0, -0.10),
        (3, d[0], d[1], r_d * 2.0, 0.49),
        (4, e[0], e[1], r_e * 2.0, -0.45),
    ]
}

fn bin_papers_view(game: &ThrowGame, width: f32, height: f32) -> El {
    let layout = bin_layout(game.engine.bin_x, game.engine.bin_y, width, height);
    let scale = layout.bin_w / 140.0;
    let side = 200.0 * scale;
    let left = layout.cx - 100.0 * scale;
    let top = layout.mouth_y - 30.0 * scale;
    let mut stack = el()
        .key("throw/bin-papers")
        .size(side, side)
        .pin(Some(left), Some(top), None, None)
        .rotate(bin_wobble(game))
        .origin(0.5, 0.84);
    // The rear rim stays behind the descending ball, even as the front
    // mesh moves above it in paint order.
    stack = stack.child(INTERIOR.with(|img| {
        el().key("throw/interior")
            .size(side, side)
            .pin(Some(0.0), Some(0.0), None, None)
            .pixels_fit(img, SurfaceFit::Fit)
    }));
    for (index, (tint, x, y, diameter, spin)) in
        bin_decor_balls(&layout, ball_diameter(width, height))
            .into_iter()
            .enumerate()
    {
        let local_left = x - left - diameter * 0.5;
        let local_top = y - top - diameter * 0.5;
        let paper = BIN_PAPERS
            .with(|papers| {
                el().size(diameter, diameter)
                    .pixels_fit(&papers[tint], SurfaceFit::Fit)
            })
            .key(format!("throw/bin-paper-{index}"))
            .pin(Some(local_left), Some(local_top), None, None)
            .rotate(spin)
            .origin(0.5, 0.5);
        stack = stack.child(paper);
    }
    stack
}

fn ball_shape(center: [f32; 2], viewport: (f32, f32), ball_d: f32, spin: f32, scale: f32) -> El {
    let (width, height) = viewport;
    let left = center[0] * width - ball_d / 2.0;
    let top = center[1] * height - ball_d / 2.0;
    BALL.with(|img| el().size(ball_d, ball_d).pixels_fit(img, SurfaceFit::Fit))
        .key("throw/ball")
        .pin(Some(left), Some(top), None, None)
        .rotate(spin)
        .origin(0.5, 0.5)
        .scale(scale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};
    use throw_trash_core::BIN_X;

    fn element_center(rt: &Runtime<ThrowGame>, key: &str) -> (f32, f32) {
        let element = rt
            .elements()
            .into_iter()
            .find(|element| element.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("missing {key}"));
        let [x, y, w, h] = element.target;
        (x + w / 2.0, y + h / 2.0)
    }

    #[test]
    fn overlay_chrome_is_only_the_centered_exit_button_and_esc_hint() {
        let game = ThrowGame::preview(Appearance::Dark, BIN_X);
        let mut rt = Runtime::new(game, view, (1200.0, 800.0), Env::new(true, 1.0));
        let _ = rt.frame(0.0);
        for key in [
            "throw/root",
            "throw/exit-controls",
            "throw/exit",
            "throw/exit-hint",
            "throw/bin",
            "throw/ball",
        ] {
            assert!(rt.find(key).is_some(), "missing {key}");
        }
        for key in [
            "throw/hud",
            "throw/title",
            "throw/target",
            "throw/hint",
            "throw/cancel",
            "throw/retry",
            "throw/result",
        ] {
            assert!(rt.find(key).is_none(), "unexpected chrome {key}");
        }
        let (bx, by) = element_center(&rt, "throw/exit");
        let (hx, hy) = element_center(&rt, "throw/exit-hint");
        assert!((bx - 600.0).abs() < 1.0, "exit button centered: {bx}");
        assert!((hx - 600.0).abs() < 1.0, "hint centered: {hx}");
        assert!(hy > by, "hint sits below the button: {by} -> {hy}");
    }

    #[test]
    fn intro_shows_the_source_icon_then_the_ball_travels_to_the_launch_point() {
        let mut game = ThrowGame::preview(Appearance::Light, BIN_X);
        game.origin = [0.22, 0.3];
        game.target_is_dir = true;
        game.engine.start_intro();
        game.engine.intro_t = 0.2;
        let mut rt = Runtime::new(game, view, (1200.0, 800.0), Env::new(true, 1.0));
        let _ = rt.frame(0.0);
        let (x, y) = element_center(&rt, "throw/source-icon");
        assert!(
            (x - 264.0).abs() < 1.0 && (y - 240.0).abs() < 1.0,
            "origin icon at anchor: {x} {y}"
        );
        rt.update(|s, tx| {
            s.engine.intro_t = INTRO_DURATION * 0.72;
            tx.instant();
        });
        let _ = rt.frame(0.1);
        assert!(rt.find("throw/ball").is_some());
        rt.update(|s, tx| {
            s.engine.intro_t = INTRO_DURATION;
            s.engine.advance_intro(0.01);
            tx.instant();
        });
        let _ = rt.frame(0.2);
        assert_eq!(rt.state.engine.phase, ThrowPhase::Ready);
        let (x, y) = element_center(&rt, "throw/ball");
        let [bx, by] = rt.state.engine.ball;
        assert!((x - bx * 1200.0).abs() < 1.0 && (y - by * 800.0).abs() < 1.0);
    }

    #[test]
    fn escape_key_cancels_and_records_outcome_once() {
        let mut game = ThrowGame::preview(Appearance::Dark, BIN_X);
        let mut tx = Tx::default();
        let event = KeyEvent {
            key: Key::Escape,
            mods: rune::Mods::NONE,
        };
        assert!(on_key(&mut game, &event, &mut tx));
        assert_eq!(game.engine.phase, ThrowPhase::Done);
        assert_eq!(*game.outcome.lock().unwrap(), Some(ThrowOutcome::Cancelled));
    }

    #[test]
    fn overlay_view_renders_aim_preview_and_no_result_card_when_scored() {
        let mut game = ThrowGame::preview(Appearance::Light, BIN_X);
        game.engine.begin_drag(0.5, 0.6);
        game.engine.update_drag(0.53, 0.2);
        let mut rt = Runtime::new(game, view, (1200.0, 800.0), Env::new(true, 1.0));
        let _ = rt.frame(0.0);
        assert!(rt.find("throw/aim-0").is_some());
        assert!(rt.find("throw/aim-point").is_some());

        let mut game = ThrowGame::preview(Appearance::Dark, BIN_X);
        game.engine.phase = ThrowPhase::Scored;
        game.engine.outcome = Some(ThrowOutcome::Scored);
        game.result_age = 0.1;
        let mut rt = Runtime::new(game, view, (1200.0, 800.0), Env::new(true, 1.0));
        let _ = rt.frame(0.0);
        assert!(rt.find("throw/result").is_none());
        assert!(rt.find("throw/hud").is_none());
        assert!(rt.find("throw/ball").is_some());
        assert!(rt.find("throw/bin").is_some());
        assert!(rt.find("throw/exit").is_none());
    }

    #[test]
    fn bin_starts_with_a_pile_of_colourful_paper_balls() {
        let game = ThrowGame::preview(Appearance::Dark, BIN_X);
        let mut rt = Runtime::new(game, view, (1200.0, 800.0), Env::new(true, 1.0));
        let _ = rt.frame(0.0);
        let layout = bin_layout(BIN_X, throw_trash_core::BIN_MOUTH_Y, 1200.0, 800.0);
        let mut sizes = Vec::new();
        for index in 0..5 {
            let key = format!("throw/bin-paper-{index}");
            let element = rt
                .elements()
                .into_iter()
                .find(|element| element.key.as_deref() == Some(key.as_str()))
                .unwrap_or_else(|| panic!("missing {key}"));
            let [_, _, width, _] = element.target;
            sizes.push(width);
            let (x, y) = element_center(&rt, &key);
            assert!(
                (x - layout.cx).abs() < layout.body_w * 0.5,
                "{key} inside bin horizontally: {x}"
            );
            assert!(
                y > layout.mouth_y && y < layout.mouth_y + layout.body_h,
                "{key} inside bin body: {y}"
            );
        }
        sizes.sort_by(f32::total_cmp);
        for pair in sizes.windows(2) {
            assert!(pair[1] > pair[0] + 1.0, "varied sizes: {sizes:?}");
        }
        for (index, color) in BIN_PAPER_COLORS.iter().enumerate() {
            for other in BIN_PAPER_COLORS.iter().skip(index + 1) {
                assert_ne!(color, other);
            }
        }
        let keys: Vec<_> = rt
            .elements()
            .into_iter()
            .filter_map(|element| element.key)
            .collect();
        let papers = keys
            .iter()
            .position(|key| key == "throw/bin-papers")
            .expect("paper pile mounted");
        let bin = keys
            .iter()
            .position(|key| key == "throw/bin")
            .expect("bin mounted");
        assert!(papers < bin, "papers sit behind the mesh: {keys:?}");
    }

    #[test]
    fn falling_ball_is_between_the_rear_rim_and_front_mesh() {
        let mut game = ThrowGame::preview(Appearance::Dark, BIN_X);
        game.engine.phase = ThrowPhase::Flying;
        game.engine.inside_bin = true;
        let mut rt = Runtime::new(game, view, (1200.0, 800.0), Env::new(true, 1.0));
        let _ = rt.frame(0.0);
        let elements = rt.elements();
        let depth = |key: &str| {
            elements
                .iter()
                .position(|el| el.key.as_deref() == Some(key))
                .unwrap()
        };
        assert!(depth("throw/interior") < depth("throw/bin-paper-0"));
        assert!(depth("throw/bin-paper-0") < depth("throw/ball"));
        assert!(depth("throw/ball") < depth("throw/bin"));
    }

    #[test]
    fn cancelling_cannot_stop_a_ball_already_inside_the_bin() {
        let mut game = ThrowGame::preview(Appearance::Dark, BIN_X);
        game.engine.phase = ThrowPhase::Flying;
        game.engine.inside_bin = true;
        game.engine.outcome = Some(ThrowOutcome::Scored);
        game.cancel();
        assert_eq!(*game.outcome.lock().unwrap(), None);
        assert_eq!(game.engine.phase, ThrowPhase::Flying);
    }

    #[test]
    fn bundled_throw_sounds_decode() {
        for bytes in [
            &include_bytes!("../../../assets/throw/crumple.wav")[..],
            &include_bytes!("../../../assets/throw/whoosh.wav")[..],
            &include_bytes!("../../../assets/throw/bounce.wav")[..],
            &include_bytes!("../../../assets/throw/rim.wav")[..],
            &include_bytes!("../../../assets/throw/bin-entry.wav")[..],
            &include_bytes!("../../../assets/throw/bin-bottom.wav")[..],
        ] {
            let clip = AudioClip::from_wav_bytes(bytes).expect("bundled throw sound");
            assert_eq!(clip.sample_rate(), 48_000);
            assert_eq!(clip.channels(), 2);
            assert!(clip.duration().as_millis() >= 150);
        }
    }

    #[test]
    fn scored_poll_delivers_the_scored_outcome_after_the_hold() {
        let mut game = ThrowGame::preview(Appearance::Dark, BIN_X);
        game.engine.phase = ThrowPhase::Scored;
        game.engine.outcome = Some(ThrowOutcome::Scored);
        let mut tx = Tx::default();
        assert!(poll(&mut game, 10.0, &mut tx));
        assert_eq!(*game.outcome.lock().unwrap(), None);
        assert!(!poll(&mut game, 10.0 + SCORE_HOLD + 0.01, &mut tx));
        assert_eq!(*game.outcome.lock().unwrap(), Some(ThrowOutcome::Scored));
    }

    #[test]
    fn headless_drag_launches_the_ball() {
        let game = ThrowGame::preview(Appearance::Dark, BIN_X);
        let mut rt = Runtime::new(game, view, (1200.0, 800.0), Env::new(true, 1.0));
        let _ = rt.frame(0.0);
        rt.pointer_move(600.0, 640.0);
        rt.pointer_down(600.0, 640.0);
        let _ = rt.frame(0.016);
        rt.pointer_move(640.0, 560.0);
        let _ = rt.frame(0.032);
        rt.pointer_move(700.0, 304.0);
        let _ = rt.frame(0.048);
        rt.pointer_up(700.0, 304.0);
        let _ = rt.frame(0.064);
        assert_eq!(rt.state.engine.phase, ThrowPhase::Flying);
        assert!(rt.state.engine.velocity[1] < 0.0);
    }

    #[test]
    fn headless_exit_button_reports_cancelled() {
        let game = ThrowGame::preview(Appearance::Dark, BIN_X);
        let mut rt = Runtime::new(game, view, (1200.0, 800.0), Env::new(true, 1.0));
        let _ = rt.frame(0.0);
        let (x, y) = element_center(&rt, "throw/exit");
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        let _ = rt.frame(0.016);
        rt.pointer_up(x, y);
        let _ = rt.frame(0.032);
        assert_eq!(
            *rt.state.outcome.lock().unwrap(),
            Some(ThrowOutcome::Cancelled)
        );
        assert_eq!(rt.state.engine.phase, ThrowPhase::Done);
    }
}
