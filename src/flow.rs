//! Dinic's maximum-flow algorithm for directed networks.

use std::collections::VecDeque;

#[derive(Clone, Debug)]
struct Edge {
    to: usize,
    reverse: usize,
    residual: u64,
}

/// A directed residual network.
#[derive(Clone, Debug)]
pub struct Dinic {
    graph: Vec<Vec<Edge>>,
}

impl Dinic {
    /// Creates a flow network with the requested number of nodes.
    pub fn new(vertices: usize) -> Self {
        Self {
            graph: vec![Vec::new(); vertices],
        }
    }

    /// Adds a directed edge with the given capacity.
    pub fn add_edge(
        &mut self,
        from: usize,
        to: usize,
        capacity: u64,
    ) -> Result<(), &'static str> {
        let n = self.graph.len();
        if from >= n || to >= n {
            return Err("edge endpoints must be valid network vertices");
        }
        if from == to {
            return Err("self-loops are not supported");
        }

        let forward_reverse = self.graph[to].len();
        let backward_reverse = self.graph[from].len();
        self.graph[from].push(Edge {
            to,
            reverse: forward_reverse,
            residual: capacity,
        });
        self.graph[to].push(Edge {
            to: from,
            reverse: backward_reverse,
            residual: 0,
        });
        Ok(())
    }

    /// Computes the maximum flow from source to sink.
    ///
    /// The residual network is updated, so a second call on the same instance
    /// returns zero unless more capacity is added.
    pub fn max_flow(&mut self, source: usize, sink: usize) -> Result<u64, &'static str> {
        let n = self.graph.len();
        if source >= n || sink >= n {
            return Err("source and sink must be valid network vertices");
        }
        if source == sink {
            return Err("source and sink must be different vertices");
        }

        let mut total = 0_u64;
        loop {
            let level = self.build_levels(source);
            if level[sink] == usize::MAX {
                break;
            }

            let mut cursor = vec![0; n];
            loop {
                let sent = self.send_flow(source, sink, u64::MAX, &level, &mut cursor);
                if sent == 0 {
                    break;
                }
                total = total
                    .checked_add(sent)
                    .ok_or("maximum flow exceeds the u64 range")?;
            }
        }

        Ok(total)
    }

    fn build_levels(&self, source: usize) -> Vec<usize> {
        let mut level = vec![usize::MAX; self.graph.len()];
        let mut queue = VecDeque::new();
        level[source] = 0;
        queue.push_back(source);

        while let Some(vertex) = queue.pop_front() {
            for edge in &self.graph[vertex] {
                if edge.residual > 0 && level[edge.to] == usize::MAX {
                    level[edge.to] = level[vertex] + 1;
                    queue.push_back(edge.to);
                }
            }
        }
        level
    }

    fn send_flow(
        &mut self,
        vertex: usize,
        sink: usize,
        limit: u64,
        level: &[usize],
        cursor: &mut [usize],
    ) -> u64 {
        if vertex == sink {
            return limit;
        }

        while cursor[vertex] < self.graph[vertex].len() {
            let edge_index = cursor[vertex];
            let edge = &self.graph[vertex][edge_index];
            let (next, reverse, residual) = (edge.to, edge.reverse, edge.residual);

            if residual > 0 && level[next] == level[vertex] + 1 {
                let sent = self.send_flow(next, sink, limit.min(residual), level, cursor);
                if sent > 0 {
                    self.graph[vertex][edge_index].residual -= sent;
                    self.graph[next][reverse].residual += sent;
                    return sent;
                }
            }
            cursor[vertex] += 1;
        }

        0
    }
}
