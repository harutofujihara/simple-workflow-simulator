mod simulator;
mod controller;
mod task;
mod worker;
mod workflow;
mod scheduler;
mod visualizer;

use task::Task;
use workflow::Workflow;

// - Workflow
//   - Task
//     - Status
//
// - Controler
// - Worker

fn main() {
    println!("Hello, world!");

    let task = Task::new(1);
    // first, check if workflow is DAG
    // if not, output error

    // for each seconds, iterate tasks of workflow
    // reduce duration of Running tasks
    // if duration become 0, change the task Status
    // check tasks and put them in queue if their status is Waiting
    // and all their dependencies have completed
}
