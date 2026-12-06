use crate::task::{Task, TaskId};

pub trait Scheduler {
    /// if ready_tasks is empty, return None
    fn next_task(&self, ready_tasks: &[&Task]) -> Option<TaskId>;
}

pub struct FIFOScheduler;
pub struct SJFScheduler;
pub struct LJFScheduler;

impl Scheduler for FIFOScheduler {
    fn next_task(&self, ready_tasks: &[&Task]) -> Option<TaskId> {
        todo!()
    }
}

impl Scheduler for SJFScheduler {
    fn next_task(&self, ready_tasks: &[&Task]) -> Option<TaskId> {
        todo!()
    }
}

impl Scheduler for LJFScheduler {
    fn next_task(&self, ready_tasks: &[&Task]) -> Option<TaskId> {
        todo!()
    }
}
