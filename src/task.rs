pub type TaskId = usize;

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
    duration: usize,
    dependencies: Vec<TaskId>,
    // retry_count: u8,
}

impl Task {
    pub fn new(id: TaskId, name: String, duration: usize, dependencies: Vec<TaskId>) -> Self {
        Self {
            id,
            name,
            status: Status::Waiting,
            duration,
            dependencies,
        }
    }
}
