//! Cube positions boiled down to numbers ("coordinates"), and tables of how moves change them.
//!
//! The two-phase method first brings the cube into a group where only
//! U, D, R2, L2, F2 and B2 are needed (phase 1), then solves it using just
//! those moves (phase 2). Each phase looks at a few coordinates:
//!
//! - phase 1: corner twist (2187), edge flip (2048), which slots hold the four
//!   middle-layer edges (495)
//! - phase 2: corner order (40320), order of the eight U/D edges (40320),
//!   order of the four middle-layer edges (24)

use super::cubie::{CubieCube, MOVE_CUBES};

pub const TWISTS: usize = 2187;
pub const FLIPS: usize = 2048;
pub const SLICES: usize = 495;
pub const CORNER_ORDERS: usize = 40320;
pub const EDGE_ORDERS: usize = 40320;
pub const SLICE_ORDERS: usize = 24;

/// Move number m = face * 3 + (quarter turns - 1), faces in U R F D L B order.
pub const MOVES: usize = 18;

/// Phase 2 only uses quarter turns of U and D and half turns of the rest.
pub const PHASE2_MOVES: [usize; 10] = [0, 1, 2, 9, 10, 11, 4, 13, 7, 16];

pub fn face_of(m: usize) -> usize {
    m / 3
}

/// All 18 moves as piece-level cubes.
pub fn move_cubes() -> [CubieCube; MOVES] {
    std::array::from_fn(|m| {
        let quarter = &MOVE_CUBES[face_of(m)];
        let mut cube = *quarter;
        for _ in 0..m % 3 {
            cube = cube.multiply(quarter);
        }
        cube
    })
}

pub fn twist(c: &CubieCube) -> usize {
    c.co[..7].iter().rev().fold(0, |acc, &t| acc * 3 + t as usize)
}

pub fn flip(c: &CubieCube) -> usize {
    c.eo[..11].iter().rev().fold(0, |acc, &f| acc * 2 + f as usize)
}

/// Which 4 of the 12 edge slots hold the middle-layer edges (0 when solved).
pub fn slice(c: &CubieCube) -> usize {
    let mut index = 0;
    let mut found = 0;
    for slot in (0..12).rev() {
        if c.ep[slot] >= 8 {
            found += 1;
            index += choose(11 - slot, found);
        }
    }
    index
}

pub fn corner_order(c: &CubieCube) -> usize {
    rank(&c.cp)
}

/// Only meaningful once phase 1 is done, when slots 0-7 hold edges 0-7.
pub fn edge_order(c: &CubieCube) -> usize {
    rank(&c.ep[..8])
}

/// Only meaningful once phase 1 is done, when slots 8-11 hold edges 8-11.
pub fn slice_order(c: &CubieCube) -> usize {
    rank(&c.ep[8..])
}

fn choose(n: usize, k: usize) -> usize {
    if k > n {
        return 0;
    }
    (0..k).fold(1, |acc, i| acc * (n - i) / (i + 1))
}

/// Position of a permutation in the sorted list of all permutations (0 = in order).
fn rank(order: &[u8]) -> usize {
    let mut index = 0;
    for (i, &value) in order.iter().enumerate() {
        let smaller_after = order[i + 1..].iter().filter(|&&later| later < value).count();
        index = index * (order.len() - i) + smaller_after;
    }
    index
}

/// table[coordinate * moves.len() + i] = the coordinate after `moves[i]`.
///
/// Built by exploring from the solved cube: every coordinate value reached gets
/// one example cube, and the coordinate of "example then move" is recorded.
pub fn move_table(size: usize, moves: &[CubieCube], coordinate: fn(&CubieCube) -> usize) -> Vec<u16> {
    let mut examples: Vec<Option<CubieCube>> = vec![None; size];
    let mut table = vec![0u16; size * moves.len()];
    let start = coordinate(&CubieCube::SOLVED);
    examples[start] = Some(CubieCube::SOLVED);
    let mut queue = vec![start];
    while let Some(value) = queue.pop() {
        let cube = examples[value].unwrap();
        for (i, m) in moves.iter().enumerate() {
            let next = cube.multiply(m);
            let next_value = coordinate(&next);
            table[value * moves.len() + i] = next_value as u16;
            if examples[next_value].is_none() {
                examples[next_value] = Some(next);
                queue.push(next_value);
            }
        }
    }
    debug_assert!(examples.iter().all(Option::is_some), "some coordinate values were never reached");
    table
}
