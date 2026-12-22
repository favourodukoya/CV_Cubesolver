mod common;

use std::sync::OnceLock;

use common::scrambled;
use cubesolver::cube::Cube;
use cubesolver::four::edges::paired_count;
use cubesolver::four::pieces::{centres, to_3x3};
use cubesolver::four::{OLL_PARITY, PLL_PARITY, Tables, solve};
use cubesolver::notation::parse_moves;
use cubesolver::three::find_problem;

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(Tables::new)
}

fn after(moves: &str) -> Cube {
    let mut cube = Cube::solved(4);
    cube.apply_all(&parse_moves(moves, 4).unwrap());
    cube
}

fn centres_solved(cube: &Cube) -> bool {
    centres().iter().enumerate().all(|(k, &s)| cube.stickers[s] as usize == k / 4)
}

#[test]
fn oll_parity_flips_one_edge_and_nothing_else() {
    let cube = after(OLL_PARITY);
    assert!(centres_solved(&cube));
    assert_eq!(paired_count(&cube), 12);
    assert_eq!(find_problem(&to_3x3(&cube)).unwrap(), "One edge is flipped in place.");
}

#[test]
fn pll_parity_swaps_two_edges_and_nothing_else() {
    let cube = after(PLL_PARITY);
    assert!(centres_solved(&cube));
    assert_eq!(paired_count(&cube), 12);
    assert_eq!(find_problem(&to_3x3(&cube)).unwrap(), "Two pieces are swapped.");
}

#[test]
fn solves_both_parities() {
    for moves in [OLL_PARITY, PLL_PARITY] {
        let cube = after(moves);
        let solution = solve(tables(), &cube.to_string()).unwrap();
        let mut replay = cube.clone();
        replay.apply_all(&solution.moves);
        assert!(replay.is_solved());
    }
}

#[test]
fn solves_random_cubes() {
    let mut lengths = Vec::new();
    for seed in 0..40 {
        let cube = scrambled(4, 300 + seed);
        let solution = solve(tables(), &cube.to_string()).unwrap();
        let mut replay = cube.clone();
        replay.apply_all(&solution.moves);
        assert!(replay.is_solved(), "seed {seed}");
        assert_eq!(solution.stages[0], ("Centres", 0));
        lengths.push(solution.moves.len());
    }
    let average = lengths.iter().sum::<usize>() as f64 / lengths.len() as f64;
    println!("average 4x4 solution: {average:.1} moves, longest {}", lengths.iter().max().unwrap());
    // About 127 before edge pairing used short macros, about 80 since.
    assert!(average < 90.0, "average 4x4 solution: {average:.1} moves");
}

#[test]
fn impossible_cube_is_an_error() {
    let mut state: Vec<char> = Cube::solved(4).to_string().chars().collect();
    (state[15], state[16], state[35]) = (state[16], state[35], state[15]);
    let state: String = state.into_iter().collect();
    assert_eq!(solve(tables(), &state).unwrap_err(), "One corner is twisted in place.");
}

#[test]
fn solved_cube_needs_no_moves() {
    assert!(solve(tables(), &Cube::solved(4).to_string()).unwrap().moves.is_empty());
}
