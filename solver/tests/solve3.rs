mod common;

use std::sync::OnceLock;

use common::fixtures;
use cubesolver::cube::Cube;
use cubesolver::notation::format_moves;
use cubesolver::three::{SolveOptions, Tables, find_problem, solve};

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(Tables::new)
}

fn replay_is_solved(state: &str, options: SolveOptions) -> usize {
    let moves = solve(tables(), state, options).unwrap();
    let mut cube = Cube::parse(3, state).unwrap();
    cube.apply_all(&moves);
    assert!(cube.is_solved(), "{state}: {} does not solve it", format_moves(&moves));
    moves.len()
}

#[test]
fn solves_all_fixtures_in_about_20_moves() {
    let mut full_scramble_lengths = Vec::new();
    for entry in fixtures("scrambles3.json") {
        let length = replay_is_solved(entry["state"].as_str().unwrap(), SolveOptions::default());
        assert!(length <= 24, "{length} moves");
        if entry["scramble"].as_str().unwrap().split(' ').count() >= 20 {
            full_scramble_lengths.push(length);
        }
    }
    let average = full_scramble_lengths.iter().sum::<usize>() as f64 / full_scramble_lengths.len() as f64;
    assert!(average <= 21.0, "average {average} over {} full scrambles", full_scramble_lengths.len());
}

#[test]
fn solved_cube_needs_no_moves() {
    let solved = Cube::solved(3).to_string();
    assert_eq!(solve(tables(), &solved, SolveOptions::default()).unwrap(), vec![]);
}

#[test]
fn node_limit_still_returns_a_solution() {
    let tight = SolveOptions { target_length: 20, max_nodes: 1_000 };
    for entry in fixtures("scrambles3.json").iter().take(20) {
        replay_is_solved(entry["state"].as_str().unwrap(), tight);
    }
}

#[test]
fn impossible_cube_is_an_error() {
    let twisted = fixtures("problems3.json")
        .into_iter()
        .find(|e| e["problem"] == "One corner is twisted in place.")
        .unwrap();
    let state = twisted["state"].as_str().unwrap();
    assert_eq!(solve(tables(), state, SolveOptions::default()).unwrap_err(), find_problem(state).unwrap());
}
