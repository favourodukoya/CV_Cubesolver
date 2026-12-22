//! Finding one side of the cube anywhere in a camera picture, and reading its colours.
//!
//! A sticker is a patch of one flat colour with an edge all the way round it. So:
//! look for such patches in several ways (brighter than black plastic, or fenced in
//! by weak, medium or strong edges), keep the ones shaped like a sticker, and look
//! for an n×n grid among them. The grid may be turned or tilted. A grid that is
//! mostly found can fill in the rest, so glare or a logo on one sticker does no harm.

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

/// How strong an edge must be to separate two patches. Weak edges find the seams of a
/// stickerless cube; strong ones ignore noise and shading.
const EDGE_STRENGTHS: [u8; 3] = [12, 22, 40];

/// Sticker-shaped patches, found in every way we know.
fn find_patches(rgba: &[u8], width: usize, height: usize) -> Vec<Patch> {
    // Brightest channel, so a deep blue or red counts as bright next to black plastic.
    let brightness: Vec<u8> = rgba.as_chunks::<4>().0.iter().map(|&[r, g, b, _]| r.max(g).max(b)).collect();
    // Splitting into just dark and bright tends to put the wall on one side and green or
    // blue stickers on the other. Three groups keep the black plastic in a group of its own.
    let threshold = plastic_cutoff(&brightness).max(20);
    let mut patches = Vec::new();
    collect_patches(brightness.iter().map(|&b| b > threshold).collect(), width, height, &mut patches);

    let edges = edge_strength(rgba, width, height);
    for strength in EDGE_STRENGTHS {
        collect_patches(edges.iter().map(|&e| e < strength).collect(), width, height, &mut patches);
    }
    patches
}

/// How much the colour changes around each pixel, after a light blur to calm the noise.
fn edge_strength(rgba: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut blurred = vec![[0u8; 3]; width * height];
    let mut edges = vec![255u8; width * height];
    if width < 5 || height < 5 {
        return edges;
    }
    let pixels = rgba.as_chunks::<4>().0;
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let mut sum = [0u16; 3];
            for row in [y - 1, y, y + 1] {
                for pixel in &pixels[row * width + x - 1..row * width + x + 2] {
                    (0..3).for_each(|c| sum[c] += pixel[c] as u16);
                }
            }
            blurred[y * width + x] = sum.map(|s| (s / 9) as u8);
        }
    }
    let change = |a: usize, b: usize| (0..3).map(|c| blurred[a][c].abs_diff(blurred[b][c])).max().unwrap();
    for y in 2..height - 2 {
        for x in 2..width - 2 {
            let i = y * width + x;
            edges[i] = change(i - 1, i + 1).max(change(i - width, i + width));
        }
    }
    edges
}

