use crate::{controller::ExecutionStatus, workflow::Workflow};

pub trait Visualizer {
    fn tick(&self, status: &ExecutionStatus);
}

pub struct TuiVisualizer {}

impl TuiVisualizer {
    pub fn new() -> Self {
        Self {}
    }
}

impl Visualizer for TuiVisualizer {
    fn tick(&self, status: &ExecutionStatus) {
        todo!()
    }
}
