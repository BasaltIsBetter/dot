use std::f64::consts::TAU;
use std::time::{Duration, Instant};

use crate::canvas::{Paint, Rectangle};
use crate::conversation::GOOD;
use crate::sessions::card::{Card, State};
use crate::sessions::rail::QUIET;
use dot_transcript::{Ink, Motion, opacity, to_f32};

const BLINK: Duration = Duration::from_millis(1_400);
const LINE: f32 = 1.0;
const HERE: &str = "◉";
const ASKING: &str = "?";
const WRITING: &str = "●";
const PAUSED: &str = "‖";
const JUST_DONE: &str = "✓";
const UNREAD: &str = "◆";
const IDLE: &str = "○";
const JUST_FINISHED: Duration = Duration::from_millis(2_600);
const CLOSING: Motion = Motion::landing(Duration::from_millis(520));
const FLASH: Motion = Motion::landing(Duration::from_millis(1_400));
const FLASH_WHITE: f64 = 0.12;
const GROWING: Motion = Motion::landing(Duration::from_millis(900));
const GROWN_CORNER: f32 = 2.0;
const TINT: f64 = 0.08;
const ASKING_DIMMEST: f64 = 0.45;
const RING: Motion = Motion::landing(Duration::from_millis(1_100));
const RING_DELAYS: [Duration; 2] = [Duration::ZERO, Duration::from_millis(450)];
const RING_GROWTH: [f32; 2] = [0.18, 0.5];
const RING_OPACITY: f64 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Glyph {
    pub(super) text: &'static str,
    pub(super) ink: Ink,
    pub(super) bold: bool,
}

pub(super) fn glyph_of(card: &Card, now: Instant) -> Glyph {
    let glyph = |text, ink| Glyph {
        text,
        ink,
        bold: false,
    };
    if card.here {
        return glyph(HERE, card.colour);
    }
    match card.state {
        State::Asking(_) => Glyph {
            bold: true,
            ..glyph(ASKING, asking_ink(card, now))
        },
        State::Writing => glyph(WRITING, card.colour),
        State::Paused => glyph(PAUSED, QUIET),
        State::Unread(since) if now.saturating_duration_since(since) < JUST_FINISHED => {
            let ink = if card.states {
                Ink::Rgb(GOOD)
            } else {
                Ink::Full
            };
            glyph(JUST_DONE, ink)
        }
        State::Unread(_) => glyph(UNREAD, Ink::Full),
        State::Idle => glyph(IDLE, QUIET),
    }
}

pub(super) fn corner_colour(card: &Card, hovered: bool, now: Instant) -> Paint {
    if card.here {
        return Paint::ink(card.colour);
    }
    match card.state {
        State::Writing => Paint::ink(card.colour),
        State::Asking(_) => Paint::ink(asking_ink(card, now)),
        State::Unread(since) => {
            let elapsed = now.saturating_duration_since(since);
            Paint::ink(Ink::Rgb([grey(blinking(elapsed), grown(elapsed)); 3]))
        }
        _ if hovered => Paint::ink(Ink::Full),
        _ => Paint::ink(Ink::Receding),
    }
}

pub(super) fn asking_ink(card: &Card, now: Instant) -> Ink {
    let (State::Asking(since), Ink::Rgb(colour)) = (card.state, card.colour) else {
        return card.colour;
    };
    let lit = 1.0 - (1.0 - ASKING_DIMMEST) * blinking(now.saturating_duration_since(since));
    Ink::Rgb(colour.map(|channel| to_level(f64::from(channel) * lit)))
}

pub(super) fn corner_arm(card: &Card, arm: f32, [width, height]: [f32; 2], now: Instant) -> f32 {
    if card.here {
        return arm;
    }
    let (reach, share) = match card.state {
        State::Asking(since) => {
            let closed = width.max(height) / 2.0 + LINE;
            (closed, eased(CLOSING, now.saturating_duration_since(since)))
        }
        State::Unread(since) => (
            arm * GROWN_CORNER,
            grown(now.saturating_duration_since(since)),
        ),
        _ => return arm,
    };
    (arm + (reach - arm) * to_f32(share)).round()
}

