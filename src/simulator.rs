use crate::controller::Controler;
use crate::visualizer::{Visualizer, TuiVisualizer};

/// Core engine component
/// There are two lifecycles:
/// - System lifecycle:
///   - lifecycle per one process
///   - Simulator, Controller, Visualizer, Scheduler, Worker
/// - Workflow lifecycle::
///   - lifecycle per a workflow
///   - Workflow, tasks
pub struct simulator {
    controller: Controler,
    visualizer: Box<dyn Visualizer>,
}

impl simulator {
    pub fn new() -> Self {
        // intialize controller, scheduler, visualizer, worker
        Self {
            controller: Controler::new(),
            visualizer: Box::new(TuiVisualizer::new()),
        }
    }

    fn simulate(&self) {
        // initialize workflow, execution
        todo!()

        // generate from workflow.toml
        // let mut workflow = 

        // while (!workflow.is_finished()) {
            // sleep 1 seconds
            // controller.tick()
            // visualizer.tick()
        // }
    }
}
