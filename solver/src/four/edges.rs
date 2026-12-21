//! Pairing the 4x4's edges, once the centres are solved.
//!
//! Each edge of a 4x4 is two pieces ("wings"). The tool for joining them is a
//! macro: turn an inner slice to bring two matching wings together, swap the
//! new pair out of the way with a few outer turns, then turn the slice back.
//! The outer turns are chosen so each side ends up turned zero times in total,
//! so the centres the slice moved go straight back home.
//!
//! The search is greedy: at each step it tries up to two outer setup turns
//! followed by one macro, and keeps whatever pairs the most edges in the fewest
//! moves. Outer turns never split a pair, so progress is never lost.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::cube::{Cube, move_permutation};
use crate::notation::{Face, Move, parse_moves};

use super::pieces::{N, wings};

/// Give up after this many steps. Each step pairs at least one more edge, so a
/// healthy run needs at most 12.
const STEP_LIMIT: usize = 40;

/// "Flip an edge out" and "swap the last edges" tricks, written for the front-right edge.
const TRICKS: [&str; 2] = ["R U R' F R' F' R", "R F' U R' F"];
const SLICES: [&str; 6] = ["u", "u'", "u2", "d", "d'", "d2"];

/// Each edge position as the two wing slots on it, with stickers ordered by face.
fn edge_slots() -> &'static [[[usize; 2]; 2]] {
    static EDGES: OnceLock<Vec<[[usize; 2]; 2]>> = OnceLock::new();
    EDGES.get_or_init(|| {
        let mut by_faces: HashMap<[usize; 2], Vec<[usize; 2]>> = HashMap::new();
        for &[a, b] in wings() {
            by_faces.entry([a / (N * N), b / (N * N)]).or_default().push([a, b]);
        }
        let mut edges: Vec<[[usize; 2]; 2]> = by_faces.into_values().map(|w| [w[0], w[1]]).collect();
        edges.sort();
        edges
    })
}

/// How many of the 12 edges have both wings matching.
pub fn paired_count(cube: &Cube) -> usize {
    paired_in(&cube.stickers)
}

fn paired_in(stickers: &[u8]) -> usize {
    edge_slots()
        .iter()
        .filter(|[[a1, b1], [a2, b2]]| stickers[*a1] == stickers[*a2] && stickers[*b1] == stickers[*b2])
        .count()
}

/// Rewrite a move for the same trick done on the next side round (front to right, and so on).
fn turn_sides(m: Move) -> Move {
    let face = match m.face {
        Face::F => Face::R,
        Face::R => Face::B,
        Face::B => Face::L,
        Face::L => Face::F,
        other => other,
    };
    Move { face, ..m }
}

/// Every "slice, trick, slice back" macro, for all four sides and both directions.
pub fn macros() -> &'static [Vec<Move>] {
    static MACROS: OnceLock<Vec<Vec<Move>>> = OnceLock::new();
    MACROS.get_or_init(|| {
        let mut all = Vec::new();
        for trick in TRICKS {
            let forward = parse_moves(trick, N).unwrap();
            let backward: Vec<Move> = forward.iter().rev().map(Move::inverse).collect();
            for mut body in [forward, backward] {
                for _side in 0..4 {
                    for slice in SLICES {
                        let s = parse_moves(slice, N).unwrap()[0];
                        all.push([vec![s], body.clone(), vec![s.inverse()]].concat());
                    }
                    body = body.into_iter().map(turn_sides).collect();
                }
            }
        }
        all
    })
}

/// A move sequence and its combined sticker map.
struct Step {
    moves: Vec<Move>,
    source: Vec<usize>,
}

fn step(moves: Vec<Move>) -> Step {
    let mut source: Vec<usize> = (0..6 * N * N).collect();
    for m in &moves {
        let map = move_permutation(N, m);
        source = map.iter().map(|&i| source[i]).collect();
    }
    Step { moves, source }
}

fn apply(stickers: &[u8], step: &Step) -> Vec<u8> {
    step.source.iter().map(|&i| stickers[i]).collect()
}

/// No turn, every outer turn, and every pair of outer turns on different sides.
fn setups() -> &'static [Step] {
    static SETUPS: OnceLock<Vec<Step>> = OnceLock::new();
    SETUPS.get_or_init(|| {
        let outer: Vec<Move> =
            Face::ALL.into_iter().flat_map(|face| (1..=3).map(move |turns| Move::new(face, turns))).collect();
        let mut all = vec![step(vec![])];
        all.extend(outer.iter().map(|&m| step(vec![m])));
        for &a in &outer {
            for &b in outer.iter().filter(|b| b.face != a.face) {
                all.push(step(vec![a, b]));
            }
        }
        all
    })
}

fn macro_steps() -> &'static [Step] {
    static STEPS: OnceLock<Vec<Step>> = OnceLock::new();
    STEPS.get_or_init(|| macros().iter().map(|m| step(m.clone())).collect())
}

/// Moves that pair all 12 edges, or 11 when the last one needs the parity fix.
/// The centres must already be solved; they stay solved.
pub fn pair_edges(cube: &Cube) -> Result<Vec<Move>, String> {
    let mut stickers = cube.stickers.clone();
    let mut solution = Vec::new();
    for _ in 0..STEP_LIMIT {
        let paired = paired_in(&stickers);
        if paired >= 11 {
            return Ok(solution);
        }
        // Best = most edges paired, then fewest moves.
        let mut best: Option<(usize, usize, &Step, &Step)> = None;
        for setup in setups() {
            let ready = apply(&stickers, setup);
            for trick in macro_steps() {
                let gained = paired_in(&apply(&ready, trick));
                let length = setup.moves.len() + trick.moves.len();
                let better = match best {
                    None => gained > paired,
                    Some((most, shortest, ..)) => gained > most || (gained == most && length < shortest),
                };
                if better {
                    best = Some((gained, length, setup, trick));
                }
            }
        }
        let (_, _, setup, trick) = best.ok_or("Could not pair the edges of this cube. Please report it.")?;
        stickers = apply(&apply(&stickers, setup), trick);
        solution.extend(setup.moves.iter().chain(&trick.moves));
    }
    Err("Pairing the edges took too long. Please report this cube.".into())
}

/// Outer turns that bring an unpaired edge to the top-front position, if there is one.
pub fn bring_unpaired_to_top_front(cube: &Cube) -> Option<Vec<Move>> {
    let top_front = edge_slots().iter().position(|[[a, b], _]| a / (N * N) == 0 && b / (N * N) == 2)?;
    let [[a1, b1], [a2, b2]] = edge_slots()[top_front];
    setups().iter().find_map(|setup| {
        let s = apply(&cube.stickers, setup);
        (s[a1] != s[a2] || s[b1] != s[b2]).then(|| setup.moves.clone())
    })
}
