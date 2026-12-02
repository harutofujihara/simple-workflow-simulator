use crate::task::TaskId;

pub trait Worker {
    fn allocate_task(&mut self, task: TaskId);
    fn tick(&self);
}

pub struct SimpleWorker {
    task_id: TaskId,
}

impl Worker for SimpleWorker {
    fn allocate_task(&mut self, task_id: TaskId) {
        self.task_id = task_id;
    }

    fn tick(&self) {
        todo!()
    }
}
