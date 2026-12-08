//! Manages task execution and workflow state transitions.

use crate::config::{Config, SchedulingAlgorithm};
use crate::scheduler::{LJFScheduler, SJFScheduler, Scheduler};
use crate::task::TaskId;
use crate::worker::{SimpleWorker, Worker};
use crate::workflow::{Workflow, WorkflowExecutionStatus};

/// The status of the workflow execution
#[derive(Debug)]
pub struct ExecutionStatus<'a> {
    pub elapsed_unit: usize,
    pub worker_statuses: Vec<WorkerStatus>,
    pub workflow_status: WorkflowExecutionStatus<'a>,
}

/// The status of workers
#[derive(Debug)]
pub struct WorkerStatus {
    pub worker_id: usize,
    pub task_id: Option<TaskId>,
}

/// The controller orchestrate the workflow execution
pub struct Controler {
    scheduler: Box<dyn Scheduler>,
    workers: Vec<Box<dyn Worker>>,
    workflow: Workflow,
    elapsed_unit: usize,
}

impl Controler {
    /// Make a new controller with the given config and workflow
    pub fn new(workflow: Workflow, config: Config) -> Self {
        let scheduler: Box<dyn Scheduler> = match config.scheduler.algorithm {
            SchedulingAlgorithm::Sjf => Box::new(SJFScheduler),
            SchedulingAlgorithm::Ljf => Box::new(LJFScheduler),
        };

        let mut workers: Vec<Box<dyn Worker>> = vec![];
        for worker_id in (1..).take(config.worker.count) {
            workers.push(Box::new(SimpleWorker::new(worker_id)));
        }

        Self {
            scheduler,
            workers,
            workflow,
            elapsed_unit: 0,
        }
    }

    /// Tick the execution
    /// Assign tasks to workers and make them tick
    /// Returns the progress and status of the execution
    pub fn tick(&mut self) -> ExecutionStatus<'_> {
        // deassign tasks completed from worker
        self.workers.iter_mut().for_each(|worker| worker.pre_tick());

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

    /// Returns the current progress and status of the execution
    pub fn status(&self) -> ExecutionStatus<'_> {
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

    /// Returns if the workflow execution is finished
    pub fn is_finished(&self) -> bool {
        self.workflow.is_finished()
    }
}
