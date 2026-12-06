use crate::config::Config;
use crate::controller::Controler;
use crate::visualizer::{TuiVisualizer, Visualizer};
use crate::workflow::{self, Workflow, WorkflowError};
use crate::workflow_config::WorkflowConfig;

/// Core engine component
/// There are two lifecycles:
/// - System lifecycle:
///   - lifecycle per one process
///   - Simulator, Controller, Visualizer, Scheduler, Worker
/// - Workflow lifecycle::
///   - lifecycle per a workflow
///   - Workflow, tasks
pub struct simulator{
    controller: Controler,
    visualizer: Box<dyn Visualizer>,
    // workflow: Workflow,
}

impl simulator {
    /// Although it is desirable to separate lifecycles of controller and workflow,
    /// To make lifecycle simple, everything is initialized here
    pub fn new(config: Config, workflow_config: WorkflowConfig) -> Result<Self, WorkflowError> {
        // intialize controller, scheduler, visualizer, worker
        let mut workflow = Workflow::new(&workflow_config)?;

        Ok(Self {
            controller: Controler::new(workflow, config)?,
            visualizer: Box::new(TuiVisualizer::new()),
        })
    }

    fn simulate(&self) {
        // initialize workflow, execution
        todo!()

        // generate from workflow.toml
        // let mut workflow =

        while (!workflow.is_finished()) {
        // sleep 1 seconds
        // controller.tick()
        // visualizer.tick()
        }
    }
}
