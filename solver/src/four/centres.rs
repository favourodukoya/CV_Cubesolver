//! Solving the 24 centre stickers, in three stages.
//!
//! 1. Get the white and yellow centres onto the top and bottom (in any mix).
//! 2. Without undoing that, get orange and red onto the left and right.
//!    Green and blue then end up on the front and back.
//! 3. Sort each pair of opposite sides, so every side has its own colour.
//!
//! Each stage only cares about which slots hold which colours, so its whole
//! state space fits in a table. The table, built by searching outwards from the
//! goal, says how many moves each state needs. Solving is then a walk downhill:
//! always take a move that brings that number down by one.

use crate::cube::{Cube, move_permutation};
use crate::notation::{Face, Move};

use super::pieces::{N, centres};

/// The colours (face numbers) whose centres each stage tracks, and the sides they belong on.
const STAGE1: [usize; 2] = [0, 3]; // U, D
const STAGE2: [usize; 2] = [1, 4]; // R, L

/// For one move, where each centre slot's sticker goes, packed for speed:
/// `bytes[b][v]` is the new mask for bits `v` of byte `b` of the old mask.
struct CentreMove {
    m: Move,
    bytes: [[u32; 256]; 3],
}

impl CentreMove {
    fn new(m: Move) -> CentreMove {
        let source = move_permutation(N, &m);
        let slots = centres();
        let mut goes_to = [0usize; 24];
        for (to, &sticker) in slots.iter().enumerate() {
            let from = slots.iter().position(|&s| s == source[sticker]).expect("centres stay centres");
            goes_to[from] = to;
        }
        let mut bytes = [[0u32; 256]; 3];
        for (b, table) in bytes.iter_mut().enumerate() {
            for (value, entry) in table.iter_mut().enumerate() {
                *entry = (0..8).filter(|bit| value >> bit & 1 == 1).map(|bit| 1 << goes_to[b * 8 + bit]).sum();
            }
        }
        CentreMove { m, bytes }
    }

    fn apply(&self, mask: u32) -> u32 {
        self.bytes[0][(mask & 255) as usize]
            | self.bytes[1][(mask >> 8 & 255) as usize]
            | self.bytes[2][(mask >> 16 & 255) as usize]
    }
}

fn moves(faces: &[Face], layers: (u8, u8), turns: &[u8]) -> Vec<CentreMove> {
    faces
        .iter()
        .flat_map(|&face| turns.iter().map(move |&turns| CentreMove::new(Move { face, layers, turns })))
        .collect()
}

const OUTER: (u8, u8) = (1, 1);
const INNER: (u8, u8) = (2, 2);
const ANY: [u8; 3] = [1, 2, 3];
const HALF: [u8; 1] = [2];

const fn binomial(n: usize, k: usize) -> usize {
    if k > n {
        return 0;
    }
    let (mut result, mut i) = (1, 0);
    while i < k {
        result = result * (n - i) / (i + 1);
        i += 1;
    }
    result
}

/// BINOMIAL[n][k] = ways to pick k of n, worked out once instead of millions of times.
const BINOMIAL: [[u32; 9]; 25] = {
    let mut table = [[0; 9]; 25];
    let mut n = 0;
    while n < 25 {
        let mut k = 0;
        while k < 9 {
            table[n][k] = binomial(n, k) as u32;
            k += 1;
        }
        n += 1;
    }
    table
};

/// Number of a set of 8 slots (out of 24) in a fixed list of all such sets.
fn rank8(mut mask: u32) -> usize {
    let (mut rank, mut count) = (0, 0);
    while mask != 0 {
        let slot = mask.trailing_zeros() as usize;
        count += 1;
        rank += BINOMIAL[slot][count];
        mask &= mask - 1;
    }
    rank as usize
}

/// A stage that tracks where 8 centre stickers are.
struct SubsetStage {
    moves: Vec<CentreMove>,
    distance: Vec<u8>,
}

impl SubsetStage {
    fn new(goal: u32, moves: Vec<CentreMove>) -> SubsetStage {
        let mut distance = vec![u8::MAX; binomial(24, 8)];
        distance[rank8(goal)] = 0;
        let mut frontier = vec![goal];
        let mut depth = 0;
        while !frontier.is_empty() {
            depth += 1;
            let mut next = Vec::new();
            for &mask in &frontier {
                for m in &moves {
                    let moved = m.apply(mask);
                    let entry = &mut distance[rank8(moved)];
                    if *entry == u8::MAX {
                        *entry = depth;
                        next.push(moved);
                    }
                }
            }
            frontier = next;
        }
        SubsetStage { moves, distance }
    }

    fn solve(&self, mut mask: u32) -> Vec<Move> {
        let mut solution = Vec::new();
        let mut left = self.distance[rank8(mask)];
        assert!(left != u8::MAX, "this centre stage cannot be reached from here");
        while left > 0 {
            let step = self.moves.iter().find(|m| self.distance[rank8(m.apply(mask))] == left - 1).unwrap();
            mask = step.apply(mask);
            solution.push(step.m);
            left -= 1;
        }
        solution
    }
}

