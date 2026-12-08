//! Structures for the deserialized given config file

use std::num::NonZeroUsize;

use serde::Deserialize;

/// The available scheduling algorithm options
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SchedulingAlgorithm {
    Sjf,
    Ljf,
}

/// The deserialized config representation
#[derive(Debug, Deserialize)]
pub struct Config {
    pub worker: WorkerConfig,
    pub scheduler: SchedulerConfig,
}

#[derive(Debug, Deserialize)]
pub struct WorkerConfig {
    pub count: NonZeroUsize,
}

#[derive(Debug, Deserialize)]
pub struct SchedulerConfig {
    pub algorithm: SchedulingAlgorithm,
}
