//! Tidying a solution: moves that undo or repeat each other are merged.
//!
//! Turns on the same axis (R, r, Rw, L, l and Lw all turn about the same line) never get in
//! each other's way, so a run of them only matters for how far each layer ends up turned.
//! The tidy rewrites every run with the fewest moves that turn the layers the same way:
//! `R L r R` becomes `R2 r L`, `R r` becomes `Rw`, and `u u'` disappears. When a run
//! disappears, the runs either side of it can meet, so `R U U' R` becomes `R2`.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::notation::{Face, Move};

/// How far each layer of one axis is turned, counted from the U, R or F side, in quarter turns.
type Turns = [u8; 4];

/// The first face of the axis a face turns about: U for U and D, R for R and L, F for F and B.
fn axis(face: Face) -> usize {
    face.index() % 3
}

/// Add one move to a run's layer turns.
fn add(turns: &mut Turns, m: &Move, n: usize) {
    let (from, to) = (m.layers.0 as usize, m.layers.1 as usize);
    if m.face.index() < 3 {
        (from..=to).for_each(|layer| turns[layer - 1] = (turns[layer - 1] + m.turns) % 4);
    } else {
        // Seen from the other side, clockwise is the other way round and the layers count back.
        (from..=to).for_each(|layer| turns[n - layer] = (turns[n - layer] + 4 - m.turns) % 4);
    }
}

/// For every way the layers of one axis can end up, the fewest moves that get them there.
fn fewest(n: usize, axis: usize) -> &'static HashMap<Turns, Vec<Move>> {
    static TABLES: OnceLock<Vec<HashMap<Turns, Vec<Move>>>> = OnceLock::new();
    let tables = TABLES.get_or_init(|| {
        (0..6)
            .map(|k| {
                let (n, axis) = (if k < 3 { 3 } else { 4 }, k % 3);
                let layers: &[(u8, u8)] = if n == 4 { &[(1, 1), (2, 2), (1, 2)] } else { &[(1, 1)] };
                let kinds: Vec<(Face, (u8, u8))> = [Face::ALL[axis], Face::ALL[axis + 3]]
                    .into_iter()
                    .flat_map(|face| layers.iter().map(move |&l| (face, l)))
                    .collect();
                let mut table: HashMap<Turns, Vec<Move>> = HashMap::new();
                // Every amount (0 to 3 quarter turns) of every kind of move.
                for code in 0..4usize.pow(kinds.len() as u32) {
                    let moves: Vec<Move> = kinds
                        .iter()
                        .enumerate()
                        .map(|(i, &(face, layers))| Move { face, layers, turns: (code / 4usize.pow(i as u32) % 4) as u8 })
                        .filter(|m| m.turns > 0)
                        .collect();
                    let mut turns = [0; 4];
                    moves.iter().for_each(|m| add(&mut turns, m, n));
                    let known = table.entry(turns).or_insert_with(|| moves.clone());
                    if moves.len() < known.len() {
                        *known = moves;
                    }
                }
                table
            })
            .collect()
    });
    &tables[if n == 4 { 3 } else { 0 } + axis]
}

/// The same moves with everything that cancels or merges taken out. Works for 3x3 and 4x4.
pub fn tidy(moves: &[Move]) -> Vec<Move> {
    let Some(n) = moves.iter().map(|m| m.layers.1).max().map(|deepest| if deepest > 1 { 4 } else { 3 }) else {
        return Vec::new();
    };
    // Runs of moves on one axis, each kept as its layers' turns.
    let mut runs: Vec<(usize, Turns)> = Vec::new();
    for m in moves {
        match runs.last_mut() {
            Some((a, turns)) if *a == axis(m.face) => add(turns, m, n),
            _ => {
                let mut turns = [0; 4];
                add(&mut turns, m, n);
                runs.push((axis(m.face), turns));
            }
        }
        if runs.last().is_some_and(|(_, turns)| *turns == [0; 4]) {
            runs.pop();
        }
    }
    runs.iter().flat_map(|(axis, turns)| fewest(n, *axis)[turns].clone()).collect()
}
