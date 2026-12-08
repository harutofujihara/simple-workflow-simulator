//! Defines workers responsible for executing assigned tasks

use crate::{task::TaskId, workflow::Workflow};

/// A worker execute tasks
pub trait Worker {
    fn pre_tick(&mut self);
    fn assign_task(&mut self, workflow: &mut Workflow, task_id: TaskId);
    fn deassign(&mut self);
    fn tick(&mut self, workflow: &mut Workflow);
    fn is_idle(&self) -> bool;
    fn get_id(&self) -> usize;
    fn get_task_id(&self) -> Option<TaskId>;
}

/// The simplest worker, executing tasks naively
#[derive(Default)]
pub struct SimpleWorker {
    /// worker Id
    pub id: usize,
    /// assigned Task Id
    /// If this is not assigned, the the worker is IDLE
    pub task_id: Option<TaskId>,
    prev_task_completed: bool,
}

impl SimpleWorker {
    /// Make a new SimpleWorker with the given Id
    pub fn new(id: usize) -> Self {
        Self {
            id,
            task_id: None,
            prev_task_completed: false,
        }
    }
}

impl Worker for SimpleWorker {
    fn pre_tick(&mut self) {
        if self.prev_task_completed {
            self.deassign();
            self.prev_task_completed = false;
        }
    }

    fn assign_task(&mut self, workflow: &mut Workflow, task_id: TaskId) {
        self.task_id = Some(task_id);
        if workflow.start_task(task_id) {
            self.deassign();
        }
    }

    fn deassign(&mut self) {
        self.task_id = None;
    }

    /// progress assigned task
    /// if task is not assigned, do nothing
    fn tick(&mut self, workflow: &mut Workflow) {
        if let Some(id) = self.task_id {
            self.prev_task_completed = workflow.tick(id);
            // if workflow.tick(id) {
            //     self.deassign()
            // }
        }
    }

    fn is_idle(&self) -> bool {
        self.task_id.is_none()
    }

    fn get_id(&self) -> usize {
        self.id
    }

    fn get_task_id(&self) -> Option<TaskId> {
        self.task_id
    }
}
