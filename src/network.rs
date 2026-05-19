use crate::params::MyceliumParams;

pub struct MyceliumNetwork {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub signals: Vec<Signal>,
}

pub struct Node {
    pub x: f32,
    pub y: f32,
    pub activation: f32,
}

pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub strength: f32,
}

pub struct Signal {
    pub edge_idx: usize,
    pub progress: f32,
    pub intensity: f32,
    pub forward: bool,
}

impl MyceliumNetwork {
    pub fn new(num_nodes: usize, width: f32, height: f32, seed: u32) -> Self {
        let mut rng = seed;
        let mut nodes = Vec::with_capacity(num_nodes);
        for _ in 0..num_nodes {
            nodes.push(Node {
                x: xorshift(&mut rng) * width,
                y: xorshift(&mut rng) * height,
                activation: 0.0,
            });
        }

        // Connect nearby nodes
        let connect_radius = (width * height / num_nodes as f32).sqrt() * 2.0;
        let mut edges = Vec::new();
        for i in 0..num_nodes {
            let mut count = 0;
            for j in (i + 1)..num_nodes {
                if count >= 3 { break; }
                let dx = nodes[i].x - nodes[j].x;
                let dy = nodes[i].y - nodes[j].y;
                if dx * dx + dy * dy < connect_radius * connect_radius {
                    edges.push(Edge { from: i, to: j, strength: 0.5 });
                    count += 1;
                }
            }
        }

        Self { nodes, edges, signals: Vec::new() }
    }

    pub fn inject_signal(&mut self, node_idx: usize, intensity: f32) {
        self.nodes[node_idx].activation += intensity;
        for (idx, edge) in self.edges.iter().enumerate() {
            if edge.from == node_idx {
                self.signals.push(Signal { edge_idx: idx, progress: 0.0, intensity, forward: true });
            } else if edge.to == node_idx {
                self.signals.push(Signal { edge_idx: idx, progress: 1.0, intensity, forward: false });
            }
        }
    }

    pub fn step(&mut self, params: &MyceliumParams) {
        let mut arrived: Vec<(usize, f32)> = Vec::new();

        // Propagate signals
        self.signals.retain_mut(|sig| {
            if sig.forward { sig.progress += params.signal_speed; }
            else { sig.progress -= params.signal_speed; }
            sig.intensity -= params.signal_decay;

            if sig.edge_idx < self.edges.len() {
                self.edges[sig.edge_idx].strength =
                    (self.edges[sig.edge_idx].strength + params.edge_strengthen_rate).min(1.0);
            }

            if sig.progress >= 1.0 && sig.forward {
                arrived.push((self.edges[sig.edge_idx].to, sig.intensity));
                return false;
            } else if sig.progress <= 0.0 && !sig.forward {
                arrived.push((self.edges[sig.edge_idx].from, sig.intensity));
                return false;
            }
            sig.intensity > 0.01
        });

        // Activate arrived nodes and re-propagate
        for (node_idx, intensity) in arrived {
            if intensity > 0.05 {
                self.nodes[node_idx].activation += intensity * 0.5;
                let reduced = intensity * 0.4;
                if reduced > 0.05 {
                    for (idx, edge) in self.edges.iter().enumerate() {
                        if edge.from == node_idx {
                            self.signals.push(Signal { edge_idx: idx, progress: 0.0, intensity: reduced, forward: true });
                        } else if edge.to == node_idx {
                            self.signals.push(Signal { edge_idx: idx, progress: 1.0, intensity: reduced, forward: false });
                        }
                    }
                }
            }
        }

        // Weaken unused edges
        for edge in self.edges.iter_mut() {
            edge.strength = (edge.strength - params.edge_weaken_rate).max(0.05);
        }

        // Decay activation
        for node in self.nodes.iter_mut() {
            node.activation *= 0.95;
        }

        // Growth: activated nodes sprout new edges
        let n = self.nodes.len();
        let mut new_edges: Vec<Edge> = Vec::new();
        for i in 0..n {
            if self.nodes[i].activation <= params.growth_threshold { continue; }
            let edge_count = self.edges.iter().filter(|e| e.from == i || e.to == i).count()
                + new_edges.iter().filter(|e| e.from == i || e.to == i).count();
            if edge_count >= params.max_edges_per_node { continue; }

            let mut best_j = None;
            let mut best_dist = f32::MAX;
            for j in 0..n {
                if j == i { continue; }
                let connected = self.edges.iter().any(|e|
                    (e.from == i && e.to == j) || (e.from == j && e.to == i));
                if connected { continue; }
                let dx = self.nodes[i].x - self.nodes[j].x;
                let dy = self.nodes[i].y - self.nodes[j].y;
                let d = dx * dx + dy * dy;
                if d < best_dist { best_dist = d; best_j = Some(j); }
            }
            if let Some(j) = best_j {
                new_edges.push(Edge { from: i, to: j, strength: 0.3 });
                self.nodes[i].activation *= 0.5;
            }
        }
        self.edges.extend(new_edges);
        self.edges.retain(|e| e.strength > 0.05);
    }

    pub fn node_count(&self) -> usize { self.nodes.len() }
    pub fn edge_count(&self) -> usize { self.edges.len() }
}

fn xorshift(state: &mut u32) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    (*state as f32) / (u32::MAX as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::MyceliumParams;

    #[test]
    fn creates_connected_network() {
        let net = MyceliumNetwork::new(20, 200.0, 200.0, 42);
        assert_eq!(net.node_count(), 20);
        assert!(net.edge_count() > 0);
    }

    #[test]
    fn signal_propagates() {
        let mut net = MyceliumNetwork::new(10, 100.0, 100.0, 42);
        let params = MyceliumParams::default();
        net.inject_signal(0, 1.0);
        assert!(net.signals.len() > 0);
        for _ in 0..100 {
            net.step(&params);
        }
        // After propagation, some nodes should be activated
        let activated = net.nodes.iter().filter(|n| n.activation > 0.01).count();
        assert!(activated > 1);
    }
}
