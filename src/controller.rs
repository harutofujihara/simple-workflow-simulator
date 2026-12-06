use crate::config::{Config, SchedulingAlgorithm};
use crate::scheduler::{FIFOScheduler, LJFScheduler, SJFScheduler, Scheduler};
use crate::worker::{SimpleWorker, Worker};
use crate::workflow::{Workflow, WorkflowError};

pub struct Controler {
    scheduler: Box<dyn Scheduler>,
    workers: Vec<Box<dyn Worker>>,
    workflow: Workflow,
}

impl Controler {
    pub fn new(workflow: Workflow, config: Config) -> Result<Self, WorkflowError> {
        let scheduler: Box<dyn Scheduler> = match config.scheduler.algorithm {
            SchedulingAlgorithm::Fifo => Box::new(FIFOScheduler),
            SchedulingAlgorithm::Sjf => Box::new(SJFScheduler),
            SchedulingAlgorithm::Ljf => Box::new(LJFScheduler),
        };

        let mut workers: Vec<Box<dyn Worker>> = vec![];
        for _ in 0..(config.worker.count) {
            workers.push(Box::new(SimpleWorker::default()));
        }

        Ok(Self {
            scheduler: scheduler,
            workers,
            workflow,
        })
    }

    pub fn tick() {
        todo!()
    }
}
