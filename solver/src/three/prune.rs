//! Distance tables: the fewest moves that could possibly finish a phase.
//!
//! Each table pairs two coordinates and records, for every combination, how
//! many moves it takes to bring both to "solved". The search uses these as a
//! lower bound, so it can skip any branch that cannot finish in time.

/// Breadth-first search outwards from the solved combination (0, 0).
///
/// `move_a` and `move_b` are move tables with `moves` entries per coordinate.
pub fn distance_table(size_a: usize, size_b: usize, move_a: &[u16], move_b: &[u16], moves: usize) -> Vec<u8> {
    let mut distance = vec![u8::MAX; size_a * size_b];
    distance[0] = 0;
    let mut frontier = vec![0usize];
    let mut depth = 0;
    while !frontier.is_empty() {
        depth += 1;
        let mut next = Vec::new();
        for &index in &frontier {
            let (a, b) = (index / size_b, index % size_b);
            for m in 0..moves {
                let neighbour = move_a[a * moves + m] as usize * size_b + move_b[b * moves + m] as usize;
                if distance[neighbour] == u8::MAX {
                    distance[neighbour] = depth;
                    next.push(neighbour);
                }
            }
        }
        frontier = next;
    }
    distance
}
