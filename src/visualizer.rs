use crate::{controller::WorkflowExecutionStatus, workflow::Workflow};

pub trait Visualizer {
    fn tick(&self, status: &WorkflowExecutionStatus);
}

pub struct TuiVisualizer {}

impl TuiVisualizer {
    pub fn new() -> Self {
        Self {}
    }
}

impl Visualizer for TuiVisualizer {
    fn tick(&self, status: &WorkflowExecutionStatus) {
        todo!()
    }
}
