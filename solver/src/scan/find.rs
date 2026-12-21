//! Finding one side of the cube in a camera picture, and reading its colours.
//!
//! On a cube with black plastic between the stickers, every sticker is a bright
//! patch surrounded by dark. So: split the picture into dark and bright, group
//! the bright pixels into patches, keep the ones shaped like a sticker, and look
//! for an n×n grid among them. A grid that is mostly found can fill in the rest,
//! so glare or a logo on one sticker does no harm.

use super::FaceReading;

/// Stickers we must really see, as a share of all of them, before filling in the rest.
const MIN_SEEN: f32 = 2.0 / 3.0;

/// One bright patch that looks like a sticker.
#[derive(Clone, Copy, Debug)]
struct Patch {
    centre: [f32; 2],
    side: f32,
}

/// Find the cube, or read the fixed guide grid in the middle of the picture if it isn't there.
pub fn read_face(rgba: &[u8], width: usize, height: usize, n: usize) -> FaceReading {
    detect_face(rgba, width, height, n).unwrap_or_else(|| read_guide(rgba, width, height, n))
}

pub fn detect_face(rgba: &[u8], width: usize, height: usize, n: usize) -> Option<FaceReading> {
    let centres = fit_grid(&find_patches(rgba, width, height), n)?;
    let pitch = distance(centres[0], centres[n - 1]) / (n - 1) as f32;
    let colours = read_colours(rgba, width, height, &centres, pitch)?;
    Some(FaceReading { centres, pitch, colours, detected: true })
}

