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
    println!("Hello, world!");

    let config_content = fs::read_to_string("config.toml")?;
    let config: Config = toml::from_str(&config_content)?;
    let wf_config_content = fs::read_to_string("workflow.toml")?;
    let wf_config: WorkflowConfig = toml::from_str(&wf_config_content)?;

    let mut simulator = Simulator::new(config, wf_config)?;

    simulator.simulate();

    // println!("{:?}", config);
    // println!("{:?}", wf_config);

    Ok(())
    // first, check if workflow is DAG
    // if not, output error

    // for each seconds, iterate tasks of workflow
    // reduce duration of Running tasks
    // if duration become 0, change the task Status
    // check tasks and put them in queue if their status is Waiting
    // and all their dependencies have completed
}
