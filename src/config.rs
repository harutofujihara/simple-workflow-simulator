use serde::Deserialize;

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
    pub algorithm: String,
}
