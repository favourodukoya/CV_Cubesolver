//! Cube model and solvers. Compiled to WebAssembly for the website.
//!
//! The functions at the bottom of this file are what the website calls.

pub mod cube;
pub mod four;
pub mod notation;
pub mod scan;
pub mod three;

use std::cell::OnceCell;

use wasm_bindgen::prelude::*;

use cube::Cube;
use four::centres::CentreTables;
use notation::{Move, format_moves};
use three::{SolveOptions, Tables};

thread_local! {
    static TABLES: OnceCell<Tables> = const { OnceCell::new() };
    static CENTRE_TABLES: OnceCell<CentreTables> = const { OnceCell::new() };
}

fn supported(n: usize) -> Result<(), String> {
    match n {
        3 | 4 => Ok(()),
        _ => Err(format!("Only 3x3 and 4x4 cubes can be solved so far, not a {n}x{n}.")),
    }
}

/// Build the lookup tables for this size now, so the first solve is quick.
#[wasm_bindgen]
pub fn prepare(n: usize) {
    TABLES.with(|tables| {
        tables.get_or_init(Tables::new);
    });
    if n == 4 {
        CENTRE_TABLES.with(|tables| {
            tables.get_or_init(CentreTables::new);
        });
    }
}

/// Why this cube cannot exist, or nothing if it can.
#[wasm_bindgen]
pub fn check(n: usize, state: &str) -> Option<String> {
    match n {
        3 => three::find_problem(state),
        4 => four::find_problem(state),
        _ => supported(n).err(),
    }
}

/// Solve a cube. Returns JSON: `{"moves": [...], "states": [...], "stages": [[name, first move], ...]}`,
/// where `states[0]` is the cube given and `states[i + 1]` is the cube after move `i`.
#[wasm_bindgen]
pub fn solve(n: usize, state: &str) -> Result<String, JsError> {
    solve_to_json(n, state).map_err(|message| JsError::new(&message))
}

fn solve_to_json(n: usize, state: &str) -> Result<String, String> {
    supported(n)?;
    prepare(n);
    let (moves, stages): (Vec<Move>, Vec<(&str, usize)>) = TABLES.with(|tables| {
        let tables = tables.get().unwrap();
        if n == 3 {
            three::solve(tables, state, SolveOptions::default()).map(|moves| (moves, vec![]))
        } else {
            CENTRE_TABLES.with(|centres| {
                four::solve_with(centres.get().unwrap(), tables, state).map(|s| (s.moves, s.stages))
            })
        }
    })?;

    let mut cube = Cube::parse(n, state)?;
    let mut states = vec![cube.to_string()];
    for m in &moves {
        cube.apply(m);
        states.push(cube.to_string());
    }
    // Every value is made of letters, digits, spaces and apostrophes only, so no escaping is needed.
    let quoted = |items: Vec<String>| items.iter().map(|s| format!("\"{s}\"")).collect::<Vec<_>>().join(",");
    let move_names = format_moves(&moves).split_whitespace().map(str::to_string).collect();
    let stages: Vec<String> = stages.iter().map(|(name, start)| format!("[\"{name}\",{start}]")).collect();
    Ok(format!(
        "{{\"moves\":[{}],\"states\":[{}],\"stages\":[{}]}}",
        quoted(move_names),
        quoted(states),
        stages.join(",")
    ))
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

/// Read one side of the cube from a camera picture (RGBA pixels). Returns JSON:
/// `{"centres": [[x, y], ...], "pitch": 80.5, "colours": [[r, g, b], ...], "detected": true}`.
#[wasm_bindgen]
pub fn read_face(n: usize, rgba: &[u8], width: usize, height: usize) -> Result<String, JsError> {
    if rgba.is_empty() || rgba.len() != width * height * 4 {
        return Err(JsError::new("The picture size does not match its pixels."));
    }
    let reading = scan::find::read_face(rgba, width, height, n);
    Ok(format!(
        "{{\"centres\":{:?},\"pitch\":{:?},\"colours\":{:?},\"detected\":{}}}",
        reading.centres, reading.pitch, reading.colours, reading.detected
    ))
}

/// Stickers less certain than this are pointed out for a second look.
const DOUBTFUL_BELOW: f32 = 0.25;

/// Name the colours of a scanned cube from its RGB samples in a row (U R F D L B): 54 for a
/// 3x3, 96 for a 4x4. Returns JSON:
/// `{"state": "...", "names": {"U": "white", ...}, "doubtful": [sticker numbers]}`.
#[wasm_bindgen]
pub fn classify(samples: &[u8]) -> Result<String, JsError> {
    let (colours, _) = samples.as_chunks::<3>();
    let (state, names, confidence) = if let Ok(colours) = colours.try_into() {
        let result = scan::colours::classify(colours);
        (result.state, result.names, result.confidence.to_vec())
    } else if let Ok(colours) = colours.try_into() {
        let (state, confidence) = scan::colours::classify4(colours);
        (state, ["white", "red", "green", "yellow", "orange", "blue"], confidence)
    } else {
        return Err(JsError::new("A scan needs exactly 54 colours for a 3x3, or 96 for a 4x4."));
    };
    let names: Vec<String> =
        "URFDLB".chars().zip(names).map(|(side, name)| format!("\"{side}\":\"{name}\"")).collect();
    let doubtful: Vec<usize> = (0..confidence.len()).filter(|&i| confidence[i] < DOUBTFUL_BELOW).collect();
    Ok(format!("{{\"state\":\"{state}\",\"names\":{{{}}},\"doubtful\":{doubtful:?}}}", names.join(",")))
}

/// Fix a scanned cube with a sideways side or a wrong turn direction. Returns JSON:
/// `{"state": "...", "fixed": "what was corrected" or null, "swappedSides": false}`.
#[wasm_bindgen]
pub fn repair(n: usize, state: &str) -> Result<String, JsError> {
    supported(n).map_err(|message| JsError::new(&message))?;
    let result = scan::repair::repair(n, state).map_err(|message| JsError::new(&message))?;
    let fixed = result.fixed.map_or("null".to_string(), |text| format!("\"{text}\""));
    Ok(format!("{{\"state\":\"{}\",\"fixed\":{fixed},\"swappedSides\":{}}}", result.state, result.swapped_sides))
}
