mod common;

use common::draw::{PALETTE, Scene, draw_face};
use cubesolver::scan::find::read_face;

const FACE: &str = "URFDLBURF";

#[test]
fn finds_a_tilted_face() {
    for angle in [-12.0, 0.0, 7.0, 15.0] {
        let picture = draw_face(FACE, 3, &Scene { angle, ..Scene::default() });
        let reading = read_face(&picture.rgba, picture.width, picture.height, 3);
        assert!(reading.detected, "not found at {angle} degrees");
        let [x, y] = reading.centres[4];
        assert!((x - 320.0).abs() < 3.0 && (y - 240.0).abs() < 3.0, "middle at {x},{y} for {angle} degrees");
    }
}

#[test]
fn finds_the_cube_near_and_far() {
    for size in [130.0, 200.0, 300.0, 400.0] {
        let picture = draw_face(FACE, 3, &Scene { size, ..Scene::default() });
        let reading = read_face(&picture.rgba, picture.width, picture.height, 3);
        assert!(reading.detected, "not found at size {size}");
        let expected = size / 3.0;
        assert!((reading.pitch - expected).abs() < expected * 0.05, "pitch {} for size {size}", reading.pitch);
    }
}

#[test]
fn reads_the_colours() {
    let picture = draw_face(FACE, 3, &Scene::default());
    let reading = read_face(&picture.rgba, picture.width, picture.height, 3);
    for (i, letter) in FACE.chars().enumerate() {
        let drawn = PALETTE["URFDLB".find(letter).unwrap()].1;
        let read = reading.colours[i];
        let off = (0..3).map(|c| (drawn[c] as i32 - read[c] as i32).abs()).max().unwrap();
        assert!(off < 30, "sticker {i}: drew {drawn:?}, read {read:?}");
    }
}

#[test]
fn falls_back_to_the_guide_without_a_cube() {
    let (width, height) = (640, 480);
    let grey = vec![128u8; width * height * 4];
    let reading = read_face(&grey, width, height, 3);
    assert!(!reading.detected);
    assert_eq!(reading.colours.len(), 9);
    assert_eq!(reading.centres.len(), 9);
}

#[test]
fn finds_sides_whatever_their_colours() {
    // Green stickers are about as bright as the wall, which once hid them. A mostly blue
    // side once pushed the cut-off down into the plastic, joining stickers together.
    for (face, angle) in [("FFFFFFFFF", 15.0), ("DDFDDFDDF", 15.0), ("FUBRBBFDB", 3.0), ("BBBBBBBBB", 0.0)] {
        let picture = draw_face(face, 3, &Scene { angle, seed: 15, ..Scene::default() });
        assert!(read_face(&picture.rgba, picture.width, picture.height, 3).detected, "{face}");
    }
}
