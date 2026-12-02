use crate::scheduler::FIFOScheduler;
use crate::scheduler::Scheduler;
use crate::worker::Worker;
use crate::workflow::Workflow;
use std::collections::VecDeque;

pub struct Controler {
    scheduler: Box<dyn Scheduler>,
    workers: Vec<Box<dyn Worker>>,
    workflow: Workflow,
}

impl Controler {
    pub fn new() -> Self {
        Self {
            scheduler: Box::new(FIFOScheduler {}),
            workers: vec![],
            workflow: Workflow::new(),
        }
    }

    pub fn tick() {
        todo!()
    }
}
