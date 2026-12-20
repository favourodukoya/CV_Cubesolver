//! The 3x3: piece-level model, validity checks and the two-phase solver.

pub mod coord;
pub mod cubie;
mod prune;
mod search;

pub use search::{SolveOptions, Tables};

use crate::cube::Cube;
use crate::notation::{Face, Move};

/// Explain in plain words why 54 face letters cannot be a real cube, or None if they can.
pub fn find_problem(state: &str) -> Option<String> {
    cubie::CubieCube::from_facelets(state).err().map(|p| p.message().to_string())
}

/// Solve a 3x3 given as 54 face letters. The answer is replayed and checked before it is returned.
pub fn solve(tables: &Tables, state: &str, options: SolveOptions) -> Result<Vec<Move>, String> {
    let start = cubie::CubieCube::from_facelets(state).map_err(|p| p.message().to_string())?;
    let moves: Vec<Move> = search::search(tables, start, options)
        .into_iter()
        .map(|m| Move::new(Face::ALL[coord::face_of(m)], (m % 3 + 1) as u8))
        .collect();

    let mut check = Cube::parse(3, state)?;
    check.apply_all(&moves);
    if !check.is_solved() {
        return Err("The solver made a mistake on this cube. Please report it.".into());
    }
    Ok(moves)
}
