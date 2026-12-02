use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct WorkflowConfig {
    pub name: String,
    pub tasks: Vec<TaskConfig>,
}

#[derive(Debug, Deserialize)]
pub struct TaskConfig {
    pub name: String,
    pub duration: usize,
    pub dependencies: Vec<String>,
}
