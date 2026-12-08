//! Difines tasks consisting a workflow

pub type TaskId = usize;

/// The task execution state
#[derive(Debug)]
pub enum TaskStatus {
    Waiting,
    Ready,
    Running,
    Succeeded,
    // Failed,
}

/// The task status representation for visualize
#[derive(Debug)]
pub struct TaskExecutionStatus<'a> {
    pub task_id: TaskId,
    // pub status: &'a TaskStatus,
    pub task_name: &'a str,
    pub duration: usize,
    pub processed_duration: usize,
}

/// The task (node) representation consisting DAG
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
    /// Make a new Task with the given properties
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

    /// Start running task
    /// Make the status Running
    pub fn start(&mut self) {
        self.status = TaskStatus::Running;
        if self.duration == 0 {
            self.status = TaskStatus::Succeeded;
        }
    }

    /// Tick running task
    /// Move on the duration
    /// If the processed duration reaches the total duration, then
    /// Make the status Succeeded
    pub fn tick(&mut self) {
        self.processed_duration += 1;

        if self.duration == self.processed_duration {
            self.status = TaskStatus::Succeeded;
        }
    }

    /// Returns if the task is succeeded
    pub fn is_succeeded(&self) -> bool {
        matches!(self.status, TaskStatus::Succeeded)
    }

    /// Returns if the task is ready
    pub fn is_ready(&self) -> bool {
        matches!(self.status, TaskStatus::Ready)
    }

    /// Resolve the dependency of the given Task Id
    pub fn resolve_dependency(&mut self, task_id: TaskId) {
        if let Some(pos) = self.dependencies.iter().position(|id| *id == task_id) {
            self.dependencies.remove(pos);

            if self.dependencies.is_empty() {
                self.status = TaskStatus::Ready
            }
        }
    }

    /// Returns the Task Id
    pub fn get_id(&self) -> TaskId {
        self.id
    }

    /// Returns the task duration
    pub fn get_duration(&self) -> usize {
        self.duration
    }

    /// Returns the execution status representation for visualization
    pub fn get_execution_status(&self) -> TaskExecutionStatus<'_> {
        TaskExecutionStatus {
            task_id: self.id,
            task_name: &self.name,
            duration: self.duration,
            processed_duration: self.processed_duration,
        }
    }
}

// The following tests were generated with AI assistance.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_execution() {
        let mut task = Task::new(1, "A".into(), TaskStatus::Ready, 2, vec![]);

        task.start();
        assert!(matches!(task.status, TaskStatus::Running));

        task.tick();
        assert!(!task.is_succeeded());

        task.tick();
        assert!(task.is_succeeded());
    }

    #[test]
    fn task_becomes_ready_after_dependencies_resolved() {
        let mut task = Task::new(3, "C".into(), TaskStatus::Waiting, 2, vec![1, 2]);

        task.resolve_dependency(1);
        assert!(!task.is_ready());

        task.resolve_dependency(2);
        assert!(task.is_ready());
    }

    #[test]
    fn zero_duration_task_succeeds_immediately() {
        let mut task = Task::new(1, "A".into(), TaskStatus::Ready, 0, vec![]);

        task.start();

        assert!(task.is_succeeded());
    }
}
