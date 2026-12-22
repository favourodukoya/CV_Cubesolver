mod common;

use common::{Rng, fixtures, scrambled};
use cubesolver::scan::arrange::{REARRANGED, arrange, rotate_side};

/// Well-mixed cubes only: after a few moves a side can look the same when rotated.
fn scramble3(i: usize) -> String {
    let all = fixtures("scrambles3.json");
    let mixed = all.iter().filter(|e| e["scramble"].as_str().unwrap().split(' ').count() >= 20);
    mixed.map(|e| e["state"].as_str().unwrap().to_string()).nth(i).unwrap()
}

/// The scanner was sure of every sticker.
fn sure(n: usize) -> Vec<f32> {
    vec![1.0; 6 * n * n]
}

fn scramble(n: usize, i: usize) -> String {
    if n == 3 { scramble3(i) } else { scrambled(4, i as u64).to_string() }
}

/// Scan a cube's sides in another order and turned at random, as a careless person might.
/// The front side stays first and upright, as every result is given from the front.
/// A 3x3's letters name the side whose centre they match, so they change with the order.
fn mix_up(n: usize, state: &str, seed: u64) -> String {
    let area = n * n;
    let mut rng = Rng::new(seed);
    let mut order = vec![0, 1, 3, 4, 5];
    for i in (1..order.len()).rev() {
        order.swap(i, rng.below(i + 1));
    }
    order.insert(2, 2); // slot -> which side of the real cube was scanned for it
    let letters = b"URFDLB";
    let relabel = |c: char| {
        if n == 4 {
            return c;
        }
        let side = letters.iter().position(|&l| l as char == c).unwrap();
        letters[order.iter().position(|&s| s == side).unwrap()] as char
    };
    (0..6)
        .map(|slot| {
            let side = order[slot];
            let turns = if slot == 2 { 0 } else { rng.below(4) };
            rotate_side(n, &state[side * area..(side + 1) * area], turns).chars().map(relabel).collect::<String>()
        })
        .collect()
}

#[test]
fn a_cube_scanned_as_asked_comes_back_unchanged() {
    for n in [3, 4] {
        let state = scramble(n, 0);
        let result = arrange(n, &state, &sure(n)).unwrap();
        assert_eq!(result.state, state);
        assert_eq!(result.fixed, None);
        assert_eq!(result.sides, [(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0)]);
    }
}

#[test]
fn sides_scanned_in_any_order_and_turned_any_way_are_put_back() {
    for n in [3, 4] {
        for seed in 0..15 {
            let state = scramble(n, seed as usize + 1);
            let scanned = mix_up(n, &state, seed);
            let result = arrange(n, &scanned, &sure(n)).unwrap_or_else(|e| panic!("{n}x{n}, seed {seed}: {}", e.problem));
            assert_eq!(result.state, state, "{n}x{n}, seed {seed}");
            if scanned != state {
                assert_eq!(result.fixed, Some(REARRANGED));
            }
        }
    }
}

#[test]
fn the_sides_say_where_each_scan_went() {
    let state = scramble(3, 4);
    let area = 9;
    let side = |i: usize| &state[i * area..(i + 1) * area];
    // Left and right swapped (the cube turned the wrong way), and the top turned once.
    let scanned: String = [rotate_side(3, side(0), 1).as_str(), side(4), side(2), side(3), side(1), side(5)]
        .concat()
        .chars()
        .map(|c| match c {
            'R' => 'L',
            'L' => 'R',
            c => c,
        })
        .collect();
    let result = arrange(3, &scanned, &sure(3)).unwrap();
    assert_eq!(result.state, state);
    assert_eq!(result.sides, [(0, 3), (4, 0), (2, 0), (3, 0), (1, 0), (5, 0)]);
}

#[test]
fn a_misread_sticker_points_at_its_side() {
    for n in [3, 4] {
        let area = n * n;
        let mut stickers: Vec<u8> = scramble(n, 2).into_bytes();
        // The back's first sticker sits on a corner with the top's last one on its first row.
        // Read it as that same colour, which no real corner has, and make the scanner unsure of it.
        let misread = 5 * area;
        stickers[misread] = stickers[n - 1];
        let mut confidence = sure(n);
        confidence[misread] = 0.1;
        let broken = String::from_utf8(stickers).unwrap();
        let problem = arrange(n, &broken, &confidence).unwrap_err();
        assert!(!problem.problem.is_empty());
        assert_eq!(problem.suspect, Some(5), "{n}x{n}");
        assert_eq!(problem.state.len(), 6 * area);
    }
}

#[test]
fn a_solved_cube_needs_no_changes() {
    for n in [3, 4] {
        let solved: String = "URFDLB".chars().flat_map(|c| std::iter::repeat_n(c, n * n)).collect();
        let result = arrange(n, &solved, &sure(n)).unwrap();
        assert_eq!(result.state, solved);
        assert_eq!(result.fixed, None);
    }
}

#[test]
#[ignore = "timing, run by hand"]
fn how_long_arranging_takes() {
    for n in [3, 4] {
        let scanned = mix_up(n, &scramble(n, 3), 7);
        let start = std::time::Instant::now();
        arrange(n, &scanned, &sure(n)).unwrap();
        let mut broken = scanned.into_bytes();
        broken.swap(0, 1 + n * n);
        let _ = arrange(n, &String::from_utf8(broken).unwrap(), &sure(n));
        println!("{n}x{n}: {:?} for one that fits and one that doesn't", start.elapsed());
    }
}
