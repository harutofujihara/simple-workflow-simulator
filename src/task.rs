pub type TaskId = u8;
pub type Duration = u32;

pub enum Status {
    Waiting,
    Ready,
    Running,
    Succeeded,
    Failed,
}

pub struct Task {
    id: TaskId,
    name: String,
    status: Status,
    duration: Duration,
    dependencies: Vec<TaskId>,
    retry_count: u8,
}

impl Task {
    pub fn new(id: TaskId) -> Self {
        Self {
            id,
            name: "test".to_string(),
            status: Status::Waiting,
            duration: 32,
            dependencies: vec![],
            retry_count: 2,
        }
    }
}
