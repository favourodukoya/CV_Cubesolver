//! A cube of any size as a list of stickers, and how moves shuffle them.
//!
//! Stickers are stored face by face in the order U R F D L B, row by row as you
//! see each face when looking straight at it. Each sticker holds the index of
//! the face whose colour it has (0 = U ... 5 = B), or `UNKNOWN`.
//!
//! Every sticker also has a position and a direction in 3D. Moves are worked out
//! from that geometry, so the same code handles 2x2, 3x3, 4x4 and beyond.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::notation::{Face, Move};

pub const UNKNOWN: u8 = 6;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Cube {
    pub n: usize,
    pub stickers: Vec<u8>,
}

impl Cube {
    pub fn solved(n: usize) -> Cube {
        let stickers = (0..6u8).flat_map(|face| std::iter::repeat_n(face, n * n)).collect();
        Cube { n, stickers }
    }

    /// Read a sticker string: face letters, or `?` for a sticker not filled in yet.
    pub fn parse(n: usize, text: &str) -> Result<Cube, String> {
        let expected = 6 * n * n;
        if text.chars().count() != expected {
            return Err(format!("A {n}x{n} cube has {expected} stickers, not {}.", text.chars().count()));
        }
        let stickers = text
            .chars()
            .map(|c| match c {
                '?' => Ok(UNKNOWN),
                _ => Face::from_letter(c)
                    .map(|face| face.index() as u8)
                    .ok_or_else(|| format!("\"{c}\" is not a face letter (use U R F D L B or ?).")),
            })
            .collect::<Result<_, _>>()?;
        Ok(Cube { n, stickers })
    }

    pub fn apply(&mut self, m: &Move) {
        let source = permutation(self.n, m.face, m.layers);
        for _ in 0..m.turns {
            self.stickers = source.iter().map(|&i| self.stickers[i]).collect();
        }
    }

    pub fn apply_all(&mut self, moves: &[Move]) {
        for m in moves {
            self.apply(m);
        }
    }

    pub fn is_solved(&self) -> bool {
        self.stickers.chunks(self.n * self.n).all(|face| face.iter().all(|&s| s == face[0]))
    }
}

impl fmt::Display for Cube {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let text: String = self
            .stickers
            .iter()
            .map(|&s| Face::ALL.get(s as usize).map_or('?', |face| face.letter()))
            .collect();
        f.write_str(&text)
    }
}

type Vector = [i32; 3];

/// Position and facing direction of every sticker, in sticker order.
///
/// Coordinates are doubled so that even-sized cubes stay on whole numbers:
/// piece centres sit at -(n-1), ..., n-3, n-1, and stickers on a face at ±n.
pub fn layout(n: usize) -> Vec<(Vector, Vector)> {
    let n = n as i32;
    let k = |i: i32| 2 * i - (n - 1);
    let mut stickers = Vec::with_capacity((6 * n * n) as usize);
    for face in Face::ALL {
        for row in 0..n {
            for col in 0..n {
                let (r, c) = (k(row), k(col));
                let position = match face {
                    Face::U => [c, n, r],
                    Face::R => [n, -r, -c],
                    Face::F => [c, -r, n],
                    Face::D => [c, -n, -r],
                    Face::L => [-n, -r, c],
                    Face::B => [-c, -r, -n],
                };
                stickers.push((position, face.normal()));
            }
        }
    }
    stickers
}

fn dot(a: Vector, b: Vector) -> i32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Rotate a vector a quarter turn clockwise, as seen looking at the face `axis` points to.
fn turn_clockwise(v: Vector, axis: Vector) -> Vector {
    let along = dot(v, axis);
    let cross = [
        v[1] * axis[2] - v[2] * axis[1],
        v[2] * axis[0] - v[0] * axis[2],
        v[0] * axis[1] - v[1] * axis[0],
    ];
    [0, 1, 2].map(|i| cross[i] + axis[i] * along)
}

/// Which layer (1 = the outer one) a sticker belongs to, counted from `face`.
fn layer_of(n: i32, position: Vector, face: Face) -> i32 {
    match dot(position, face.normal()) {
        v if v == n => 1,
        v if v == -n => n,
        v => (n - 1 - v) / 2 + 1,
    }
}

/// For a whole move, the sticker each position takes its colour from.
pub fn move_permutation(n: usize, m: &Move) -> Vec<usize> {
    let quarter = permutation(n, m.face, m.layers);
    let mut source: Vec<usize> = (0..quarter.len()).collect();
    for _ in 0..m.turns {
        source = quarter.iter().map(|&i| source[i]).collect();
    }
    source
}

type Key = (usize, Face, (u8, u8));

thread_local! {
    static PERMUTATIONS: RefCell<HashMap<Key, Rc<Vec<usize>>>> = RefCell::new(HashMap::new());
}

/// For a quarter turn, the sticker each position takes its colour from. Cached.
fn permutation(n: usize, face: Face, layers: (u8, u8)) -> Rc<Vec<usize>> {
    let key = (n, face, layers);
    if let Some(found) = PERMUTATIONS.with(|cache| cache.borrow().get(&key).cloned()) {
        return found;
    }

    let stickers = layout(n);
    let index: HashMap<_, _> = stickers.iter().enumerate().map(|(i, &s)| (s, i)).collect();
    let axis = face.normal();
    let mut source: Vec<usize> = (0..stickers.len()).collect();
    for (i, &(position, normal)) in stickers.iter().enumerate() {
        let layer = layer_of(n as i32, position, face);
        if (layers.0 as i32..=layers.1 as i32).contains(&layer) {
            let target = (turn_clockwise(position, axis), turn_clockwise(normal, axis));
            source[index[&target]] = i;
        }
    }

    let source = Rc::new(source);
    PERMUTATIONS.with(|cache| cache.borrow_mut().insert(key, source.clone()));
    source
}
