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

    let confidence = std::array::from_fn(|i| certainty(lab[i], &references, labels[i]));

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

/// How much the light tints each channel. Used as starting guesses for a 4x4.
const LIGHTS: [[f64; 3]; 4] = [[1.0, 1.0, 1.0], [1.0, 0.85, 0.65], [0.8, 0.92, 1.0], [1.0, 0.92, 0.82]];

/// Classify the 96 stickers of a 4x4, given side by side in U R F D L B order.
///
/// A 4x4 has no fixed centres to compare with. Instead this starts from typical
/// sticker colours, tries them under a few kinds of light, and keeps the one that
/// explains the stickers best when every colour is used exactly 16 times.
/// The letters stand for the usual colours: U white, R red, F green, D yellow,
/// L orange, B blue. Returns them with a confidence for each sticker.
pub fn classify4(samples: &[[u8; 3]; 96]) -> (String, Vec<f32>) {
    const NAMES: [&str; 6] = ["white", "red", "green", "yellow", "orange", "blue"];
    let typical = NAMES.map(|name| PALETTE.iter().find(|(n, _)| *n == name).unwrap().1);
    let lab: Vec<[f64; 3]> = samples.iter().map(|&c| to_lab(c)).collect();
    // A dim room lowers everything, so match the brightness of the brightest stickers.
    let mut peaks: Vec<u8> = samples.iter().map(|c| *c.iter().max().unwrap()).collect();
    peaks.sort_unstable();
    let brightness = peaks[peaks.len() * 9 / 10] as f64 / 245.0;

    let mut best: Option<(f64, Vec<usize>, Vec<[f64; 3]>)> = None;
    for light in LIGHTS {
        let expected = typical.map(|rgb| to_lab([0, 1, 2].map(|c| (rgb[c] as f64 * light[c] * brightness).min(255.0) as u8)));
        let mut references = expected.to_vec();
        let mut labels = vec![usize::MAX; 96];
        for _ in 0..8 {
            let cost: Vec<Vec<f64>> = lab
                .iter()
                .map(|&sticker| (0..96).map(|slot| distance(sticker, references[slot / 16]).powi(2)).collect())
                .collect();
            let updated: Vec<usize> = best_assignment(&cost).into_iter().map(|slot| slot / 16).collect();
            if updated == labels {
                break;
            }
            labels = updated;
            references = (0..6)
                .map(|colour| {
                    let members: Vec<&[f64; 3]> = (0..96).filter(|&i| labels[i] == colour).map(|i| &lab[i]).collect();
                    [0, 1, 2].map(|c| median(members.iter().map(|m| m[c]).collect()))
                })
                .collect();
        }
        // How far the stickers are from their colour, and those colours from what this light should give.
        let spread: f64 = (0..96).map(|i| distance(lab[i], references[labels[i]]).powi(2)).sum();
        let drift: f64 = (0..6).map(|c| distance(references[c], expected[c]).powi(2)).sum();
        let score = spread + drift;
        if best.as_ref().is_none_or(|(lowest, _, _)| score < *lowest) {
            best = Some((score, labels, references));
        }
    }
    let (_, labels, references) = best.unwrap();
    let confidence = (0..96).map(|i| certainty(lab[i], &references, labels[i])).collect();
    (labels.iter().map(|&l| FACES[l] as char).collect(), confidence)
}

/// 0 (as close to another colour) to 1 (nothing else is near).
fn certainty(sticker: [f64; 3], references: &[[f64; 3]], label: usize) -> f32 {
    let own = distance(sticker, references[label]);
    let runner_up =
        (0..6).filter(|&c| c != label).map(|c| distance(sticker, references[c])).fold(f64::MAX, f64::min);
    ((runner_up - own) / (runner_up + own + 1e-6)).clamp(0.0, 1.0) as f32
}
