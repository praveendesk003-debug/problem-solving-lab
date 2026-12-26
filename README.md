# Problem Solving Lab

A systems-oriented collection of high-performance problem-solving techniques, implemented in Rust. The goal is to make hard problems inspectable: each solver has a clear contract, an executable example, and notes about when the approach works.

## Included solvers

| Area | Solver | Core idea | Complexity |
| --- | --- | --- | --- |
| Graphs | Dijkstra shortest path | Min-priority queue with stale-entry filtering | O((V + E) log V) |
| Networks | Dinic maximum flow | Level graph plus blocking-flow DFS | O(V²E) general bound |
| Optimization | 0/1 knapsack | Dynamic programming with item reconstruction | O(nC) time and memory |
| Scheduling | Minimum-room interval allocation | Sort by start and reuse earliest finished room | O(n log n) |

The examples use zero-based node and item indices. The library APIs validate graph endpoints and return errors for malformed inputs.

## Run it

You need a recent stable Rust toolchain.

~~~sh
cargo run --release
~~~

Run static checks with:

~~~sh
cargo check
cargo clippy --all-targets --all-features
~~~

## Example output

The demo solves a weighted route, a network-flow instance, a capacity-constrained packing problem, and an interval schedule. It prints the chosen solution and objective values so you can compare the result with your own inputs.

## Repository map

- \`src/graph.rs\`: shortest paths on non-negative weighted graphs.
- \`src/flow.rs\`: Dinic maximum flow with residual edges.
- \`src/optimization.rs\`: knapsack reconstruction and interval room allocation.
- \`src/main.rs\`: small, reproducible demonstrations.
- \`docs/roadmap.md\`: next solver families and contribution direction.

## Problem-solving playbook

1. State the input constraints and the objective.
2. Pick a model: graph, flow network, dynamic program, or schedule.
3. Write the invariant that makes the algorithm correct.
4. Track complexity in terms of the actual input dimensions.
5. Check edge cases such as empty inputs, unreachable nodes, zero capacity, and tied intervals.

## Next challenges

The roadmap includes A* search, strongly connected components, min-cost flow, branch-and-bound, union-find, and constraint solving. Each addition should include a concise explanation, a runnable example, and a clear complexity bound.

## License

MIT. See [LICENSE](LICENSE).
