//! A scheduler decide how to prioritizes and selects tasks

use crate::task::{Task, TaskId};

/// A scheduler responsible for selecting the next task.
pub trait Scheduler {
    /// if ready_tasks is empty, return None
    fn next_task(&self, ready_tasks: &[&Task]) -> Option<TaskId>;
}

/// A scheduler that prioritizes tasks with the shortest duration.
pub struct SJFScheduler;

/// A scheduler that prioritizes tasks with the longest duration.
pub struct LJFScheduler;

impl Scheduler for SJFScheduler {
    fn next_task(&self, ready_tasks: &[&Task]) -> Option<TaskId> {
        if ready_tasks.is_empty() {
            return None;
        }

        let mut result = ready_tasks[0];
        ready_tasks.iter().for_each(|t| {
            if t.get_duration() < result.get_duration() {
                result = t;
            }
        });

        Some(result.get_id())
    }
}

impl Scheduler for LJFScheduler {
    fn next_task(&self, ready_tasks: &[&Task]) -> Option<TaskId> {
        if ready_tasks.is_empty() {
            return None;
        }

        let mut result = ready_tasks[0];
        ready_tasks.iter().for_each(|t| {
            if result.get_duration() < t.get_duration() {
                result = t;
            }
        });

        Some(result.get_id())
    }
}
