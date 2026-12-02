pub trait Visualizer {
    fn tick(&self);
}

pub struct TuiVisualizer {}

impl TuiVisualizer {
    pub fn new() -> Self {
        Self {}
    }
}

impl Visualizer for TuiVisualizer {
    fn tick(&self) {
        todo!()
    }
}
