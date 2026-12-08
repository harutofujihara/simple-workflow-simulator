//! Coordinates the components and drives the simulation.

use crate::config::Config;
use crate::controller::Controler;
use crate::visualizer::{TuiVisualizer, Visualizer};
use crate::workflow::{Workflow, WorkflowError};
use crate::workflow_config::WorkflowConfig;
use std::{thread, time::Duration};

/// Core simulator engine component
/// initialize components and workflow, tick the workflow,
/// and display the status and result of the workflow using visualizer
pub struct Simulator {
    controller: Controler,
    visualizer: Box<dyn Visualizer>,
}

impl Simulator {
    /// Make a new simulator with the given config structs
    /// Although it is desirable to separate lifecycles of controller and workflow,
    /// To make lifecycle simple, everything is initialized here
    pub fn new(config: Config, workflow_config: WorkflowConfig) -> Result<Self, WorkflowError> {
        let workflow = Workflow::new(&workflow_config)?;

        Ok(Self {
            controller: Controler::new(workflow, config),
            visualizer: Box::new(TuiVisualizer::default()),
        })
    }

    /// Execute simulation until it ends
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