/// The fixed grid drawn in the middle of the preview.
pub fn read_guide(rgba: &[u8], width: usize, height: usize, n: usize) -> FaceReading {
    let pitch = width.min(height) as f32 * 0.57 / n as f32;
    let middle = (n as f32 - 1.0) / 2.0;
    let centres: Vec<[f32; 2]> = (0..n * n)
        .map(|i| {
            let (col, row) = ((i % n) as f32 - middle, (i / n) as f32 - middle);
            [width as f32 / 2.0 + col * pitch, height as f32 / 2.0 + row * pitch]
        })
        .collect();
    let colours = read_colours(rgba, width, height, &centres, pitch).unwrap_or_else(|| vec![[0; 3]; n * n]);
    FaceReading { centres, pitch, colours, detected: false }
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// Otsu's method with three groups: the two brightness cut-offs that best split the
/// picture into dark (the plastic), middle (often the wall or table) and bright.
/// Returns the lower cut-off.
fn plastic_cutoff(values: &[u8]) -> u8 {
    let mut histogram = [0f64; 256];
    values.iter().for_each(|&v| histogram[v as usize] += 1.0);
    // Running totals, so the size and mean of any brightness range is quick to get.
    let mut count = [0f64; 257];
    let mut sum = [0f64; 257];
    for v in 0..256 {
        count[v + 1] = count[v] + histogram[v];
        sum[v + 1] = sum[v] + v as f64 * histogram[v];
    }
    let group = |from: usize, to: usize| {
        let n = count[to] - count[from];
        if n == 0.0 { 0.0 } else { (sum[to] - sum[from]).powi(2) / n }
    };
    let (mut best, mut cutoff) = (f64::MIN, 0);
    // Groups are [0, low], [low + 1, high], [high + 1, 255]. Maximising the sum of
    // (group total)² / group size is the same as maximising the spread between groups.
    for low in 0..254 {
        for high in low + 1..255 {
            let score = group(0, low + 1) + group(low + 1, high + 1) + group(high + 1, 256);
            if score > best {
                best = score;
                cutoff = low;
            }
        }
    }
    cutoff as u8
}

/// Bright, evenly filled, sticker-sized patches.
fn find_patches(rgba: &[u8], width: usize, height: usize) -> Vec<Patch> {
    // Brightest channel, so a deep blue or red counts as bright next to black plastic.
    let brightness: Vec<u8> = rgba.as_chunks::<4>().0.iter().map(|&[r, g, b, _]| r.max(g).max(b)).collect();
    // Splitting into just dark and bright tends to put the wall on one side and green or
    // blue stickers on the other. Three groups keep the black plastic in a group of its own.
    let threshold = plastic_cutoff(&brightness).max(20);
    let bright: Vec<bool> = brightness.iter().map(|&b| b > threshold).collect();

    let shortest = width.min(height) as f32;
    let (smallest, largest) = ((shortest * 0.035).powi(2), (shortest * 0.33).powi(2));
    let mut seen = vec![false; bright.len()];
    let mut patches = Vec::new();
    let mut stack = Vec::new();
    for start in 0..bright.len() {
        if !bright[start] || seen[start] {
            continue;
        }
        // Flood-fill one patch, adding up what we need for its centre and spread.
        let (mut count, mut sx, mut sy, mut sxx, mut syy, mut sxy) = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
        seen[start] = true;
        stack.push(start);
        while let Some(i) = stack.pop() {
            let (x, y) = ((i % width) as f64, (i / width) as f64);
            count += 1.0;
            sx += x;
            sy += y;
            sxx += x * x;
            syy += y * y;
            sxy += x * y;
            let (px, py) = (i % width, i / width);
            let neighbours = [
                (px > 0).then(|| i - 1),
                (px + 1 < width).then(|| i + 1),
                (py > 0).then(|| i - width),
                (py + 1 < height).then(|| i + width),
            ];
            for next in neighbours.into_iter().flatten() {
                if bright[next] && !seen[next] {
                    seen[next] = true;
                    stack.push(next);
                }
            }
        }
        if (count as f32) < smallest || (count as f32) > largest {
            continue;
        }
        let (mx, my) = (sx / count, sy / count);
        let (vxx, vyy, vxy) = (sxx / count - mx * mx, syy / count - my * my, sxy / count - mx * my);
        // A filled square spreads equally in every direction, by side²/12.
        let half_sum = (vxx + vyy) / 2.0;
        let half_gap = (((vxx - vyy) / 2.0).powi(2) + vxy * vxy).sqrt();
        let (big, small) = (half_sum + half_gap, half_sum - half_gap);
        let evenly_spread = small > 0.75 * big;
        let filled = (0.8..1.3).contains(&(count / (half_sum * 12.0)));
        if evenly_spread && filled {
            patches.push(Patch { centre: [mx as f32, my as f32], side: (count as f32).sqrt() });
        }
    }
    patches
}

/// Find the n×n grid that explains the most patches. Returns n² centres, row by row.
fn fit_grid(patches: &[Patch], n: usize) -> Option<Vec<[f32; 2]>> {
    let need = ((n * n) as f32 * MIN_SEEN).ceil() as usize;
    let reach = n as i32 - 1;
    let mut best: Option<(usize, f32, Vec<[f32; 2]>)> = None;

    for origin in patches {
        let similar: Vec<&Patch> =
            patches.iter().filter(|p| (0.7..1.4).contains(&(p.side / origin.side))).collect();
        // The nearest similar neighbour gives the grid's direction and spacing.
        let Some(nearest) = similar
            .iter()
            .map(|p| (distance(p.centre, origin.centre), p))
            .filter(|(d, _)| *d > 0.9 * origin.side && *d < 1.8 * origin.side)
            .min_by(|a, b| a.0.total_cmp(&b.0))
        else {
            continue;
        };
        let (step, neighbour) = nearest;
        let mut angle = (neighbour.centre[1] - origin.centre[1]).atan2(neighbour.centre[0] - origin.centre[0]);
        // A grid looks the same every quarter turn, so use the direction closest to upright.
        let quarter = std::f32::consts::FRAC_PI_2;
        angle = (angle + quarter / 2.0).rem_euclid(quarter) - quarter / 2.0;
        let x_axis = [angle.cos(), angle.sin()];
        let y_axis = [-angle.sin(), angle.cos()];

        let mut cells: Vec<([i32; 2], [f32; 2])> = Vec::new();
        for p in &similar {
            let offset = [p.centre[0] - origin.centre[0], p.centre[1] - origin.centre[1]];
            let steps = [
                (offset[0] * x_axis[0] + offset[1] * x_axis[1]) / step,
                (offset[0] * y_axis[0] + offset[1] * y_axis[1]) / step,
            ];
            let cell = steps.map(|s| s.round() as i32);
            let fits = (0..2).all(|k| (steps[k] - cell[k] as f32).abs() < 0.25 && cell[k].abs() <= reach);
            if fits && !cells.iter().any(|(c, _)| *c == cell) {
                cells.push((cell, p.centre));
            }
        }

        for left in -reach..=0 {
            for top in -reach..=0 {
                let window: Vec<([f32; 2], [f32; 2])> = cells
                    .iter()
                    .filter_map(|&([x, y], point)| {
                        let (col, row) = (x - left, y - top);
                        ((0..=reach).contains(&col) && (0..=reach).contains(&row))
                            .then_some(([col as f32, row as f32], point))
                    })
                    .collect();
                if window.len() < need {
                    continue;
                }
                let spans = |k: usize| {
                    let mut used: Vec<i32> = window.iter().map(|(c, _)| c[k] as i32).collect();
                    used.sort();
                    used.dedup();
                    used.len() == n
                };
                if !spans(0) || !spans(1) {
                    continue; // could be shifted by a row or column: not safe to guess
                }
                let Some(transform) = fit_affine(&window) else { continue };
                let error = window
                    .iter()
                    .map(|(cell, point)| distance(apply_affine(&transform, *cell), *point))
                    .fold(0.0, f32::max);
                let better = best.as_ref().is_none_or(|(count, worst, _)| {
                    window.len() > *count || (window.len() == *count && error < *worst)
                });
                if error < 0.2 * origin.side && better {
                    let grid = (0..n * n)
                        .map(|i| apply_affine(&transform, [(i % n) as f32, (i / n) as f32]))
                        .collect();
                    best = Some((window.len(), error, grid));
                }
            }
        }
    }
    best.map(|(_, _, grid)| grid)
}

type Affine = [[f32; 3]; 2];

fn apply_affine(t: &Affine, [col, row]: [f32; 2]) -> [f32; 2] {
    [0, 1].map(|k| t[k][0] * col + t[k][1] * row + t[k][2])
}

/// Least-squares map from grid cells to picture positions.
fn fit_affine(points: &[([f32; 2], [f32; 2])]) -> Option<Affine> {
    // Normal equations: (AᵀA) t = Aᵀb, with rows [col, row, 1].
    let mut ata = [[0f64; 3]; 3];
    let mut atb = [[0f64; 3]; 2];
    for &([col, row], point) in points {
        let a = [col as f64, row as f64, 1.0];
        for i in 0..3 {
            for j in 0..3 {
                ata[i][j] += a[i] * a[j];
            }
            for k in 0..2 {
                atb[k][i] += a[i] * point[k] as f64;
            }
        }
    }
    let solve = |b: [f64; 3]| solve3(ata, b);
    let x = solve(atb[0])?;
    let y = solve(atb[1])?;
    Some([x.map(|v| v as f32), y.map(|v| v as f32)])
}

/// Solve a 3×3 linear system by Cramer's rule.
fn solve3(m: [[f64; 3]; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let det = |m: [[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let whole = det(m);
    if whole.abs() < 1e-9 {
        return None;
    }
    Some([0, 1, 2].map(|col| {
        let mut replaced = m;
        (0..3).for_each(|row| replaced[row][col] = b[row]);
        det(replaced) / whole
    }))
}

/// Per-channel median of a small square near the middle of each sticker.
fn read_colours(rgba: &[u8], width: usize, height: usize, centres: &[[f32; 2]], pitch: f32) -> Option<Vec<[u8; 3]>> {
    let radius = ((pitch * 0.22) as i64).max(2);
    centres
        .iter()
        .map(|&[x, y]| {
            let (x, y) = (x.round() as i64, y.round() as i64);
            let inside = x >= radius && y >= radius && x + radius < width as i64 && y + radius < height as i64;
            if !inside {
                return None;
            }
            let mut channels = [Vec::new(), Vec::new(), Vec::new()];
            for py in y - radius..=y + radius {
                for px in x - radius..=x + radius {
                    let i = (py as usize * width + px as usize) * 4;
                    (0..3).for_each(|c| channels[c].push(rgba[i + c]));
                }
            }
            Some(channels.map(|mut values| {
                values.sort_unstable();
                values[values.len() / 2]
            }))
        })
        .collect()
}
