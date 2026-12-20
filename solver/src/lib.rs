//! Cube model and solvers. Compiled to WebAssembly for the website.
//!
//! The functions at the bottom of this file are what the website calls.

pub mod cube;
pub mod notation;
pub mod three;

use std::cell::OnceCell;

use wasm_bindgen::prelude::*;

use cube::Cube;
use notation::format_moves;
use three::{SolveOptions, Tables};

thread_local! {
    static TABLES: OnceCell<Tables> = const { OnceCell::new() };
}

fn only_3x3(n: usize) -> Result<(), String> {
    match n {
        3 => Ok(()),
        _ => Err(format!("Only the 3x3 can be solved so far, not a {n}x{n}.")),
    }
}

/// Build the solver's lookup tables now, so the first solve is quick.
#[wasm_bindgen]
pub fn prepare() {
    TABLES.with(|tables| {
        tables.get_or_init(Tables::new);
    });
}

/// Why this cube cannot exist, or nothing if it can.
#[wasm_bindgen]
pub fn check(n: usize, state: &str) -> Option<String> {
    match only_3x3(n) {
        Ok(()) => three::find_problem(state),
        Err(message) => Some(message),
    }
}

/// Solve a cube. Returns JSON: `{"moves": [...], "states": [...]}`, where
/// `states[0]` is the cube given and `states[i + 1]` is the cube after move `i`.
#[wasm_bindgen]
pub fn solve(n: usize, state: &str) -> Result<String, JsError> {
    solve_to_json(n, state).map_err(|message| JsError::new(&message))
}

fn solve_to_json(n: usize, state: &str) -> Result<String, String> {
    only_3x3(n)?;
    let moves = TABLES.with(|tables| three::solve(tables.get_or_init(Tables::new), state, SolveOptions::default()))?;

    let mut cube = Cube::parse(n, state)?;
    let mut states = vec![cube.to_string()];
    for m in &moves {
        cube.apply(m);
        states.push(cube.to_string());
    }
    // Every value is made of letters, spaces and apostrophes only, so no escaping is needed.
    let quoted = |items: Vec<String>| items.iter().map(|s| format!("\"{s}\"")).collect::<Vec<_>>().join(",");
    let move_names = format_moves(&moves).split_whitespace().map(str::to_string).collect();
    Ok(format!("{{\"moves\":[{}],\"states\":[{}]}}", quoted(move_names), quoted(states)))
}

/// Six numbers per sticker: its position (x, y, z) and the way it faces (x, y, z).
/// Coordinates are doubled, so pieces sit at odd or even whole numbers.
#[wasm_bindgen]
pub fn layout(n: usize) -> Vec<i32> {
    cube::layout(n).into_iter().flat_map(|(position, normal)| position.into_iter().chain(normal)).collect()
}

/// Apply moves such as "R U' F2" to a cube and return the new sticker string.
#[wasm_bindgen]
pub fn apply(n: usize, state: &str, moves: &str) -> Result<String, JsError> {
    let apply_moves = || -> Result<String, String> {
        let mut cube = Cube::parse(n, state)?;
        cube.apply_all(&notation::parse_moves(moves, n)?);
        Ok(cube.to_string())
    };
    apply_moves().map_err(|message| JsError::new(&message))
}
