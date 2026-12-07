pub type TaskId = usize;

#[derive(Debug)]
pub enum TaskStatus {
    Waiting,
    Ready,
    Running,
    Succeeded,
    Failed,
}

#[derive(Debug)]
pub struct TaskExecutionStatus<'a> {
    pub task_id: TaskId,
    pub status: &'a TaskStatus,
    pub task_name: &'a str,
    pub duration: usize,
    pub processed_duration: usize,
}

#[derive(Debug)]
pub struct Task {
    id: TaskId,
    name: String,
    status: TaskStatus,
    duration: usize,
    processed_duration: usize,
    dependencies: Vec<TaskId>,
    // retry_count: u8,
}

impl Task {
    pub fn new(
        id: TaskId,
        name: String,
        status: TaskStatus,
        duration: usize,
        dependencies: Vec<TaskId>,
    ) -> Self {
        Self {
            id,
            name,
            status,
            duration,
            processed_duration: 0,
            dependencies,
        }
    }

    pub fn start(&mut self) {
        self.status = TaskStatus::Running;
    }

    pub fn tick(&mut self) {
        self.processed_duration += 1;

        if self.duration == self.processed_duration {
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

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_duration(&self) -> usize {
        self.duration
    }

    pub fn get_progress(&self) -> f32 {
        (self.processed_duration) as f32 / (self.duration) as f32
    }

    pub fn get_execution_status(&self) -> TaskExecutionStatus {
        TaskExecutionStatus {
            task_id: self.id,
            status: &self.status,
            task_name: &self.name,
            duration: self.duration,
            processed_duration: self.processed_duration,
        }
    }
}
