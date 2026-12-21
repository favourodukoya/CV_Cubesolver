//! Fixing the two easy mistakes while scanning a 3x3, the same way the desktop app does.
//!
//! - A side held sideways or upside down. The app tries all 4^6 = 4096 ways to
//!   rotate the six sides and keeps the possible cubes that need the fewest
//!   rotated sides. If more than one fits, it asks for a rescan rather than guess.
//! - The cube turned the other way between sides, so the left side was captured
//!   when the right was asked for, and the other way round.

use crate::three::find_problem;

pub const SIDEWAYS: &str = "A side was scanned sideways and has been corrected.";
pub const WRONG_TURN: &str = "The cube was turned the other way while scanning. That has been corrected.";
const AMBIGUOUS: &str = "Some sides look like they were scanned sideways, and more than one cube fits. \
    Please scan again, following the holding instructions.";

#[derive(Debug, PartialEq)]
pub struct Repaired {
    pub state: String,
    /// What was corrected, in words, if anything.
    pub fixed: Option<&'static str>,
    /// True if the right and left sides traded places (so their colour names trade too).
    pub swapped_sides: bool,
}

/// Rotate one side's nine stickers clockwise by `turns` quarter turns.
pub fn rotate_side(side: &str, turns: usize) -> String {
    let mut stickers: Vec<char> = side.chars().collect();
    for _ in 0..turns % 4 {
        stickers = [6, 3, 0, 7, 4, 1, 8, 5, 2].iter().map(|&i| stickers[i]).collect();
    }
    stickers.into_iter().collect()
}

pub fn repair(state: &str) -> Result<Repaired, String> {
    let Some(problem) = find_problem(state) else {
        return Ok(Repaired { state: state.into(), fixed: None, swapped_sides: false });
    };
    if let Some(swapped) = undo_wrong_turn(state) {
        return Ok(Repaired { state: swapped, fixed: Some(WRONG_TURN), swapped_sides: true });
    }
    match unrotate_sides(state) {
        Sideways::Fixed(fixed) => Ok(Repaired { state: fixed, fixed: Some(SIDEWAYS), swapped_sides: false }),
        Sideways::Ambiguous => Err(AMBIGUOUS.into()),
        Sideways::NoFit => Err(problem),
    }
}

fn undo_wrong_turn(state: &str) -> Option<String> {
    let side = |i: usize| &state[i * 9..i * 9 + 9];
    let swapped: String = [side(0), side(4), side(2), side(3), side(1), side(5)]
        .concat()
        .chars()
        .map(|c| match c {
            'R' => 'L',
            'L' => 'R',
            c => c,
        })
        .collect();
    find_problem(&swapped).is_none().then_some(swapped)
}

enum Sideways {
    Fixed(String),
    Ambiguous,
    NoFit,
}

fn unrotate_sides(state: &str) -> Sideways {
    let sides: Vec<Vec<String>> =
        (0..6).map(|i| (0..4).map(|turns| rotate_side(&state[i * 9..i * 9 + 9], turns)).collect()).collect();
    let (mut fewest, mut found) = (usize::MAX, Vec::<String>::new());
    for code in 0..4usize.pow(6) {
        let turns: Vec<usize> = (0..6).map(|i| code / 4usize.pow(i as u32) % 4).collect();
        let rotated = turns.iter().filter(|&&t| t != 0).count();
        if rotated > fewest {
            continue;
        }
        let candidate: String = turns.iter().enumerate().map(|(i, &t)| sides[i][t].as_str()).collect();
        if find_problem(&candidate).is_none() {
            if rotated < fewest {
                fewest = rotated;
                found.clear();
            }
            if !found.contains(&candidate) {
                found.push(candidate);
            }
        }
    }
    match found.len() {
        0 => Sideways::NoFit,
        1 => Sideways::Fixed(found.remove(0)),
        _ => Sideways::Ambiguous,
    }
}
