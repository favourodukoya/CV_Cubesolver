mod common;

use common::{all_moves, fixtures, random_moves, scrambled};
use cubesolver::cube::{Cube, layout};
use cubesolver::notation::{format_moves, parse_moves};

#[test]
fn four_quarter_turns_are_identity() {
    for n in 2..=5 {
        let start = scrambled(n, n as u64);
        for m in all_moves(n).into_iter().filter(|m| m.turns == 1) {
            let mut cube = start.clone();
            for _ in 0..4 {
                cube.apply(&m);
            }
            assert_eq!(cube, start, "n={n} move {}", format_moves(&[m]));
            cube.apply(&m);
            assert_ne!(cube, start, "n={n} move {} did nothing", format_moves(&[m]));
        }
    }
}

#[test]
fn matches_desktop_moves() {
    for entry in fixtures("scrambles3.json") {
        let mut cube = Cube::solved(3);
        for m in parse_moves(entry["scramble"].as_str().unwrap(), 3).unwrap() {
            cube.apply(&m);
        }
        assert_eq!(cube.to_string(), entry["state"].as_str().unwrap());
    }
}

#[test]
fn wide_is_outer_plus_inner() {
    for text in ["Rw", "Uw'", "Fw2", "Lw", "Dw'", "Bw"] {
        let mut wide = scrambled(4, 7);
        let mut split = wide.clone();
        for m in parse_moves(text, 4).unwrap() {
            wide.apply(&m);
        }
        let outer = text.replace('w', "");
        let inner = text[..1].to_lowercase() + &text[2..];
        for m in parse_moves(&format!("{outer} {inner}"), 4).unwrap() {
            split.apply(&m);
        }
        assert_eq!(wide, split, "{text}");
    }
}

#[test]
fn inverse_undoes() {
    for n in 2..=5 {
        let moves = random_moves(n, 30, 99);
        let mut cube = Cube::solved(n);
        for m in &moves {
            cube.apply(m);
        }
        for m in moves.iter().rev() {
            cube.apply(&m.inverse());
        }
        assert_eq!(cube, Cube::solved(n), "n={n}");
    }
}

#[test]
fn notation_round_trips() {
    let text = "R U' F2 Rw r' Lw2 b";
    assert_eq!(format_moves(&parse_moves(text, 4).unwrap()), text);
}

#[test]
fn parse_rejects_garbage() {
    let error = parse_moves("R X", 3).unwrap_err();
    assert!(error.contains('X'), "{error}");
    assert!(parse_moves("r", 3).is_err(), "inner slices need a 4x4 or bigger");
    assert!(parse_moves("Rw", 2).is_err(), "a 2x2 has no wide moves");
    assert!(Cube::parse(3, "UUU").is_err());
    assert!(Cube::parse(3, &"X".repeat(54)).is_err());
}

#[test]
fn unknown_stickers_survive_a_round_trip() {
    let text = "?".repeat(4) + "U" + &"?".repeat(49);
    assert_eq!(Cube::parse(3, &text).unwrap().to_string(), text);
}

#[test]
fn layout_matches_the_desktop_geometry() {
    let stickers = layout(3);
    assert_eq!(stickers.len(), 54);
    // Desktop: U row 0 col 0 sits at (-1, 1, -1); here coordinates are doubled.
    assert_eq!(stickers[0], ([-2, 3, -2], [0, 1, 0]));
    // F centre faces you.
    assert_eq!(stickers[22], ([0, 0, 3], [0, 0, 1]));
    assert_eq!(layout(4).len(), 96);
}
