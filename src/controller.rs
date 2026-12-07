use std::any::Any;

use crate::config::{Config, SchedulingAlgorithm};
use crate::scheduler::{LJFScheduler, SJFScheduler, Scheduler};
use crate::task::{TaskExecutionStatus, TaskId, TaskStatus};
use crate::worker::{SimpleWorker, Worker};
use crate::workflow::{Workflow, WorkflowError, WorkflowExecutionStatus};

#[derive(Debug)]
pub struct ExecutionStatus<'a> {
    elapsed_unit: usize,
    // task_execution_statuses: Vec<TaskExecutionStatus>,
    worker_statuses: Vec<WorkerStatus>,
    workflow_status: WorkflowExecutionStatus<'a>,
}

#[derive(Debug)]
pub struct WorkerStatus {
    worker_id: usize,
    task_id: Option<TaskId>,
    // task_name: Option<&'a str>,
    // progress: f32,
}

pub struct Controler {
    scheduler: Box<dyn Scheduler>,
    workers: Vec<Box<dyn Worker>>,
    workflow: Workflow,
    elapsed_unit: usize,
}

impl Controler {
    pub fn new(workflow: Workflow, config: Config) -> Self {
        let scheduler: Box<dyn Scheduler> = match config.scheduler.algorithm {
            SchedulingAlgorithm::Sjf => Box::new(SJFScheduler),
            SchedulingAlgorithm::Ljf => Box::new(LJFScheduler),
        };

        let mut workers: Vec<Box<dyn Worker>> = vec![];
        let mut worker_id = 1;
        for _ in 0..(config.worker.count) {
            workers.push(Box::new(SimpleWorker {
                id: worker_id,
                task_id: None,
            }));
            worker_id += 1;
        }

        Self {
            scheduler: scheduler,
            workers,
            workflow,
            elapsed_unit: 0,
        }
    }

    pub fn tick(&mut self) -> ExecutionStatus {
        // While idle workers remain and ready tasks exist,
        // assign next task to the worker
        println!("{}", self.workflow.ready_tasks().len());
        println!("!!!!!");
        while let Some(worker) = self.workers.iter_mut().find(|w| w.is_idle())
            && let Some(next_task_id) = self.scheduler.next_task(&self.workflow.ready_tasks())
        {
            worker.assign_task(&mut self.workflow, next_task_id);
        }

        // tick each worker
        self.workers
            .iter_mut()
            .for_each(|worker| worker.tick(&mut self.workflow));

        self.elapsed_unit += 1;

        ExecutionStatus {
            elapsed_unit: self.elapsed_unit,
            worker_statuses: self
                .workers
                .iter()
                .map(|worker| WorkerStatus {
                    worker_id: worker.get_id(),
                    task_id: worker.get_task_id(),
                })
                .collect(),
            workflow_status: self.workflow.get_execution_status(),
        }
    }

    pub fn is_finished(&self) -> bool {
        self.workflow.is_finished()
    }
}