/// Group the pixels marked `open` into patches and keep the ones shaped like a sticker.
fn collect_patches(mut open: Vec<bool>, width: usize, height: usize, patches: &mut Vec<Patch>) {
    let shortest = width.min(height) as f32;
    let (smallest, largest) = ((shortest * 0.03).powi(2), (shortest * 0.33).powi(2));
    let mut stack = Vec::new();
    for start in 0..open.len() {
        if !std::mem::replace(&mut open[start], false) {
            continue;
        }
        // Flood-fill one patch, adding up what we need for its centre and spread.
        let (mut count, mut sx, mut sy, mut sxx, mut syy, mut sxy) = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
        stack.push(start);
        while let Some(i) = stack.pop() {
            let (px, py) = (i % width, i / width);
            let (x, y) = (px as f64, py as f64);
            count += 1.0;
            sx += x;
            sy += y;
            sxx += x * x;
            syy += y * y;
            sxy += x * y;
            let neighbours = [
                (px > 0).then(|| i - 1),
                (px + 1 < width).then(|| i + 1),
                (py > 0).then(|| i - width),
                (py + 1 < height).then(|| i + width),
            ];
            for next in neighbours.into_iter().flatten() {
                if std::mem::replace(&mut open[next], false) {
                    stack.push(next);
                }
            }
        }
        if (count as f32) < smallest || (count as f32) > largest {
            continue;
        }
        let (mx, my) = (sx / count, sy / count);
        let (vxx, vyy, vxy) = (sxx / count - mx * mx, syy / count - my * my, sxy / count - mx * my);
        // A filled square spreads by side²/12 in every direction, and tilting it away from
        // the camera keeps area² = 144 × the product of its longest and shortest spread.
        let half_sum = (vxx + vyy) / 2.0;
        let half_gap = (((vxx - vyy) / 2.0).powi(2) + vxy * vxy).sqrt();
        let (long, short) = (half_sum + half_gap, half_sum - half_gap);
        let filled = (0.85..1.2).contains(&(count / (12.0 * (long * short).max(1e-9).sqrt())));
        if !filled {
            continue;
        }
        // Neighbours of the same colour can run together. Two or three in a row are still easy to split.
        let along = if vxy.abs() < 1e-9 && vxx >= vyy { 0.0 } else { (long - vxx).atan2(vxy) };
        let joined = match (long / short).sqrt() {
            ratio if ratio < 1.7 => 1,
            ratio if ratio < 2.5 => 2,
            ratio if ratio < 3.5 => 3,
            _ => continue,
        };
        let length = (12.0 * long).sqrt();
        for k in 0..joined {
            let shift = length * ((k as f64 + 0.5) / joined as f64 - 0.5);
            let patch = Patch {
                centre: [(mx + shift * along.cos()) as f32, (my + shift * along.sin()) as f32],
                side: (count / joined as f64).sqrt() as f32,
            };
            // Most stickers are found in more than one way. Once is enough.
            let repeat = patches.iter().any(|p| {
                distance(p.centre, patch.centre) < 0.15 * p.side && (0.8..1.25).contains(&(patch.side / p.side))
            });
            if !repeat {
                patches.push(patch);
            }
        }
    }
}

/// Find the n×n grid that explains the most patches. Returns n² centres, row by row.
fn fit_grid(patches: &[Patch], n: usize) -> Option<Vec<[f32; 2]>> {
    let need = ((n * n) as f32 * MIN_SEEN).ceil() as usize;
    let mut best: Option<(f32, Vec<[f32; 2]>)> = None;
    for origin in patches {
        if best.as_ref().is_some_and(|(score, _)| *score > (n * n) as f32 - 0.4) {
            break; // every sticker seen, in a tidy grid
        }
        let mut similar: Vec<([f32; 2], f32)> = patches
            .iter()
            .filter(|p| (0.65..1.5).contains(&(p.side / origin.side)))
            .map(|p| ([p.centre[0] - origin.centre[0], p.centre[1] - origin.centre[1]], p.side))
            .filter(|(offset, _)| length(*offset) < 2.2 * n as f32 * origin.side)
            .collect();
        if similar.len() < need {
            continue;
        }
        similar.sort_by(|a, b| length(a.0).total_cmp(&length(b.0)));
        // The grid's two directions come from pairs of close neighbours. The same sticker
        // may have been found several times, so skip repeats.
        let mut close: Vec<[f32; 2]> = Vec::new();
        for (offset, _) in similar.iter().filter(|(o, _)| (0.7..2.0).contains(&(length(*o) / origin.side))) {
            if close.len() < 8 && close.iter().all(|c| distance(*c, *offset) > 0.3 * origin.side) {
                close.push(*offset);
            }
        }
        for (i, &a) in close.iter().enumerate() {
            for &b in &close[i + 1..] {
                let ratio = length(a) / length(b);
                let sine = (a[0] * b[1] - a[1] * b[0]) / (length(a) * length(b));
                // One grid cell holds one sticker and a little plastic.
                let cell = sine.abs() * length(a) * length(b) / origin.side.powi(2);
                if !(0.55..1.8).contains(&ratio) || sine.abs() < 0.7 || !(1.0..2.0).contains(&cell) {
                    continue;
                }
                let (x_axis, y_axis) = upright(a, b);
                if let Some((score, grid)) = best_window(&similar, origin, x_axis, y_axis, n, need)
                    && best.as_ref().is_none_or(|(top, _)| score > *top)
                {
                    best = Some((score, grid));
                }
            }
        }
    }
    best.map(|(_, grid)| grid)
}

