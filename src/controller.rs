use std::any::Any;

use crate::config::{Config, SchedulingAlgorithm};
use crate::scheduler::{LJFScheduler, SJFScheduler, Scheduler};
use crate::worker::{SimpleWorker, Worker};
use crate::workflow::{Workflow, WorkflowError};

pub struct WorkflowExecutionStatus<'a> {
    elapsed_unit: usize,
    worker_statuses: Vec<WorkerStatus<'a>>,
}

pub struct WorkerStatus<'a> {
    worker_id: usize,
    task_name: &'a str,
    progress: f32,
}

pub struct Controler {
    scheduler: Box<dyn Scheduler>,
    workers: Vec<Box<dyn Worker>>,
    workflow: Workflow,
}

impl Controler {
    pub fn new(workflow: Workflow, config: Config) -> Self {
        let scheduler: Box<dyn Scheduler> = match config.scheduler.algorithm {
            SchedulingAlgorithm::Sjf => Box::new(SJFScheduler),
            SchedulingAlgorithm::Ljf => Box::new(LJFScheduler),
        };

        let mut workers: Vec<Box<dyn Worker>> = vec![];
        for _ in 0..(config.worker.count) {
            workers.push(Box::new(SimpleWorker::default()));
        }

        Self {
            scheduler: scheduler,
            workers,
            workflow,
        }
    }

    pub fn tick(&mut self) -> WorkflowExecutionStatus {
        // While idle workers remain and ready tasks exist,
        // assign next task to the worker
        while let Some(worker) = self.workers.iter_mut().find(|w| w.is_idle())
            && let Some(next_task_id) = self.scheduler.next_task(&self.workflow.ready_tasks())
        {
            worker.assign_task(&mut self.workflow, next_task_id);
        }

        // tick each worker
        self.workers
            .iter_mut()
            .for_each(|worker| worker.tick(&mut self.workflow));

        WorkflowExecutionStatus {
            elapsed_unit: 1,
            worker_statuses: vec![WorkerStatus {
                worker_id: todo!(),
                task_name: "test",
                progress: todo!(),
            }],
        }
    }

    pub fn is_finished(&self) -> bool {
        false
    }
}
