use crate::config::Config;
use crate::controller::Controler;
use crate::visualizer::{TuiVisualizer, Visualizer};
use crate::workflow::{Workflow, WorkflowError};
use crate::workflow_config::WorkflowConfig;
use std::{thread, time::Duration};
/// Core engine component
/// There are two lifecycles:
/// - System lifecycle:
///   - lifecycle per one process
///   - Simulator, Controller, Visualizer, Scheduler, Worker
/// - Workflow lifecycle::
///   - lifecycle per a workflow
///   - Workflow, tasks
pub struct Simulator {
    controller: Controler,
    visualizer: Box<dyn Visualizer>,
    // workflow: Workflow,
}

impl Simulator {
    /// Although it is desirable to separate lifecycles of controller and workflow,
    /// To make lifecycle simple, everything is initialized here
    pub fn new(config: Config, workflow_config: WorkflowConfig) -> Result<Self, WorkflowError> {
        let mut workflow = Workflow::new(&workflow_config)?;

        Ok(Self {
            controller: Controler::new(workflow, config),
            visualizer: Box::new(TuiVisualizer::default()),
        })
    }

    pub fn simulate(&mut self) -> std::io::Result<()> {
        self.visualizer.init()?;

        while !self.controller.is_finished() {
            // sleep 1 seconds
            thread::sleep(Duration::from_secs(1));
            let status = self.controller.tick();
            self.visualizer.render(&status)?;
        }

        let status = self.controller.status();
        self.visualizer.finish(&status)?;

        Ok(())
    }
}
