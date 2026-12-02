use crate::task::Task;

pub trait Scheduler {
    fn next_task(&self, ready_tasks:&[Task]);
}

pub struct FIFOScheduler;
pub struct SJFScheduler;
pub struct LJFScheduler;

impl Scheduler for FIFOScheduler {
    fn next_task(&self, ready_tasks:&[Task]) {
        todo!()
    }
}

impl Scheduler for SJFScheduler {
    fn next_task(&self, ready_tasks:&[Task]) {
        todo!()
    }
}

impl Scheduler for LJFScheduler {
    fn next_task(&self, ready_tasks:&[Task]) {
        todo!()
    }
}
