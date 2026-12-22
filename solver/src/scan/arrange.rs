//! Putting scanned sides in their right places, whatever order they were scanned in
//! and however each one was turned.
//!
//! The front side is kept as it was scanned, because every answer is given as seen
//! from the front. The other five can be in any of 5! = 120 orders, each turned any of
//! 4 ways, so there are 120 x 4^5 = 122,880 ways to put the cube together. A quick look
//! at the eight corners rules out nearly all of them, and the few left get the full
//! check. Of the arrangements that make a real cube, the one closest to how the person
//! was asked to scan wins.
//!
//! On a 3x3 the letters name the side whose centre a sticker matches, so moving a side
//! moves its letter too. On a 4x4 the letters name fixed colours and stay as they are.

use crate::{four, three};

pub const REARRANGED: &str = "Some sides were scanned in another order or turned, so they've been put back in place.";
const UNCLEAR: &str = "More than one cube fits these colours. Please scan the sides again, following the steps.";
const NOT_LETTERS: &str = "A scan must give every sticker one of the letters U, R, F, D, L or B.";

const FACES: &[u8; 6] = b"URFDLB";
const OTHERS: [usize; 5] = [0, 1, 3, 4, 5];

/// For each side's place (U R F D L B): which scanned side goes there, and how many
/// quarter turns clockwise it is turned first.
pub type Sides = [(usize, usize); 6];

#[derive(Debug)]
pub struct Arranged {
    pub state: String,
    pub sides: Sides,
    /// What was corrected, in words, if anything.
    pub fixed: Option<&'static str>,
}

/// No arrangement makes a real cube. Gives the closest one anyway, so the colours can be
/// fixed by hand, and the scanned side most likely to have been misread.
#[derive(Debug)]
pub struct Unfit {
    pub state: String,
    pub sides: Sides,
    pub problem: String,
    pub suspect: Option<usize>,
}

/// Where sticker `i` of an n×n side comes from once the side is turned `turns` quarters clockwise.
pub fn turned_from(n: usize, mut i: usize, turns: usize) -> usize {
    for _ in 0..turns % 4 {
        i = (n - 1 - i % n) * n + i / n;
    }
    i
}

/// Turn one side's n×n stickers clockwise by `turns` quarter turns.
pub fn rotate_side(n: usize, side: &str, turns: usize) -> String {
    let stickers = side.as_bytes();
    (0..n * n).map(|i| stickers[turned_from(n, i, turns)] as char).collect()
}

/// The three stickers of each corner, going clockwise, as (side, row, column) on a 3x3.
/// Row and column 2 mean the far edge of any size of cube.
const CORNERS: [[(usize, usize, usize); 3]; 8] = [
    [(0, 2, 2), (1, 0, 0), (2, 0, 2)],
    [(0, 2, 0), (2, 0, 0), (4, 0, 2)],
    [(0, 0, 0), (4, 0, 0), (5, 0, 2)],
    [(0, 0, 2), (5, 0, 0), (1, 0, 2)],
    [(3, 0, 2), (2, 2, 2), (1, 2, 0)],
    [(3, 0, 0), (4, 2, 2), (2, 2, 0)],
    [(3, 2, 0), (5, 2, 2), (4, 2, 0)],
    [(3, 2, 2), (1, 2, 2), (5, 2, 0)],
];

/// Which corner piece shows these three colours, read clockwise, if any.
fn corner_pieces() -> [[[Option<u8>; 6]; 6]; 6] {
    let mut pieces = [[[None; 6]; 6]; 6];
    for (piece, corner) in CORNERS.iter().enumerate() {
        let colours = corner.map(|(side, _, _)| side);
        for turn in 0..3 {
            let [a, b, c] = [0, 1, 2].map(|k| colours[(k + turn) % 3]);
            pieces[a][b][c] = Some(piece as u8);
        }
    }
    pieces
}

fn find_problem(n: usize, state: &str) -> Option<String> {
    if n == 4 { four::find_problem(state) } else { three::find_problem(state) }
}

/// Every order of the five sides that may move.
fn orders() -> Vec<[usize; 5]> {
    let mut all = Vec::with_capacity(120);
    let mut items = OTHERS;
    fn permute(items: &mut [usize; 5], k: usize, all: &mut Vec<[usize; 5]>) {
        if k == items.len() {
            return all.push(*items);
        }
        for i in k..items.len() {
            items.swap(k, i);
            permute(items, k + 1, all);
            items.swap(k, i);
        }
    }
    permute(&mut items, 0, &mut all);
    all
}

/// One way to put the cube together, ready to be read.
struct Candidate<'a> {
    n: usize,
    /// sides[k][t]: scanned side k turned t times, as colour numbers 0..6.
    turned: &'a [[Vec<u8>; 4]; 6],
    sides: Sides,
    /// What each scanned colour is called in this arrangement.
    relabel: [u8; 6],
}

