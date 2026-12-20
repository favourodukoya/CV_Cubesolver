//! The two-phase search (Herbert Kociemba's method).
//!
//! Phase 1 tries ever longer move sequences that bring the cube into the
//! "U, D, R2, L2, F2, B2 only" group. For each one found, phase 2 finishes the
//! cube with those moves. Every complete solution shorter than the best so far
//! is kept, so the search can stop as soon as one is short enough, or when it
//! has spent its budget of positions examined.

use super::coord::{self, MOVES, PHASE2_MOVES};
use super::cubie::CubieCube;
use super::prune::distance_table;

/// Longest phase 1 ever needs, and longest phase 2 ever needs.
const PHASE1_LIMIT: usize = 12;
const PHASE2_LIMIT: usize = 18;

/// Short solutions almost always have a short phase 2, and a phase 2 search that
/// fails is expensive. So the first pass caps phase 2 here, and only if that
/// finds nothing within the budget does a second pass allow the full 18.
const PHASE2_FIRST_PASS: usize = 10;

pub struct Tables {
    moves: [CubieCube; MOVES],
    twist: Vec<u16>,
    flip: Vec<u16>,
    slice: Vec<u16>,
    corner_order: Vec<u16>,
    edge_order: Vec<u16>,
    slice_order: Vec<u16>,
    twist_slice: Vec<u8>,
    flip_slice: Vec<u8>,
    corners_slice: Vec<u8>,
    edges_slice: Vec<u8>,
}

impl Tables {
    /// Build every table. Takes a moment, so do it once and reuse.
    pub fn new() -> Tables {
        use coord::*;
        let moves = move_cubes();
        let phase2: Vec<CubieCube> = PHASE2_MOVES.iter().map(|&m| moves[m]).collect();

        let twist = move_table(TWISTS, &moves, coord::twist);
        let flip = move_table(FLIPS, &moves, coord::flip);
        let slice = move_table(SLICES, &moves, coord::slice);
        let corner_order = move_table(CORNER_ORDERS, &phase2, coord::corner_order);
        let edge_order = move_table(EDGE_ORDERS, &phase2, coord::edge_order);
        let slice_order = move_table(SLICE_ORDERS, &phase2, coord::slice_order);

        Tables {
            twist_slice: distance_table(TWISTS, SLICES, &twist, &slice, MOVES),
            flip_slice: distance_table(FLIPS, SLICES, &flip, &slice, MOVES),
            corners_slice: distance_table(CORNER_ORDERS, SLICE_ORDERS, &corner_order, &slice_order, 10),
            edges_slice: distance_table(EDGE_ORDERS, SLICE_ORDERS, &edge_order, &slice_order, 10),
            moves,
            twist,
            flip,
            slice,
            corner_order,
            edge_order,
            slice_order,
        }
    }
}

impl Default for Tables {
    fn default() -> Self {
        Tables::new()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SolveOptions {
    /// Stop as soon as a solution this short is found.
    pub target_length: u8,
    /// Positions to examine before settling for the best solution so far.
    pub max_nodes: u64,
}

impl Default for SolveOptions {
    fn default() -> Self {
        SolveOptions { target_length: 20, max_nodes: 2_000_000 }
    }
}

/// Moves (numbered as in `coord`) that solve `start`.
pub fn search(tables: &Tables, start: CubieCube, options: SolveOptions) -> Vec<usize> {
    let mut search = Search { tables, start, options, path: Vec::new(), best: None, nodes: 0, phase2_cap: 0 };
    let (twist, flip, slice) = (coord::twist(&start), coord::flip(&start), coord::slice(&start));
    for cap in [PHASE2_FIRST_PASS, PHASE2_LIMIT] {
        search.phase2_cap = cap;
        for depth in 0..=PHASE1_LIMIT {
            if search.finished() || search.best.as_ref().is_some_and(|best| depth >= best.len()) {
                break;
            }
            search.phase1(twist, flip, slice, depth);
        }
        if search.best.is_some() {
            break;
        }
    }
    search.best.expect("every solvable cube has a solution within 30 moves")
}

struct Search<'a> {
    tables: &'a Tables,
    start: CubieCube,
    options: SolveOptions,
    path: Vec<usize>,
    best: Option<Vec<usize>>,
    nodes: u64,
    phase2_cap: usize,
}

impl Search<'_> {
    /// Good enough, or out of budget. The last pass never gives up without a solution.
    fn finished(&self) -> bool {
        let out_of_budget = self.nodes >= self.options.max_nodes;
        match &self.best {
            Some(best) => best.len() <= self.options.target_length as usize || out_of_budget,
            None => out_of_budget && self.phase2_cap < PHASE2_LIMIT,
        }
    }

