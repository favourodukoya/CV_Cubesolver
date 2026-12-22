//! Pairing the 4x4's edges, once the centres are solved.
//!
//! Each edge of a 4x4 is two pieces ("wings"). The tool for joining them is a
//! macro: turn an inner slice to bring two matching wings together, swap the
//! new pair out of the way with up to three outer turns, then turn the slice back.
//! The outer turns leave each side the slice disturbed turned zero times in
//! total (like `R U R'`), so the slice turning back puts every centre straight home.
//!
//! The search is greedy: at each step it tries no setup or one outer setup turn,
//! followed by one macro, and keeps whatever pairs the most edges per move.
//! Outer turns never split a pair. That takes about 31 moves for all the edges.
//!
//! The last edge or two sometimes need more: then it falls back to two fixed
//! tricks that flip an edge out of the way, with up to two setup turns. An earlier
//! version used only those tricks for every edge, and took about 78 moves.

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
/// Most outer turns between turning a slice and turning it back. 4 saves about 3 more
/// moves per cube but makes the search about 6 times slower.
const MIDDLE: usize = 3;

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

/// Every macro: the short ones, then the fixed tricks.
pub fn macros() -> &'static [Vec<Move>] {
    static MACROS: OnceLock<Vec<Vec<Move>>> = OnceLock::new();
    MACROS.get_or_init(|| [short_macros(), trick_macros()].concat())
}

fn outer_turns() -> Vec<Move> {
    Face::ALL.into_iter().flat_map(|face| (1..=3).map(move |turns| Move::new(face, turns))).collect()
}

/// "Turn a slice, a few outer turns, turn the slice back", for every inner slice.
///
/// While the slice is turned, the four sides around it have mixed-up centres, and an
/// outer turn of such a side spins them. So the outer turns must leave each of those
/// sides turned zero times in total, like `R U R'`. The two sides the slice turns
/// about are free: `u U2 u'` is fine.
fn short_macros() -> Vec<Vec<Move>> {
    let outer = outer_turns();
    let mut middles: Vec<Vec<Move>> = outer.iter().map(|&m| vec![m]).collect();
    let mut latest = middles.clone();
    for _ in 1..MIDDLE {
        latest = latest
            .iter()
            .flat_map(|middle| {
                let last = middle[middle.len() - 1];
                outer.iter().filter(move |m| m.face != last.face).map(move |&m| [middle.clone(), vec![m]].concat())
            })
            .collect();
        middles.extend(latest.iter().cloned());
    }
    let mut all = Vec::new();
    for face in Face::ALL {
        let free = |f: Face| f.index() % 3 == face.index() % 3;
        let keeps_centres = |middle: &&Vec<Move>| {
            Face::ALL.into_iter().filter(|&f| !free(f)).all(|f| {
                middle.iter().filter(|m| m.face == f).map(|m| m.turns as usize).sum::<usize>() % 4 == 0
            })
        };
        let usable: Vec<&Vec<Move>> = middles.iter().filter(keeps_centres).collect();
        for turns in 1..=3 {
            let slice = Move { face, layers: (2, 2), turns };
            all.extend(usable.iter().map(|middle| [vec![slice], (*middle).clone(), vec![slice.inverse()]].concat()));
        }
    }
    all
}

/// Every "slice, trick, slice back" macro, for all four sides and both directions.
fn trick_macros() -> Vec<Vec<Move>> {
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

/// How many edges would be paired after `step`, looking only at the edge stickers.
/// Much quicker than making the whole cube, which matters with thousands of macros to try.
fn paired_after(stickers: &[u8], step: &Step) -> usize {
    let at = |i: usize| stickers[step.source[i]];
    edge_slots().iter().filter(|[[a1, b1], [a2, b2]]| at(*a1) == at(*a2) && at(*b1) == at(*b2)).count()
}

/// The setups list starts with no turn and the 18 single outer turns.
const ONE_TURN_SETUPS: usize = 19;

/// No turn, every outer turn, and every pair of outer turns on different sides.
fn setups() -> &'static [Step] {
    static SETUPS: OnceLock<Vec<Step>> = OnceLock::new();
    SETUPS.get_or_init(|| {
        let outer = outer_turns();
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

fn short_steps() -> &'static [Step] {
    static STEPS: OnceLock<Vec<Step>> = OnceLock::new();
    STEPS.get_or_init(|| short_macros().into_iter().map(step).collect())
}

fn trick_steps() -> &'static [Step] {
    static STEPS: OnceLock<Vec<Step>> = OnceLock::new();
    STEPS.get_or_init(|| trick_macros().into_iter().map(step).collect())
}

/// The best next step: a setup and a macro, and how many edges are paired after them.
type Choice = (&'static Step, &'static Step, usize);

/// Of these setups and macros, the pair that gains the most edges per move.
fn best_step(stickers: &[u8], setups: &'static [Step], macros: &'static [Step]) -> Option<Choice> {
    let paired = paired_in(stickers);
    let mut best: Option<(Choice, usize)> = None;
    for setup in setups {
        let ready = apply(stickers, setup);
        for trick in macros {
            let after = paired_after(&ready, trick);
            if after <= paired {
                continue;
            }
            let (gained, length) = (after - paired, setup.moves.len() + trick.moves.len());
            // More per move wins; on a tie, more edges. Compared as fractions, without dividing.
            let better = best.is_none_or(|((_, _, best_after), best_length)| {
                let best_gained = best_after - paired;
                gained * best_length > best_gained * length || (gained * best_length == best_gained * length && gained > best_gained)
            });
            if better {
                best = Some(((setup, trick, after), length));
            }
        }
    }
    best.map(|(choice, _)| choice)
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
        // Short macros after no setup or one setup turn; if none of those helps, the fixed
        // tricks after up to two setup turns.
        let (setup, trick, _) = best_step(&stickers, &setups()[..ONE_TURN_SETUPS], short_steps())
            .or_else(|| best_step(&stickers, setups(), trick_steps()))
            .ok_or("Could not pair the edges of this cube. Please report it.")?;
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
