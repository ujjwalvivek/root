// The strip at the foot of the page: the cast of the games walking home. The scene is curtain.rs, the same file as in the
// portfolio repo (game/src/curtain.rs): change it there and copy it here. This file is only what it needs around it.

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use engine::GameAction;
use wasm_bindgen::prelude::*;

mod curtain;

// primary, secondary, accent, background, dominant, hsl average: six RGB colours, 0..1.
static PALETTE: [AtomicU32; 18] = [const { AtomicU32::new(0) }; 18];
static PALETTE_SET: AtomicBool = AtomicBool::new(false);
static PAUSED: AtomicBool = AtomicBool::new(false);
static REDUCED: AtomicBool = AtomicBool::new(false);

#[wasm_bindgen]
pub fn set_palette(colours: &[f32]) {
    for (slot, v) in PALETTE.iter().zip(colours.iter()) {
        slot.store(v.to_bits(), Ordering::Relaxed);
    }
    PALETTE_SET.store(true, Ordering::Relaxed);
}

// Pausing also stops the engine requesting frames, so a parked scene costs nothing.
#[wasm_bindgen]
pub fn set_paused(paused: bool) {
    PAUSED.store(paused, Ordering::Relaxed);
    engine::set_paused(paused);
}

#[wasm_bindgen]
pub fn set_reduced_motion(reduced: bool) {
    REDUCED.store(reduced, Ordering::Relaxed);
}

#[derive(Clone, Copy)]
#[allow(dead_code)] // the header scene uses the rest
struct Pal {
    accent: [f32; 3],
    background: [f32; 3],
    dominant: [f32; 3],
    average: [f32; 3],
}

fn palette() -> Pal {
    if !PALETTE_SET.load(Ordering::Relaxed) {
        // root's warm end, until the page sends colours
        return Pal {
            accent: [1.0, 0.67, 0.0],
            background: [0.012, 0.012, 0.012],
            dominant: [1.0, 0.67, 0.0],
            average: [0.6, 0.5, 0.3],
        };
    }
    let c = |i: usize| {
        [
            f32::from_bits(PALETTE[i * 3].load(Ordering::Relaxed)),
            f32::from_bits(PALETTE[i * 3 + 1].load(Ordering::Relaxed)),
            f32::from_bits(PALETTE[i * 3 + 2].load(Ordering::Relaxed)),
        ]
    };
    Pal { accent: c(2), background: c(3), dominant: c(4), average: c(5) }
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderAction {
    MoveLeft,
    MoveRight,
    Jump,
}

impl GameAction for HeaderAction {
    fn count() -> usize {
        3
    }
    fn index(&self) -> usize {
        *self as usize
    }
    fn from_index(i: usize) -> Option<Self> {
        match i {
            0 => Some(Self::MoveLeft),
            1 => Some(Self::MoveRight),
            2 => Some(Self::Jump),
            _ => None,
        }
    }
}

const FONT: &[(char, [&str; 5])] = &[
    ('A', ["111", "101", "111", "101", "101"]),
    ('B', ["110", "101", "110", "101", "110"]),
    ('C', ["111", "100", "100", "100", "111"]),
    ('D', ["110", "101", "101", "101", "110"]),
    ('E', ["111", "100", "111", "100", "111"]),
    ('F', ["111", "100", "111", "100", "100"]),
    ('G', ["111", "100", "101", "101", "111"]),
    ('H', ["101", "101", "111", "101", "101"]),
    ('I', ["111", "010", "010", "010", "111"]),
    ('J', ["001", "001", "001", "101", "111"]),
    ('K', ["101", "110", "100", "110", "101"]),
    ('L', ["100", "100", "100", "100", "111"]),
    ('M', ["111", "111", "101", "101", "101"]),
    ('N', ["101", "111", "111", "111", "101"]),
    ('O', ["111", "101", "101", "101", "111"]),
    ('P', ["111", "101", "111", "100", "100"]),
    ('Q', ["111", "101", "101", "111", "001"]),
    ('R', ["110", "101", "110", "101", "101"]),
    ('S', ["111", "100", "111", "001", "111"]),
    ('T', ["111", "010", "010", "010", "010"]),
    ('U', ["101", "101", "101", "101", "111"]),
    ('V', ["101", "101", "101", "101", "010"]),
    ('W', ["101", "101", "101", "111", "111"]),
    ('X', ["101", "101", "010", "101", "101"]),
    ('Y', ["101", "101", "010", "010", "010"]),
    ('Z', ["111", "001", "010", "100", "111"]),
    ('\'', ["010", "010", "000", "000", "000"]),
    (',', ["000", "000", "000", "010", "100"]),
    ('.', ["000", "000", "000", "000", "010"]),
    ('&', ["010", "101", "010", "101", "011"]),
    ('8', ["111", "101", "111", "101", "111"]),
    ('0', ["111", "101", "101", "101", "111"]),
    ('1', ["010", "110", "010", "010", "111"]),
    ('2', ["111", "001", "111", "100", "111"]),
    ('3', ["111", "001", "011", "001", "111"]),
    ('4', ["101", "101", "111", "001", "001"]),
    ('5', ["111", "100", "111", "001", "111"]),
    ('6', ["111", "100", "111", "101", "111"]),
    ('7', ["111", "001", "010", "010", "010"]),
    ('9', ["111", "101", "111", "001", "111"]),
    ('?', ["111", "001", "011", "000", "010"]),
];

fn text_width(text: &str, block: f32, spacing: f32) -> f32 {
    text.chars().count() as f32 * (3.0 + spacing) * block - spacing * block
}

fn rand_range(rng: &mut u32, lo: f32, hi: f32) -> f32 {
    *rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
    let t = (*rng >> 9) as f32 / 8388607.0;
    lo + t * (hi - lo)
}

#[wasm_bindgen(start)]
pub fn wasm_main() {
    engine::run_wasm::<curtain::Curtain>();
}
