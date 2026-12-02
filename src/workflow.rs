use crate::task::Task;
use crate::task::TaskId;
use std::collections::VecDeque;

pub struct Workflow {
    tasks: Vec<Task>,
}

impl Workflow {
    pub fn new() -> Self {
        Self { tasks: vec![] }
    }

    fn status() {
        todo!()
    }

    fn ready_tasks() {
        todo!()
    }
}
