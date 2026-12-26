//! Shortest-path algorithms for non-negative weighted graphs.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Finds a minimum-cost route from a source vertex to a target vertex.
///
/// The graph is an adjacency list. Each edge is (destination, non_negative_cost).
/// Returns Ok(None) when the target is unreachable. Invalid vertex indices return
/// an error. A route whose total cost overflows u64 is ignored.
pub fn dijkstra(
    graph: &[Vec<(usize, u64)>],
    source: usize,
    target: usize,
) -> Result<Option<(u64, Vec<usize>)>, &'static str> {
    let n = graph.len();
    if source >= n || target >= n {
        return Err("source and target must be valid graph vertices");
    }
    if graph.iter().flatten().any(|&(to, _)| to >= n) {
        return Err("every edge destination must be a valid graph vertex");
    }

    let mut distance = vec![u64::MAX; n];
    let mut parent = vec![None; n];
    let mut frontier = BinaryHeap::new();

    distance[source] = 0;
    frontier.push(Reverse((0_u64, source)));

    while let Some(Reverse((cost, vertex))) = frontier.pop() {
        if cost != distance[vertex] {
            continue;
        }
        if vertex == target {
            break;
        }

        for &(next, weight) in &graph[vertex] {
            let Some(candidate) = cost.checked_add(weight) else {
                continue;
            };
            if candidate < distance[next] {
                distance[next] = candidate;
                parent[next] = Some(vertex);
                frontier.push(Reverse((candidate, next)));
            }
        }
    }

    if distance[target] == u64::MAX {
        return Ok(None);
    }

    let mut path = vec![target];
    let mut cursor = target;
    while cursor != source {
        cursor = parent[cursor].ok_or("reachable target is missing a predecessor")?;
        path.push(cursor);
    }
    path.reverse();

    Ok(Some((distance[target], path)))
}
