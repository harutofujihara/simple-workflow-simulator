mod config;
mod controller;
mod scheduler;
mod simulator;
mod task;
mod visualizer;
mod worker;
mod workflow;
mod workflow_config;

use config::Config;
use std::fs;
use task::Task;
use workflow::Workflow;
use workflow_config::WorkflowConfig;

use crate::simulator::Simulator;

// - Workflow
//   - Task
//     - Status
//
// - Controler
// - Worker

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config_content = fs::read_to_string("config.toml")?;
    let config: Config = toml::from_str(&config_content)?;
    let wf_config_content = fs::read_to_string("workflow.toml")?;
    let wf_config: WorkflowConfig = toml::from_str(&wf_config_content)?;

    let mut simulator = Simulator::new(config, wf_config)?;

    simulator.simulate();

    Ok(())
}
