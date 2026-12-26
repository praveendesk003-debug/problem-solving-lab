use problem_solving_lab::flow::Dinic;
use problem_solving_lab::graph::dijkstra;
use problem_solving_lab::optimization::{assign_rooms, knapsack_01};

fn main() -> Result<(), &'static str> {
    println!("== Problem Solving Lab ==");

    let roads = vec![
        vec![(1, 7), (2, 9), (5, 14)],
        vec![(0, 7), (2, 10), (3, 15)],
        vec![(0, 9), (1, 10), (3, 11), (5, 2)],
        vec![(1, 15), (2, 11), (4, 6)],
        vec![(3, 6), (5, 9)],
        vec![(0, 14), (2, 2), (4, 9)],
    ];
    let (cost, route) = dijkstra(&roads, 0, 4)?.ok_or("demo route should exist")?;
    println!("Shortest route 0 -> 4: {route:?} (cost {cost})");

    let mut network = Dinic::new(6);
    for (from, to, capacity) in [
        (0, 1, 16),
        (0, 2, 13),
        (1, 2, 10),
        (2, 1, 4),
        (1, 3, 12),
        (3, 2, 9),
        (2, 4, 14),
        (4, 3, 7),
        (3, 5, 20),
        (4, 5, 4),
    ] {
        network.add_edge(from, to, capacity)?;
    }
    println!("Network maximum flow: {}", network.max_flow(0, 5)?);

    let items = [(4, 12), (2, 2), (2, 1), (1, 1), (10, 4)];
    let (value, chosen) = knapsack_01(&items, 15);
    println!("Knapsack value: {value}; selected item indices: {chosen:?}");

    let meetings = [(0, 30), (5, 10), (15, 20), (25, 35), (10, 15)];
    let (rooms, assignment) = assign_rooms(&meetings)?;
    println!("Meeting rooms required: {rooms}; room by meeting: {assignment:?}");

    Ok(())
}
