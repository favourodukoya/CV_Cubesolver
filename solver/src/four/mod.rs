//! The 4x4: checks, and the reduction solver (centres, then edges, then finish as a 3x3).

pub mod centres;
pub mod edges;
pub mod pieces;

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::cube::{Cube, UNKNOWN};
use crate::notation::{Move, parse_moves};
use crate::short::{SHORT_WAY, short_solution};
use crate::tidy::tidy;
use crate::three::cubie::{Problem, check_twist, read_corners};
use crate::three::{self, SolveOptions};

/// Flips the edge at top-front. Fixes a 4x4 that would be a 3x3 with one edge flipped.
pub const OLL_PARITY: &str = "r2 B2 U2 l U2 r' U2 r U2 F2 r F2 l' B2 r2";
/// Swaps the top-front and top-back edges. Fixes a 4x4 that would be a 3x3 with two edges swapped.
pub const PLL_PARITY: &str = "r2 U2 r2 Uw2 r2 Uw2";

const FLIPPED: &str = "One edge is flipped in place.";
const SWAPPED: &str = "Two pieces are swapped.";

pub struct Tables {
    centres: centres::CentreTables,
    three: three::Tables,
}

impl Tables {
    pub fn new() -> Tables {
        Tables { centres: centres::CentreTables::new(), three: three::Tables::new() }
    }
}

impl Default for Tables {
    fn default() -> Self {
        Tables::new()
    }
}

/// A solution, split into named stages: each stage's name and the index of its first move.
#[derive(Debug)]
pub struct Solution {
    pub moves: Vec<Move>,
    pub stages: Vec<(&'static str, usize)>,
}

/// Solve a 4x4 given as 96 face letters. The answer is replayed and checked before it is returned.
pub fn solve(tables: &Tables, state: &str) -> Result<Solution, String> {
    solve_with(&tables.centres, &tables.three, state)
}

/// Like `solve`, for callers that keep the 3x3 tables separately (so they are built once).
pub fn solve_with(centre_tables: &centres::CentreTables, three_tables: &three::Tables, state: &str) -> Result<Solution, String> {
    let start = Cube::parse(pieces::N, state)?;
    problem(&start)?;
    // A cube only a few moves from solved gets those few moves, not the full recipe.
    if let Some(moves) = short_solution(&start, SHORT_WAY).filter(|moves| !moves.is_empty()) {
        return Ok(Solution { moves, stages: vec![("Short way", 0)] });
    }
    let mut cube = start.clone();
    let mut solution = Solution { moves: Vec::new(), stages: Vec::new() };
    let mut add = |cube: &mut Cube, stage: &'static str, moves: Vec<Move>| {
        // Merge turns that cancel or repeat inside the stage. Stages are tidied one at a
        // time so the move panel still knows where each one starts.
        let moves = tidy(&moves);
        let new_stage = solution.stages.last().is_none_or(|(name, _)| *name != stage);
        if (solution.stages.is_empty() || !moves.is_empty()) && new_stage {
            solution.stages.push((stage, solution.moves.len()));
        }
        cube.apply_all(&moves);
        solution.moves.extend(moves);
    };

    let moves = centres::solve_centres(centre_tables, &cube);
    add(&mut cube, "Centres", moves);
    let moves = edges::pair_edges(&cube)?;
    add(&mut cube, "Edges", moves);

    let parity = |text: &str| parse_moves(text, pieces::N).unwrap();
    if edges::paired_count(&cube) == 11 {
        let setup = edges::bring_unpaired_to_top_front(&cube).ok_or("Could not reach the last edge.")?;
        let undo: Vec<Move> = setup.iter().rev().map(Move::inverse).collect();
        add(&mut cube, "Parity", [setup, parity(OLL_PARITY), undo].concat());
    }
    for _ in 0..3 {
        match three::find_problem(&pieces::to_3x3(&cube)).as_deref() {
            Some(FLIPPED) => add(&mut cube, "Parity", parity(OLL_PARITY)),
            Some(SWAPPED) => add(&mut cube, "Parity", parity(PLL_PARITY)),
            _ => break,
        }
    }
    let moves = three::solve(three_tables, &pieces::to_3x3(&cube), SolveOptions::default())?;
    add(&mut cube, "Finish as a 3x3", moves);

    let mut check = start;
    check.apply_all(&solution.moves);
    if !check.is_solved() {
        return Err("The solver made a mistake on this cube. Please report it.".into());
    }
    Ok(solution)
}

const FAKE_WING: &str = "At least one edge piece has a colour combination that does not exist.";

/// Explain in plain words why 96 face letters cannot be a real 4x4, or None if they can.
pub fn find_problem(state: &str) -> Option<String> {
    let cube = match Cube::parse(pieces::N, state) {
        Ok(cube) => cube,
        Err(message) => return Some(message),
    };
    problem(&cube).err()
}

fn problem(cube: &Cube) -> Result<(), String> {
    let counts_ok = (0..6).all(|face| cube.stickers.iter().filter(|&&s| s == face).count() == 16);
    if !counts_ok || cube.stickers.contains(&UNKNOWN) {
        return Err("Every colour must appear exactly 16 times.".into());
    }
    let three = pieces::to_3x3(cube).into_bytes();
    let color = |i: usize| b"URFDLB".iter().position(|&c| c == three[i]).unwrap() as u8;
    let (_, twists) = read_corners(color).map_err(|p| p.message().to_string())?;
    check_wings(cube)?;
    check_twist(&twists).map_err(|p: Problem| p.message().to_string())
}

/// For each wing slot, which piece shows which pair of colours there.
fn wing_looks() -> &'static Vec<HashMap<[u8; 2], usize>> {
    static LOOKS: OnceLock<Vec<HashMap<[u8; 2], usize>>> = OnceLock::new();
    LOOKS.get_or_init(|| {
        let wings = pieces::wings();
        let solved = Cube::solved(pieces::N);
        let slot_of: HashMap<usize, usize> =
            wings.iter().enumerate().flat_map(|(slot, pair)| pair.map(|s| (s, slot))).collect();
        // forward[m][from] = where the sticker at `from` goes.
        let forward: Vec<Vec<usize>> = pieces::quarter_turns()
            .into_iter()
            .map(|source| {
                let mut to = vec![0; source.len()];
                source.iter().enumerate().for_each(|(dest, &from)| to[from] = dest);
                to
            })
            .collect();

        let mut looks = vec![HashMap::new(); wings.len()];
        for (piece, &[a, b]) in wings.iter().enumerate() {
            let colours = [solved.stickers[a], solved.stickers[b]];
            // Follow this one piece everywhere the moves can take it.
            let mut seen = vec![[a, b]];
            let mut queue = vec![[a, b]];
            while let Some([x, y]) = queue.pop() {
                let slot = slot_of[&x];
                let look = if wings[slot][0] == x { colours } else { [colours[1], colours[0]] };
                looks[slot].insert(look, piece);
                for to in &forward {
                    let next = [to[x], to[y]];
                    if !seen.contains(&next) {
                        seen.push(next);
                        queue.push(next);
                    }
                }
            }
        }
        looks
    })
}

fn check_wings(cube: &Cube) -> Result<(), String> {
    let mut used = [false; 24];
    for (slot, &[a, b]) in pieces::wings().iter().enumerate() {
        let piece = wing_looks()[slot].get(&[cube.stickers[a], cube.stickers[b]]).ok_or(FAKE_WING)?;
        if std::mem::replace(&mut used[*piece], true) {
            return Err(FAKE_WING.into());
        }
    }
    Ok(())
}
