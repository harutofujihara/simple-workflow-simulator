//! Structures for the deserialized given config file

use serde::Deserialize;

/// The deserialized workflow representation
#[derive(Debug, Deserialize)]
pub struct WorkflowConfig {
    pub name: String,
    pub tasks: Vec<TaskConfig>,
}

/// The deserialized task representation
#[derive(Debug, Deserialize)]
pub struct TaskConfig {
    pub name: String,
    pub duration: usize,
    pub dependencies: Vec<String>,
}
