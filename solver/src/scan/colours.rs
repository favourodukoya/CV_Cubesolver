//! Deciding which of the six colours each sticker is, once all six sides are scanned.
//!
//! There is no trained model. The six centre stickers never move, so they are a
//! perfect sample of each colour on this cube, in this light. Every other sticker
//! is matched to them, using each colour exactly nine times, and each colour's
//! sample is then refined from the nine stickers it got. The same method as the
//! desktop app's colors.py.

use super::assign::best_assignment;

/// Typical sticker colours, used to name the centres.
pub const PALETTE: [(&str, [u8; 3]); 6] = [
    ("white", [242, 242, 238]),
    ("yellow", [250, 210, 40]),
    ("red", [200, 35, 45]),
    ("orange", [250, 125, 30]),
    ("green", [30, 155, 85]),
    ("blue", [35, 90, 200]),
];

/// Shadows change brightness far more than hue, so brightness counts for less.
const LIGHTNESS_WEIGHT: f64 = 0.4;
const FACES: &[u8; 6] = b"URFDLB";

pub struct Classification {
    /// 54 face letters.
    pub state: String,
    /// Colour name of each side, U R F D L B.
    pub names: [&'static str; 6],
    /// 0 (a coin flip) to 1 (certain), per sticker.
    pub confidence: [f32; 54],
}

/// sRGB to CIE Lab (D65), with lightness weighted down.
pub fn to_lab([r, g, b]: [u8; 3]) -> [f64; 3] {
    let linear = |c: u8| {
        let c = c as f64 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let (r, g, b) = (linear(r), linear(g), linear(b));
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f64| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [(116.0 * fy - 16.0) * LIGHTNESS_WEIGHT, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 { values[middle] } else { (values[middle - 1] + values[middle]) / 2.0 }
}

/// Classify 54 sampled colours, given side by side in U R F D L B order.
pub fn classify(samples: &[[u8; 3]; 54]) -> Classification {
    let lab: Vec<[f64; 3]> = samples.iter().map(|&c| to_lab(c)).collect();
    let centres: Vec<usize> = (0..6).map(|f| f * 9 + 4).collect();
    let others: Vec<usize> = (0..54).filter(|i| i % 9 != 4).collect();

    let mut labels = [0usize; 54];
    centres.iter().enumerate().for_each(|(face, &i)| labels[i] = face);
    let mut references: Vec<[f64; 3]> = centres.iter().map(|&i| lab[i]).collect();

    // Match stickers to colours (8 more of each), then refine each colour from its nine stickers.
    for _ in 0..5 {
        let cost: Vec<Vec<f64>> = others
            .iter()
            .map(|&i| (0..48).map(|slot| distance(lab[i], references[slot / 8]).powi(2)).collect())
            .collect();
        let previous = labels;
        for (row, slot) in best_assignment(&cost).into_iter().enumerate() {
            labels[others[row]] = slot / 8;
        }
        references = (0..6)
            .map(|colour| {
                let members: Vec<&[f64; 3]> = (0..54).filter(|&i| labels[i] == colour).map(|i| &lab[i]).collect();
                [0, 1, 2].map(|c| median(members.iter().map(|m| m[c]).collect()))
            })
            .collect();
        if labels == previous {
            break;
        }
    }

    let mut confidence = [0f32; 54];
    for i in 0..54 {
        let own = distance(lab[i], references[labels[i]]);
        let runner_up = (0..6).filter(|&c| c != labels[i]).map(|c| distance(lab[i], references[c])).fold(f64::MAX, f64::min);
        confidence[i] = ((runner_up - own) / (runner_up + own + 1e-6)).clamp(0.0, 1.0) as f32;
    }

    let palette_lab: Vec<[f64; 3]> = PALETTE.iter().map(|&(_, rgb)| to_lab(rgb)).collect();
    let cost: Vec<Vec<f64>> =
        centres.iter().map(|&i| palette_lab.iter().map(|&p| distance(lab[i], p)).collect()).collect();
    let chosen = best_assignment(&cost);

    Classification {
        state: labels.iter().map(|&l| FACES[l] as char).collect(),
        names: [0, 1, 2, 3, 4, 5].map(|face| PALETTE[chosen[face]].0),
        confidence,
    }
}
