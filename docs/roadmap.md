# Roadmap

The first release focuses on a small set of algorithms with different proof styles: greedy graph search, residual-network augmentation, dynamic programming, and interval scheduling.

## Next solver families

- **Search:** A* with pluggable admissible heuristics and a grid-world demo.
- **Graph structure:** topological ordering, strongly connected components, and disjoint-set union.
- **Optimization:** branch-and-bound and min-cost flow.
- **Constraint solving:** backtracking with propagation for Sudoku and exact-cover style problems.
- **Simulation:** discrete-event scheduling with reproducible random seeds.

## Contribution shape

A solver should state its input model, constraints, return behavior, and complexity. Add a small runnable example to the demo binary and explain the invariant that supports correctness. Prefer standard-library implementations until an external dependency clearly improves the project.
