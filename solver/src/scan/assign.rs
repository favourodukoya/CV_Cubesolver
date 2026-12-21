//! The Hungarian method: pair every row with a different column so the total cost is lowest.
//! Used to give each sticker a colour while using every colour exactly as often as it should be.

/// For a square cost table, the column chosen for each row.
pub fn best_assignment(cost: &[Vec<f64>]) -> Vec<usize> {
    let n = cost.len();
    // Potentials u (rows) and v (columns); column_owner[j] = row matched to column j (1-based, 0 = none).
    let (mut u, mut v) = (vec![0.0; n + 1], vec![0.0; n + 1]);
    let mut column_owner = vec![0usize; n + 1];
    let mut way = vec![0usize; n + 1];
    for row in 1..=n {
        column_owner[0] = row;
        let mut column = 0;
        let mut min_to = vec![f64::INFINITY; n + 1];
        let mut used = vec![false; n + 1];
        loop {
            used[column] = true;
            let owner = column_owner[column];
            let (mut delta, mut next) = (f64::INFINITY, 0);
            for j in 1..=n {
                if used[j] {
                    continue;
                }
                let reduced = cost[owner - 1][j - 1] - u[owner] - v[j];
                if reduced < min_to[j] {
                    min_to[j] = reduced;
                    way[j] = column;
                }
                if min_to[j] < delta {
                    delta = min_to[j];
                    next = j;
                }
            }
            for j in 0..=n {
                if used[j] {
                    u[column_owner[j]] += delta;
                    v[j] -= delta;
                } else {
                    min_to[j] -= delta;
                }
            }
            column = next;
            if column_owner[column] == 0 {
                break;
            }
        }
        // Walk back along the augmenting path.
        while column != 0 {
            let previous = way[column];
            column_owner[column] = column_owner[previous];
            column = previous;
        }
    }
    let mut chosen = vec![0; n];
    for j in 1..=n {
        if column_owner[j] != 0 {
            chosen[column_owner[j] - 1] = j - 1;
        }
    }
    chosen
}
