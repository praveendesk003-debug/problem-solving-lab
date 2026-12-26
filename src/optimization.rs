//! Dynamic programming and greedy scheduling solvers.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Solves the 0/1 knapsack problem and returns the value and chosen item indices.
///
/// Each item is (weight, value). Items can be selected at most once.
/// Ties keep the earlier dynamic-programming solution.
pub fn knapsack_01(items: &[(usize, u64)], capacity: usize) -> (u64, Vec<usize>) {
    let mut best = vec![vec![0_u64; capacity + 1]; items.len() + 1];

    for (index, &(weight, value)) in items.iter().enumerate() {
        for room in 0..=capacity {
            best[index + 1][room] = best[index][room];
            if weight <= room {
                let candidate = best[index][room - weight].saturating_add(value);
                if candidate > best[index + 1][room] {
                    best[index + 1][room] = candidate;
                }
            }
        }
    }

    let mut chosen = Vec::new();
    let mut room = capacity;
    for index in (0..items.len()).rev() {
        if best[index + 1][room] != best[index][room] {
            chosen.push(index);
            room -= items[index].0;
        }
    }
    chosen.reverse();

    (best[items.len()][capacity], chosen)
}

/// Assigns intervals to the smallest possible number of rooms.
///
/// Intervals are half-open: a room ending at time t can be reused by an
/// interval starting at t. Returns (room_count, room_for_each_input_interval).
/// Room identifiers are zero-based. Invalid intervals where start > end fail.
pub fn assign_rooms(
    intervals: &[(i64, i64)],
) -> Result<(usize, Vec<usize>), &'static str> {
    if intervals.iter().any(|&(start, end)| start > end) {
        return Err("interval start must not be after its end");
    }

    let mut order: Vec<_> = intervals
        .iter()
        .enumerate()
        .map(|(index, &(start, end))| (start, end, index))
        .collect();
    order.sort_unstable();

    let mut busy: BinaryHeap<Reverse<(i64, usize)>> = BinaryHeap::new();
    let mut available: BinaryHeap<Reverse<usize>> = BinaryHeap::new();
    let mut assignment = vec![0; intervals.len()];
    let mut room_count = 0;

    for (start, end, original_index) in order {
        while let Some(&Reverse((finish, room))) = busy.peek() {
            if finish > start {
                break;
            }
            busy.pop();
            available.push(Reverse(room));
        }

        let room = if let Some(Reverse(room)) = available.pop() {
            room
        } else {
            let room = room_count;
            room_count += 1;
            room
        };

        assignment[original_index] = room;
        busy.push(Reverse((end, room)));
    }

    Ok((room_count, assignment))
}
