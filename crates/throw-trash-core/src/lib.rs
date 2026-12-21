//! Pure core for the standalone "Lanzar a la papelera" utility:
//! paper-throw physics, the Explorer selection protocol and localization.

pub mod engine;
pub mod i18n;
pub mod payload;

pub use engine::{
    BALL_START, BIN_MOUTH_Y, BIN_X, BinLayout, SCORE_HOLD, ThrowCue, ThrowCueKind, ThrowEngine,
    ThrowOutcome, ThrowPhase, ball_diameter, bin_layout,
};