/// Stage 3 tracks white, orange and green. Each stays within its own pair of
/// opposite sides, so each is one of 70 ways to pick 4 of those 8 slots.
struct SortStage {
    moves: Vec<CentreMove>,
    distance: Vec<u8>,
    rank4: [u8; 256],
}

/// The 8 slots of each pair of opposite sides, as bit masks: U/D, L/R, F/B.
const AXES: [(u32, u32); 3] = [(0, 12), (16, 4), (8, 20)];

fn axis_byte(mask: u32, (a, b): (u32, u32)) -> usize {
    ((mask >> a & 15) | (mask >> b & 15) << 4) as usize
}

impl SortStage {
    fn new() -> SortStage {
        let outer_any = moves(&Face::ALL, OUTER, &ANY);
        let inner_half = moves(&Face::ALL, INNER, &HALF);
        let moves: Vec<CentreMove> = outer_any.into_iter().chain(inner_half).collect();

        let mut rank4 = [u8::MAX; 256];
        let mut next_rank = 0;
        for (byte, rank) in rank4.iter_mut().enumerate() {
            if byte.count_ones() == 4 {
                *rank = next_rank;
                next_rank += 1;
            }
        }

        let index = |masks: [u32; 3]| sort_index(&rank4, masks);
        let mut distance = vec![u8::MAX; 70 * 70 * 70];
        let goal = [0b1111, 0b1111 << 16, 0b1111 << 8]; // white on U, orange on L, green on F
        distance[index(goal)] = 0;
        let mut frontier = vec![goal];
        let mut depth = 0;
        while !frontier.is_empty() {
            depth += 1;
            let mut next = Vec::new();
            for &masks in &frontier {
                for m in &moves {
                    let moved = masks.map(|mask| m.apply(mask));
                    let entry = &mut distance[index(moved)];
                    if *entry == u8::MAX {
                        *entry = depth;
                        next.push(moved);
                    }
                }
            }
            frontier = next;
        }
        SortStage { moves, distance, rank4 }
    }

    fn index(&self, masks: [u32; 3]) -> usize {
        sort_index(&self.rank4, masks)
    }

    fn solve(&self, mut masks: [u32; 3]) -> Vec<Move> {
        let mut solution = Vec::new();
        let mut left = self.distance[self.index(masks)];
        assert!(left != u8::MAX, "the last centre stage cannot be reached from here");
        while left > 0 {
            let step = self
                .moves
                .iter()
                .find(|m| self.distance[self.index(masks.map(|mask| m.apply(mask)))] == left - 1)
                .unwrap();
            masks = masks.map(|mask| step.apply(mask));
            solution.push(step.m);
            left -= 1;
        }
        solution
    }
}

fn sort_index(rank4: &[u8; 256], masks: [u32; 3]) -> usize {
    let rank = |axis: usize| rank4[axis_byte(masks[axis], AXES[axis])] as usize;
    (rank(0) * 70 + rank(1)) * 70 + rank(2)
}

pub struct CentreTables {
    first: SubsetStage,
    second: SubsetStage,
    third: SortStage,
}

impl CentreTables {
    pub fn new() -> CentreTables {
        let all: Vec<CentreMove> =
            moves(&Face::ALL, OUTER, &ANY).into_iter().chain(moves(&Face::ALL, INNER, &ANY)).collect();
        let keep_top_bottom: Vec<CentreMove> = moves(&Face::ALL, OUTER, &ANY)
            .into_iter()
            .chain(moves(&[Face::U, Face::D], INNER, &ANY))
            .chain(moves(&[Face::R, Face::L, Face::F, Face::B], INNER, &HALF))
            .collect();
        CentreTables {
            first: SubsetStage::new(sides_mask(STAGE1), all),
            second: SubsetStage::new(sides_mask(STAGE2), keep_top_bottom),
            third: SortStage::new(),
        }
    }
}

impl Default for CentreTables {
    fn default() -> Self {
        CentreTables::new()
    }
}

/// All centre slots on the given sides.
fn sides_mask(faces: [usize; 2]) -> u32 {
    faces.iter().map(|&f| 0b1111 << (4 * f)).sum()
}

/// Which centre slots hold one of these colours.
fn colour_mask(cube: &Cube, colours: &[usize]) -> u32 {
    centres()
        .iter()
        .enumerate()
        .filter(|&(_, &s)| colours.contains(&(cube.stickers[s] as usize)))
        .map(|(slot, _)| 1 << slot)
        .sum()
}

/// Moves that give every side four centres of its own colour.
pub fn solve_centres(tables: &CentreTables, cube: &Cube) -> Vec<Move> {
    let mut cube = cube.clone();
    let mut solution = Vec::new();

    for (stage, colours) in [(&tables.first, STAGE1), (&tables.second, STAGE2)] {
        let moves = stage.solve(colour_mask(&cube, &colours));
        cube.apply_all(&moves);
        solution.extend(moves);
    }
    let masks = [0, 4, 2].map(|colour| colour_mask(&cube, &[colour]));
    solution.extend(tables.third.solve(masks));
    solution
}
