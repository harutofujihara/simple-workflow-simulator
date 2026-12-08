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

// The following tests were generated with AI assistance.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::TaskStatus;

    #[test]
    fn sjf_selects_shortest_task() {
        let task1 = Task::new(1, "task1".to_string(), TaskStatus::Ready, 5, vec![]);
        let task2 = Task::new(2, "task2".to_string(), TaskStatus::Ready, 2, vec![]);
        let task3 = Task::new(3, "task3".to_string(), TaskStatus::Ready, 8, vec![]);

        let scheduler = SJFScheduler;
        let tasks = vec![&task1, &task2, &task3];

        assert_eq!(scheduler.next_task(&tasks), Some(2));
    }

    #[test]
    fn sjf_returns_none_when_empty() {
        let scheduler = SJFScheduler;

        assert_eq!(scheduler.next_task(&[]), None);
    }

    #[test]
    fn ljf_selects_longest_task() {
        let task1 = Task::new(1, "task1".to_string(), TaskStatus::Ready, 5, vec![]);
        let task2 = Task::new(2, "task2".to_string(), TaskStatus::Ready, 2, vec![]);
        let task3 = Task::new(3, "task3".to_string(), TaskStatus::Ready, 8, vec![]);

        let scheduler = LJFScheduler;
        let tasks = vec![&task1, &task2, &task3];

        assert_eq!(scheduler.next_task(&tasks), Some(3));
    }

    #[test]
    fn ljf_returns_none_when_empty() {
        let scheduler = LJFScheduler;

        assert_eq!(scheduler.next_task(&[]), None);
    }
}
