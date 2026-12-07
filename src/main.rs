mod config;
use clap::Parser;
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

use workflow_config::WorkflowConfig;

use crate::simulator::Simulator;

#[derive(Parser, Debug)]
struct Args {
    /// Filename of the config
    #[arg(short, long)]
    config: Option<String>,

    /// Filename of the workflow
    #[arg(short, long)]
    workflow: Option<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let config_content = fs::read_to_string(args.config.unwrap_or("config.toml".to_string()))?;
    let config: Config = toml::from_str(&config_content)?;
    let wf_config_content =
        fs::read_to_string(args.workflow.unwrap_or("workflow.toml".to_string()))?;
    let wf_config: WorkflowConfig = toml::from_str(&wf_config_content)?;

    let mut simulator = Simulator::new(config, wf_config)?;

    simulator.simulate()?;

    Ok(())
}
