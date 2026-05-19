pub struct MyceliumParams {
    pub signal_speed: f32,
    pub signal_decay: f32,
    pub edge_strengthen_rate: f32,
    pub edge_weaken_rate: f32,
    pub growth_threshold: f32,
    pub max_edges_per_node: usize,
}

impl Default for MyceliumParams {
    fn default() -> Self {
        Self {
            signal_speed: 0.02,
            signal_decay: 0.005,
            edge_strengthen_rate: 0.01,
            edge_weaken_rate: 0.002,
            growth_threshold: 0.3,
            max_edges_per_node: 6,
        }
    }
}
