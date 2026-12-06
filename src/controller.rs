use crate::config::Config;
use crate::config::SchedulingAlgorithm;
use crate::scheduler::FIFOScheduler;
use crate::scheduler::LJFScheduler;
use crate::scheduler::SJFScheduler;
use crate::scheduler::Scheduler;
use crate::worker;
use crate::worker::SimpleWorker;
use crate::worker::Worker;
use crate::workflow::Workflow;
use crate::workflow::WorkflowError;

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