fn length(v: [f32; 2]) -> f32 {
    v[0].hypot(v[1])
}

/// Of the ways to name a grid's two directions, the one closest to "right" and "down".
fn upright(a: [f32; 2], b: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    let negative = |v: [f32; 2]| [-v[0], -v[1]];
    let b = if a[0] * b[1] - a[1] * b[0] < 0.0 { negative(b) } else { b };
    [(a, b), (b, negative(a)), (negative(a), negative(b)), (negative(b), a)]
        .into_iter()
        .max_by(|p, q| (p.0[0] + p.1[1]).total_cmp(&(q.0[0] + q.1[1])))
        .unwrap()
}

/// Put patches on the grid with these directions, and pick the n×n part of it that fits best.
fn best_window(
    similar: &[([f32; 2], f32)],
    origin: &Patch,
    x_axis: [f32; 2],
    y_axis: [f32; 2],
    n: usize,
    need: usize,
) -> Option<(f32, Vec<[f32; 2]>)> {
    let reach = n as i32 - 1;
    let area = x_axis[0] * y_axis[1] - x_axis[1] * y_axis[0];
    let mut cells: Vec<([i32; 2], [f32; 2], f32)> = Vec::new();
    for &(offset, side) in similar {
        let steps = [
            (offset[0] * y_axis[1] - offset[1] * y_axis[0]) / area,
            (x_axis[0] * offset[1] - x_axis[1] * offset[0]) / area,
        ];
        let cell = steps.map(|s| s.round() as i32);
        let fits = (0..2).all(|k| (steps[k] - cell[k] as f32).abs() < 0.3 && cell[k].abs() <= reach);
        if fits && !cells.iter().any(|(c, _, _)| *c == cell) {
            cells.push((cell, [offset[0] + origin.centre[0], offset[1] + origin.centre[1]], side));
        }
    }
    if cells.len() < need {
        return None;
    }
    let mut best: Option<(f32, Vec<[f32; 2]>)> = None;
    for left in -reach..=0 {
        for top in -reach..=0 {
            let (mut smallest, mut largest) = (f32::MAX, 0f32);
            let window: Vec<([f32; 2], [f32; 2])> = cells
                .iter()
                .filter_map(|&([x, y], point, side)| {
                    let (col, row) = (x - left, y - top);
                    if !(0..=reach).contains(&col) || !(0..=reach).contains(&row) {
                        return None;
                    }
                    (smallest, largest) = (smallest.min(side), largest.max(side));
                    Some(([col as f32, row as f32], point))
                })
                .collect();
            // Every row and column must show up: otherwise the grid could be shifted by one.
            let spans = |k: usize| (0..n).all(|i| window.iter().any(|(c, _)| c[k] as usize == i));
            if window.len() < need || !spans(0) || !spans(1) {
                continue;
            }
            // Stickers on one side are all the same size. Things lying around a room are not.
            if largest > 1.4 * smallest {
                continue;
            }
            let Some(transform) = fit_affine(&window) else { continue };
            let error = window
                .iter()
                .map(|(cell, point)| distance(apply_affine(&transform, *cell), *point))
                .fold(0.0, f32::max)
                / origin.side;
            // More stickers is better, then a tidier fit.
            let score = window.len() as f32 - 4.0 * error;
            // The fewer stickers we saw, the tidier they must be: a few boxes in a messy room can almost line up.
            let seen = (window.len() - need) as f32 / (n * n - need) as f32;
            if error < 0.06 + 0.09 * seen && best.as_ref().is_none_or(|(top, _)| score > *top) {
                let grid = (0..n * n).map(|i| apply_affine(&transform, [(i % n) as f32, (i / n) as f32])).collect();
                best = Some((score, grid));
            }
        }
    }
    best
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