    /// Skip moves that are pointless after the previous one: the same face again,
    /// or two opposite faces in the "wrong" order (U D and D U are the same thing).
    fn allowed(&self, m: usize) -> bool {
        let Some(&last) = self.path.last() else { return true };
        let (face, previous) = (coord::face_of(m), coord::face_of(last));
        face != previous && !(face + 3 == previous)
    }

    fn phase1(&mut self, twist: usize, flip: usize, slice: usize, moves_left: usize) {
        self.nodes += 1;
        let t = self.tables;
        let estimate = t.twist_slice[twist * coord::SLICES + slice].max(t.flip_slice[flip * coord::SLICES + slice]);
        if estimate as usize > moves_left {
            return;
        }
        if moves_left == 0 {
            // A phase 1 ending in a phase 2 move would just be found earlier, shorter.
            if self.path.last().is_none_or(|m| !PHASE2_MOVES.contains(m)) {
                self.start_phase2();
            }
            return;
        }
        for m in 0..MOVES {
            if !self.allowed(m) {
                continue;
            }
            self.path.push(m);
            self.phase1(
                t.twist[twist * MOVES + m] as usize,
                t.flip[flip * MOVES + m] as usize,
                t.slice[slice * MOVES + m] as usize,
                moves_left - 1,
            );
            self.path.pop();
            if self.finished() {
                return;
            }
        }
    }

    fn start_phase2(&mut self) {
        let mut cube = self.start;
        for &m in &self.path {
            cube = cube.multiply(&self.tables.moves[m]);
        }
        let (corners, edges, slice) = (coord::corner_order(&cube), coord::edge_order(&cube), coord::slice_order(&cube));
        let phase1_length = self.path.len();
        let limit = match &self.best {
            Some(best) if best.len() <= phase1_length => return,
            Some(best) => (best.len() - 1 - phase1_length).min(self.phase2_cap),
            None => self.phase2_cap,
        };
        let t = self.tables;
        let estimate = t.corners_slice[corners * coord::SLICE_ORDERS + slice]
            .max(t.edges_slice[edges * coord::SLICE_ORDERS + slice]) as usize;
        for depth in estimate..=limit {
            if self.phase2(corners, edges, slice, depth) {
                self.best = Some(self.path.clone());
                self.path.truncate(phase1_length);
                return;
            }
        }
    }

    /// Returns true with the full solution left in `path`.
    fn phase2(&mut self, corners: usize, edges: usize, slice: usize, moves_left: usize) -> bool {
        self.nodes += 1;
        let t = self.tables;
        let estimate = t.corners_slice[corners * coord::SLICE_ORDERS + slice]
            .max(t.edges_slice[edges * coord::SLICE_ORDERS + slice]);
        if estimate as usize > moves_left {
            return false;
        }
        if moves_left == 0 {
            return true;
        }
        for (i, &m) in PHASE2_MOVES.iter().enumerate() {
            if !self.allowed(m) {
                continue;
            }
            self.path.push(m);
            if self.phase2(
                t.corner_order[corners * 10 + i] as usize,
                t.edge_order[edges * 10 + i] as usize,
                t.slice_order[slice * 10 + i] as usize,
                moves_left - 1,
            ) {
                return true;
            }
            self.path.pop();
        }
        false
    }
}
