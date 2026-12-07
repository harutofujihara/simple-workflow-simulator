pub type TaskId = usize;

pub enum TaskStatus {
    Waiting,
    Ready,
    Running,
    Succeeded,
    Failed,
}

pub struct Task {
    id: TaskId,
    name: String,
    status: TaskStatus,
    duration: usize,
    dependencies: Vec<TaskId>,
    // retry_count: u8,
}

impl Task {
    pub fn new(id: TaskId, name: String, duration: usize, dependencies: Vec<TaskId>) -> Self {
        Self {
            id,
            name,
            status: TaskStatus::Waiting,
            duration,
            dependencies,
        }
    }

    pub fn start(&mut self) {
        self.status = TaskStatus::Running;
    }

    pub fn tick(&mut self) {
        self.duration -= 1;

        if self.duration <= 0 {
            self.status = TaskStatus::Succeeded;
        }
    }

    pub fn is_succeeded(&self) -> bool {
        match self.status {
            TaskStatus::Succeeded => true,
            _ => false,
        }
    }

    pub fn is_ready(&self) -> bool {
        match self.status {
            TaskStatus::Ready => true,
            _ => false,
        }
    }

    pub fn resolve_dependency(&mut self, task_id: TaskId) {
        if let Some(pos) = self.dependencies.iter().position(|id| *id == task_id) {
            self.dependencies.remove(pos);

            if self.dependencies.len() == 0 {
                self.status = TaskStatus::Ready
            }
        }
    }

    pub fn get_id(&self) -> TaskId {
        self.id
    }

    pub fn get_duration(&self) -> usize {
        self.duration
    }
}
