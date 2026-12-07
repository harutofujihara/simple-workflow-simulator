use crate::{
    task::{Task, TaskId},
    workflow::Workflow,
};

pub trait Worker {
    fn pre_tick(&mut self);
    fn assign_task(&mut self, workflow: &mut Workflow, task_id: TaskId);
    fn deassign(&mut self);
    fn tick(&mut self, workflow: &mut Workflow);
    fn is_idle(&self) -> bool;
    fn get_id(&self) -> usize;
    fn get_task_id(&self) -> Option<TaskId>;
}

#[derive(Default)]
pub struct SimpleWorker {
    pub id: usize,
    pub task_id: Option<TaskId>,
    prev_task_completed: bool,
}
impl SimpleWorker {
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
        match self.task_id {
            None => true,
            _ => false,
        }
    }

    fn get_id(&self) -> usize {
        self.id
    }

    fn get_task_id(&self) -> Option<TaskId> {
        self.task_id
    }
}
