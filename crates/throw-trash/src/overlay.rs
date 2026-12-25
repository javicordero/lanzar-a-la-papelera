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
    FileKind, INTRO_DURATION, SCORE_HOLD, ThrowCue, ThrowCueKind, ThrowEngine, ThrowOutcome,
    ThrowPhase, ball_diameter, bin_layout,
};

use crate::crumple::{self, Sheet};
use crate::theme::{self, Appearance};
use crate::ui::{Ink, glyph, icons, txt};

thread_local! {
    static INTERIOR: Pixels = artwork(include_bytes!("../../../assets/throw/interior.png"));
    static BIN: Pixels = artwork(include_bytes!("../../../assets/throw/basket.png"));
    static BIN_PAPERS: [Pixels; BIN_PAPER_COLORS.len()] = decorative_papers();
}

/// Tints for the crumpled paper balls already lying at the bottom of the bin.
const BIN_PAPER_COLORS: [[f32; 3]; 8] = [
    [1.00, 0.53, 0.46], // coral
    [0.42, 0.90, 0.74], // mint
    [1.00, 0.80, 0.38], // butter
    [0.66, 0.56, 1.00], // lavender
    [0.42, 0.70, 1.00], // sky
    [1.00, 0.54, 0.76], // rose
    [0.72, 0.92, 0.42], // lime
    [1.00, 0.94, 0.79], // cream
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

/// The ball in the paper colour of what is being thrown away.
fn ball_artwork(kind: FileKind) -> Pixels {
    let bytes = include_bytes!("../../../assets/throw/paper.png");
    let Some(tint) = crumple::paper_tint(kind) else {
        return artwork(bytes);
    };
    let (w, h, rgba) = rune::image::png_rgba_bytes(bytes).expect("bundled throw artwork");
    tinted_paper(w, h, &rgba, tint)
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
const INTRO_BALL_SPIN: f32 = 1.15;
/// Seconds into the intro when the ball appears and the crumpled sheet clears.
const BALL_FADE: (f32, f32) = (0.72, 0.82);
const SHEET_FADE: (f32, f32) = (0.80, 0.92);

fn load_sound_player(bytes: &[u8]) -> Option<AudioClipPlayer> {
    let clip = AudioClip::from_wav_bytes(bytes).ok()?;
    AudioClipPlayer::open(clip).ok()
}

/// The crumple sound, played `rate` times faster and therefore higher.
fn load_crumple(rate: f32) -> Option<AudioClipPlayer> {
    let bytes = &include_bytes!("../../../assets/throw/crumple.wav")[..];
    AudioClipPlayer::open(pitched(&AudioClip::from_wav_bytes(bytes).ok()?, rate)?).ok()
}

fn pitched(clip: &AudioClip, rate: f32) -> Option<AudioClip> {
    let channels = usize::from(clip.channels());
    let samples = clip.samples();
    let last = (samples.len() / channels).checked_sub(1)?;
    let frames = (last as f32 / rate) as usize + 1;
    let mut out = Vec::with_capacity(frames * channels);
    for frame in 0..frames {
        let at = frame as f64 * f64::from(rate);
        let from = (at as usize).min(last);
        let to = (from + 1).min(last);
        let part = at.fract() as f32;
        for channel in 0..channels {
            let (a, b) = (
                samples[from * channels + channel],
                samples[to * channels + channel],
            );
            out.push(a + (b - a) * part);
        }
    }
    AudioClip::from_pcm_f32(clip.sample_rate(), clip.channels(), out).ok()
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
    fn open(kind: FileKind) -> Self {
        Self {
            crumple: load_crumple(crumple::crumple_pitch(kind)),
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
            const MASTER_GAIN: f32 = 0.8;
            player.set_volume(MASTER_GAIN * volume.clamp(0.0, 1.0));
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
    fn start_intro(&mut self, kind: FileKind) {
        let players = self.players.get_or_insert_with(|| SfxPlayers::open(kind));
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
    kind: FileKind,
    /// The file icon while it crumples.
    sheet: Sheet,
    /// The finished ball, in the same paper.
    ball_art: Pixels,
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
        file_icon: Option<(u32, u32, Vec<u8>)>,
        target_is_dir: bool,
        kind: FileKind,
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
            kind,
            sheet: Sheet::new(file_icon, target_is_dir, kind),
            ball_art: ball_artwork(kind),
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
        sfx.start_intro(self.kind);
    }

    /// Redraw the sheet for the current moment of the intro.
    fn crumple_sheet(&self) {
        let t = self.engine.intro_t;
        if t > SHEET_FADE.1 {
            return;
        }
        let (width, height) = self.viewport.get();
        // The ball artwork leaves a thin transparent margin.
        let ball = 0.96 * ball_diameter(width, height) / intro_icon_size(width, height);
        self.sheet.draw(crumple::progress(t), ball);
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
            kind: FileKind::Other,
            sheet: Sheet::new(None, false, FileKind::Other),
            ball_art: ball_artwork(FileKind::Other),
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
                game.crumple_sheet();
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
            &game.ball_art,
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

fn intro_icon_size(width: f32, height: f32) -> f32 {
    (height * 0.13).clamp(64.0, 120.0).min(width * 0.18)
}

fn intro_scene(game: &ThrowGame, width: f32, height: f32, d: f32) -> El {
    let t = game.engine.intro_t;
    let mut scene = el()
        .key("throw/intro")
        .pin(Some(0.0), Some(0.0), None, None)
        .size(width, height);

    let icon_size = intro_icon_size(width, height);
    let appear = ease_out_cubic((t / 0.15).min(1.0));
    let travel = smoothstep(0.80, INTRO_DURATION, t);
    let arc = (std::f32::consts::PI * travel).sin();
    let dest = game.engine.ball;
    let center = [
        game.origin[0] * (1.0 - travel) + dest[0] * travel,
        game.origin[1] * (1.0 - travel) + dest[1] * travel
            - arc * (game.origin[1] * 0.40).clamp(0.0, 0.10),
    ];

    // The textured ball fades in under the crumpled sheet, which then clears.
    if t > BALL_FADE.0 {
        scene = scene.child(
            ball_shape(
                &game.ball_art,
                center,
                (width, height),
                d,
                INTRO_BALL_SPIN * travel,
                1.0 + 0.07 * arc,
            )
            .opacity(smoothstep(BALL_FADE.0, BALL_FADE.1, t)),
        );
    }
    let sheet_alpha = appear * (1.0 - smoothstep(SHEET_FADE.0, SHEET_FADE.1, t));
    if sheet_alpha > 0.01 {
        let side = icon_size * crumple::CANVAS;
        scene = scene.child(
            el().size(side, side)
                .pixels_fit(game.sheet.image(), SurfaceFit::Fit)
                .key("throw/source-icon")
                .pin(
                    Some(center[0] * width - side / 2.0),
                    Some(center[1] * height - side / 2.0),
                    None,
                    None,
                )
                .rotate(INTRO_BALL_SPIN * travel)
                .origin(0.5, 0.5)
                .scale(0.82 + 0.18 * appear)
                .opacity(sheet_alpha),
        );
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

// Positions in the 200 x 200 artwork, with the mouth at (100, 30).
// The bottom row follows the curved base. Overlap the transparent margins
// of the crumpled sprites so the visible folds touch at every scale.
// (tint, centre x, centre y, diameter, rotation)
const BIN_PILE: [(usize, f32, f32, f32, f32); BIN_PAPER_COLORS.len()] = [
    (0, 63.0, 156.0, 32.0, -0.28),
    (4, 88.0, 159.0, 30.0, 0.38),
    (1, 113.0, 157.0, 34.0, -0.10),
    (3, 138.0, 157.0, 28.0, 0.49),
    (2, 75.0, 137.0, 31.0, -0.45),
    (5, 100.0, 137.0, 29.0, 0.26),
    (6, 125.0, 137.0, 27.0, -0.62),
    (7, 88.0, 117.0, 26.0, 0.55),
];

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
    for (index, (tint, x, y, diameter, spin)) in BIN_PILE.into_iter().enumerate() {
        let local_left = (x - diameter * 0.5) * scale;
        let local_top = (y - diameter * 0.5) * scale;
        let diameter = diameter * scale;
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

fn ball_shape(
    art: &Pixels,
    center: [f32; 2],
    viewport: (f32, f32),
    ball_d: f32,
    spin: f32,
    scale: f32,
) -> El {
    let (width, height) = viewport;
    let left = center[0] * width - ball_d / 2.0;
    let top = center[1] * height - ball_d / 2.0;
    el().size(ball_d, ball_d)
        .pixels_fit(art, SurfaceFit::Fit)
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
    fn papers_reach_the_base_or_rest_on_two_neighbours() {
        for (i, &(_, x, y, d, _)) in BIN_PILE.iter().enumerate() {
            if i < 4 {
                // Front edge of the elliptical floor inside the lower band.
                let floor = 165.0 + 10.0 * (1.0 - ((x - 100.0) / 53.0).powi(2)).sqrt();
                assert!((y + d / 2.0 - floor).abs() < 2.0, "floor contact: {i}");
            } else {
                for direction in [-1.0, 1.0] {
                    assert!(
                        BIN_PILE[..i].iter().any(|&(_, px, py, pd, _)| {
                            py > y
                                && (px - x) * direction > 0.0
                                && (px - x).hypot(py - y) <= 0.44 * (d + pd)
                        }),
                        "missing support: {i}"
                    );
                }
            }
        }
    }

    #[test]
    fn bin_starts_with_a_pile_of_colourful_paper_balls() {
        let game = ThrowGame::preview(Appearance::Dark, BIN_X);
        let mut rt = Runtime::new(game, view, (1200.0, 800.0), Env::new(true, 1.0));
        let _ = rt.frame(0.0);
        let layout = bin_layout(BIN_X, throw_trash_core::BIN_MOUTH_Y, 1200.0, 800.0);
        let mut sizes = Vec::new();
        for index in 0..BIN_PILE.len() {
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
            assert!(pair[1] > pair[0], "varied sizes: {sizes:?}");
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
    fn pitching_the_crumple_changes_its_length_but_not_its_format() {
        let bytes = &include_bytes!("../../../assets/throw/crumple.wav")[..];
        let clip = AudioClip::from_wav_bytes(bytes).unwrap();
        assert_eq!(pitched(&clip, 1.0).unwrap().samples(), clip.samples());
        let low = pitched(&clip, 0.8).unwrap();
        assert_eq!(low.sample_rate(), clip.sample_rate());
        let ratio = low.total_frames() as f32 / clip.total_frames() as f32;
        assert!((ratio - 1.25).abs() < 0.001, "{ratio}");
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
