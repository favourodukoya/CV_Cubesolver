//! Shared helpers for the integration tests.
#![allow(dead_code)]

pub mod draw;

use cubesolver::cube::Cube;
use cubesolver::notation::{Face, Move};

pub fn fixtures(name: &str) -> Vec<serde_json::Value> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// A small, repeatable random number generator, so tests need no extra crates.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407))
    }

    pub fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % limit as u64) as usize
    }
}

/// Every move that exists on an n-sized cube.
pub fn all_moves(n: usize) -> Vec<Move> {
    let mut moves = Vec::new();
    for face in Face::ALL {
        for from in 1..n.max(2) {
            for to in from..n.max(2) {
                for turns in 1..=3 {
                    moves.push(Move { face, layers: (from as u8, to as u8), turns });
                }
            }
        }
    }
    moves
}

pub fn random_moves(n: usize, count: usize, seed: u64) -> Vec<Move> {
    let moves = all_moves(n);
    let mut rng = Rng::new(seed);
    (0..count).map(|_| moves[rng.below(moves.len())]).collect()
}

pub fn scrambled(n: usize, seed: u64) -> Cube {
    let mut cube = Cube::solved(n);
    for m in random_moves(n, 40, seed) {
        cube.apply(&m);
    }
    cube
}
