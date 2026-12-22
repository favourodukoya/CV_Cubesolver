//! Fixing the two easy mistakes while scanning, the same way the desktop app does.
//!
//! - A side held sideways or upside down. The app tries all 4^6 = 4096 ways to
//!   rotate the six sides and keeps the possible cubes that need the fewest
//!   rotated sides. If more than one fits, it asks for a rescan rather than guess.
//! - The cube turned the other way between sides, so the left side was captured
//!   when the right was asked for, and the other way round.

use crate::{four, three};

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

fn find_problem(n: usize, state: &str) -> Option<String> {
    if n == 4 { four::find_problem(state) } else { three::find_problem(state) }
}

/// Rotate one side's n×n stickers clockwise by `turns` quarter turns.
pub fn rotate_side(n: usize, side: &str, turns: usize) -> String {
    let mut stickers: Vec<char> = side.chars().collect();
    for _ in 0..turns % 4 {
        stickers = (0..n * n).map(|i| stickers[(n - 1 - i % n) * n + i / n]).collect();
    }
    stickers.into_iter().collect()
}

/// `state` is a 3x3 (n = 3) or 4x4 (n = 4), sides in U R F D L B order.
pub fn repair(n: usize, state: &str) -> Result<Repaired, String> {
    let Some(problem) = find_problem(n, state) else {
        return Ok(Repaired { state: state.into(), fixed: None, swapped_sides: false });
    };
    if let Some(swapped) = undo_wrong_turn(n, state) {
        return Ok(Repaired { state: swapped, fixed: Some(WRONG_TURN), swapped_sides: true });
    }
    match unrotate_sides(n, state) {
        Sideways::Fixed(fixed) => Ok(Repaired { state: fixed, fixed: Some(SIDEWAYS), swapped_sides: false }),
        Sideways::Ambiguous => Err(AMBIGUOUS.into()),
        Sideways::NoFit => Err(problem),
    }
}

fn undo_wrong_turn(n: usize, state: &str) -> Option<String> {
    let area = n * n;
    let side = |i: usize| &state[i * area..(i + 1) * area];
    let swapped: String = [side(0), side(4), side(2), side(3), side(1), side(5)]
        .concat()
        .chars()
        // A 3x3's letters come from its centres, so they trade too. A 4x4's come from the colours.
        .map(|c| match c {
            c if n == 4 => c,
            'R' => 'L',
            'L' => 'R',
            c => c,
        })
        .collect();
    find_problem(n, &swapped).is_none().then_some(swapped)
}

enum Sideways {
    Fixed(String),
    Ambiguous,
    NoFit,
}

fn unrotate_sides(n: usize, state: &str) -> Sideways {
    let area = n * n;
    let sides: Vec<Vec<String>> = (0..6)
        .map(|i| (0..4).map(|turns| rotate_side(n, &state[i * area..(i + 1) * area], turns)).collect())
        .collect();
    let (mut fewest, mut found) = (usize::MAX, Vec::<String>::new());
    for code in 0..4usize.pow(6) {
        let turns: Vec<usize> = (0..6).map(|i| code / 4usize.pow(i as u32) % 4).collect();
        let rotated = turns.iter().filter(|&&t| t != 0).count();
        if rotated > fewest {
            continue;
        }
        let candidate: String = turns.iter().enumerate().map(|(i, &t)| sides[i][t].as_str()).collect();
        if find_problem(n, &candidate).is_none() {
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
