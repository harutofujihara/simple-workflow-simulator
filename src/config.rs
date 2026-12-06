use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SchedulingAlgorithm {
    Fifo,
    Sjf,
    Ljf,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub worker: WorkerConfig,
    pub scheduler: SchedulerConfig,
}

#[derive(Debug, Deserialize)]
pub struct WorkerConfig {
    pub count: usize,
}

#[derive(Debug, Deserialize)]
pub struct SchedulerConfig {
    pub algorithm: SchedulingAlgorithm,
}