impl Candidate<'_> {
    fn sticker(&self, side: usize, i: usize) -> u8 {
        let (k, t) = self.sides[side];
        self.relabel[self.turned[k][t][i] as usize]
    }

    fn corner_sticker(&self, (side, row, col): (usize, usize, usize)) -> u8 {
        let far = |x: usize| if x == 2 { self.n - 1 } else { 0 };
        self.sticker(side, far(row) * self.n + far(col))
    }

    /// Which corners hold a real piece that no other corner holds too.
    fn good_corners(&self, pieces: &[[[Option<u8>; 6]; 6]; 6]) -> [bool; 8] {
        let mut seen = 0u8;
        CORNERS.map(|corner| {
            let [a, b, c] = corner.map(|place| self.corner_sticker(place) as usize);
            match pieces[a][b][c] {
                Some(piece) if seen & (1 << piece) == 0 => {
                    seen |= 1 << piece;
                    true
                }
                _ => false,
            }
        })
    }

    fn state(&self) -> String {
        (0..6).flat_map(|side| (0..self.n * self.n).map(move |i| FACES[self.sticker(side, i) as usize] as char)).collect()
    }

    /// How far this is from the sides as they were scanned.
    fn changes(&self) -> usize {
        self.sides.iter().enumerate().map(|(side, &(k, t))| (k != side) as usize + (t != 0) as usize).sum()
    }
}

/// Put a scanned cube together. `letters` has the sides in the order they were meant to be
/// scanned (U R F D L B), and `confidence` says how sure the scanner was of each sticker.
pub fn arrange(n: usize, letters: &str, confidence: &[f32]) -> Result<Arranged, Box<Unfit>> {
    let area = n * n;
    let unchanged: Sides = std::array::from_fn(|side| (side, 0));
    let colour_numbers: Option<Vec<u8>> =
        letters.bytes().map(|b| FACES.iter().position(|&f| f == b).map(|p| p as u8)).collect();
    let colours = match colour_numbers {
        Some(colours) if colours.len() == 6 * area && confidence.len() == 6 * area => colours,
        _ => {
            return Err(Box::new(Unfit { state: letters.into(), sides: unchanged, problem: NOT_LETTERS.into(), suspect: None }));
        }
    };
    if find_problem(n, letters).is_none() {
        return Ok(Arranged { state: letters.into(), sides: unchanged, fixed: None });
    }

    let turned: [[Vec<u8>; 4]; 6] = std::array::from_fn(|k| {
        std::array::from_fn(|t| (0..area).map(|i| colours[k * area + turned_from(n, i, t)]).collect())
    });
    let pieces = corner_pieces();
    let mut best: Option<(usize, usize, Sides, [u8; 6])> = None; // good corners, changes, arrangement
    let mut fits: Vec<(usize, String, Sides)> = Vec::new();
    for order in orders() {
        let mut sides = unchanged;
        let mut relabel = [0u8; 6];
        for (slot, &k) in OTHERS.iter().zip(&order) {
            sides[*slot] = (k, 0);
        }
        for (slot, &(k, _)) in sides.iter().enumerate() {
            relabel[k] = if n == 4 { k as u8 } else { slot as u8 };
        }
        for code in 0..4usize.pow(5) {
            for (i, slot) in OTHERS.iter().enumerate() {
                sides[*slot].1 = code >> (2 * i) & 3;
            }
            let candidate = Candidate { n, turned: &turned, sides, relabel };
            let good = candidate.good_corners(&pieces).iter().filter(|&&g| g).count();
            let changes = candidate.changes();
            if best.is_none_or(|(most, fewest, _, _)| good > most || good == most && changes < fewest) {
                best = Some((good, changes, sides, relabel));
            }
            if good == 8 {
                let state = candidate.state();
                if find_problem(n, &state).is_none() {
                    fits.push((changes, state, sides));
                }
            }
        }
    }

    if let Some(fewest) = fits.iter().map(|(changes, _, _)| *changes).min() {
        let mut closest = fits.into_iter().filter(|(changes, _, _)| *changes == fewest);
        let (_, state, sides) = closest.next().unwrap();
        if closest.any(|(_, other, _)| other != state) {
            return Err(Box::new(Unfit { state: letters.into(), sides: unchanged, problem: UNCLEAR.into(), suspect: None }));
        }
        return Ok(Arranged { state, sides, fixed: Some(REARRANGED) });
    }

    let (_, _, sides, relabel) = best.unwrap();
    let candidate = Candidate { n, turned: &turned, sides, relabel };
    let state = candidate.state();
    let problem = find_problem(n, &state).unwrap_or_default();
    // Blame the stickers on broken corners, or every sticker if the corners are all fine,
    // and point at the side of the one the scanner was least sure of.
    let good = candidate.good_corners(&pieces);
    let mut blamed: Vec<(usize, usize)> = CORNERS
        .iter()
        .zip(good)
        .filter(|(_, good)| !good)
        .flat_map(|(corner, _)| corner.iter().map(|&(side, row, col)| (side, [row, col].map(|x| x / 2 * (n - 1)))))
        .map(|(side, [row, col])| (side, row * n + col))
        .collect();
    if blamed.is_empty() {
        let centre = |i: usize| n % 2 == 1 && i == area / 2;
        blamed = (0..6).flat_map(|side| (0..area).filter(move |&i| !centre(i)).map(move |i| (side, i))).collect();
    }
    let scanned = |(side, i): (usize, usize)| {
        let (k, t) = sides[side];
        (k, k * area + turned_from(n, i, t))
    };
    let suspect = blamed
        .into_iter()
        .map(scanned)
        .min_by(|(_, a), (_, b)| confidence[*a].total_cmp(&confidence[*b]))
        .map(|(k, _)| k);
    Err(Box::new(Unfit { state, sides, problem, suspect }))
}
