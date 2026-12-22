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

/// How many of 60 random sides, each somewhere else and tilted differently, are found in the right place.
fn found(n: usize, stickerless: bool, clutter: bool) -> usize {
    (0..60u64)
        .filter(|&seed| {
            let mut rng = common::Rng::new(seed * 31 + n as u64);
            let face: String = (0..n * n).map(|_| b"URFDLB"[rng.below(6)] as char).collect();
            let scene = Scene {
                angle: rng.below(80) as f32 - 40.0,
                size: 170.0 + rng.below(80) as f32,
                at: [190.0 + rng.below(260) as f32, 180.0 + rng.below(120) as f32],
                squash: 0.72 + rng.below(28) as f32 / 100.0,
                seed,
                stickerless,
                clutter,
                ..Scene::default()
            };
            let picture = draw_face(&face, n, &scene);
            let reading = read_face(&picture.rgba, picture.width, picture.height, n);
            let middle = [0, 1].map(|k| reading.centres.iter().map(|c| c[k]).sum::<f32>() / (n * n) as f32);
            let colours_right = face.chars().zip(&reading.colours).all(|(letter, read)| {
                let drawn = PALETTE["URFDLB".find(letter).unwrap()].1;
                (0..3).all(|c| (drawn[c] as i32 - read[c] as i32).abs() < 40)
            });
            reading.detected && (0..2).all(|k| (middle[k] - scene.at[k]).abs() < 6.0) && colours_right
        })
        .count()
}

#[test]
fn finds_the_cube_anywhere_at_any_tilt() {
    for n in [3, 4] {
        for (stickerless, clutter, at_least) in [(false, false, 59), (false, true, 57), (true, false, 57), (true, true, 54)] {
            let count = found(n, stickerless, clutter);
            println!("{n}x{n} stickerless={stickerless} clutter={clutter}: {count}/60");
            assert!(count >= at_least, "{n}x{n} stickerless={stickerless} clutter={clutter}: {count}/60");
        }
    }
}

#[test]
fn does_not_see_a_cube_in_a_messy_room() {
    let mut mistaken = Vec::new();
    for seed in 0..60 {
        let scene = Scene { size: 1.0, at: [-500.0, -500.0], clutter: true, seed, ..Scene::default() };
        let picture = draw_face("U", 1, &scene);
        for n in [3, 4] {
            if read_face(&picture.rgba, picture.width, picture.height, n).detected {
                mistaken.push((n, seed));
            }
        }
    }
    assert!(mistaken.is_empty(), "{mistaken:?}");
}

/// Not a check, a measurement: `cargo test --release --test scan_find -- --ignored --nocapture`.
#[test]
#[ignore]
fn how_long_one_picture_takes() {
    for (n, stickerless, clutter) in [(3, false, false), (3, true, true), (4, true, true)] {
        let picture = draw_face(&"URFDLBUU".repeat(2)[..n * n], n, &Scene { angle: 20.0, stickerless, clutter, ..Scene::default() });
        let start = std::time::Instant::now();
        (0..20).for_each(|_| {
            read_face(&picture.rgba, picture.width, picture.height, n);
        });
        println!("{n}x{n} stickerless={stickerless} clutter={clutter}: {:?}", start.elapsed() / 20);
    }
}