pub(super) fn ground_of(card: &Card, bounds: [f32; 4], now: Instant) -> Option<Rectangle> {
    if card.here {
        return None;
    }
    let color = match card.state {
        State::Asking(_) => Paint::shaded(card.colour, 0, opacity(TINT)),
        State::Unread(since) => {
            let flashed = eased(FLASH, now.saturating_duration_since(since));
            let white = FLASH_WHITE * (1.0 - flashed);
            if white <= 0.0 {
                return None;
            }
            Paint::shaded(Ink::Full, 0, opacity(white))
        }
        _ => return None,
    };
    let [left, top, width, height] = bounds;
    Some(Rectangle {
        left,
        top,
        width,
        height,
        color,
    })
}

pub(super) fn rings_of(card: &Card, bounds: [f32; 4], now: Instant) -> Vec<Rectangle> {
    let State::Asking(since) = card.state else {
        return Vec::new();
    };
    if card.here {
        return Vec::new();
    }
    let elapsed = now.saturating_duration_since(since);
    RING_DELAYS
        .iter()
        .filter_map(|&delay| {
            let spread = RING.eased(elapsed.checked_sub(delay)?)?;
            let paint = Paint::shaded(card.colour, 0, opacity(RING_OPACITY * (1.0 - spread)));
            Some(outline(spread_out(bounds, to_f32(spread)), paint))
        })
        .flatten()
        .collect()
}

pub(super) fn plus([x, y]: [f32; 2], arm: f32, colour: Paint) -> [Rectangle; 2] {
    [
        Rectangle {
            left: (x - arm / 2.0).round(),
            top: y.round(),
            width: arm,
            height: LINE,
            color: colour,
        },
        Rectangle {
            left: x.round(),
            top: (y - arm / 2.0).round(),
            width: LINE,
            height: arm,
            color: colour,
        },
    ]
}

fn spread_out([left, top, width, height]: [f32; 4], spread: f32) -> [f32; 4] {
    let [wider, taller] = RING_GROWTH.map(|growth| 1.0 + growth * spread);
    let [new_width, new_height] = [width * wider, height * taller];
    [
        (left - (new_width - width) / 2.0).round(),
        (top - (new_height - height) / 2.0).round(),
        new_width.round(),
        new_height.round(),
    ]
}

fn outline([left, top, width, height]: [f32; 4], color: Paint) -> [Rectangle; 4] {
    let side = |left: f32, top: f32, width: f32, height: f32| Rectangle {
        left,
        top,
        width,
        height,
        color,
    };
    [
        side(left, top, width, LINE),
        side(left, top + height - LINE, width, LINE),
        side(left, top, LINE, height),
        side(left + width - LINE, top, LINE, height),
    ]
}

fn eased(motion: Motion, elapsed: Duration) -> f64 {
    motion.eased(elapsed).unwrap_or(1.0)
}

fn grown(elapsed: Duration) -> f64 {
    let Some(progress) = GROWING.eased(elapsed) else {
        return 0.0;
    };
    1.0 - (2.0 * progress - 1.0).abs()
}

fn blinking(elapsed: Duration) -> f64 {
    let phase = (elapsed.as_secs_f64() % BLINK.as_secs_f64()) / BLINK.as_secs_f64();
    (1.0 - (TAU * phase).cos()) / 2.0
}

fn grey(lit: f64, lifted: f64) -> u8 {
    let [dark, light] = [Ink::Receding.rgb()[0], Ink::Full.rgb()[0]];
    let lit = lit + (1.0 - lit) * lifted;
    to_level(f64::from(dark) + (f64::from(light) - f64::from(dark)) * lit)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a grey level or a count of cells lies within the 0 to 255 range"
)]
fn to_level(level: f64) -> u8 {
    level.round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
#[path = "../../../../../tests/dot-desktop/sessions/rail/mark.rs"]
mod tests;
