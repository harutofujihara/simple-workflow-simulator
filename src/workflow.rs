//! Defines workflows that has tasks consisting DAG structure
//! Provides constructor, validation, tick operation

use crate::task::Task;
use crate::task::TaskExecutionStatus;
use crate::task::TaskId;
use crate::task::TaskStatus;
use crate::workflow_config::WorkflowConfig;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

/// The workflow execution status representation for visualization
#[derive(Debug)]
pub struct WorkflowExecutionStatus<'a> {
    pub workflow_name: &'a str,
    pub task_statuses: Vec<TaskExecutionStatus<'a>>,
}

/// A DAG-based Workflow representation
#[derive(Debug)]
pub struct Workflow {
    name: String,
    tasks: Vec<Task>,
}

/// Invalid Workflow
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkflowError {
    InvalidDAG,
    DuplicateTaskNames,
}

impl std::fmt::Display for WorkflowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDAG {} => {
                write!(f, "Invalid DAG")
            }
            Self::DuplicateTaskNames {} => {
                write!(f, "Duplicate task names are detected. They must be unique.")
            }
        }
    }
}

impl std::error::Error for WorkflowError {}

impl Workflow {
    fn has_duplicate_strings(items: &[&str]) -> bool {
        let mut seen = HashSet::with_capacity(items.len());
        items.iter().any(|s| !seen.insert(s))
    }

    /// validate if there is no duplicate nodes
    fn validate_no_duplicate(config: &WorkflowConfig) -> Result<(), WorkflowError> {
        let task_names: Vec<&str> = config.tasks.iter().map(|t| t.name.as_str()).collect();
        if Self::has_duplicate_strings(&task_names) {
            Err(WorkflowError::DuplicateTaskNames)
        } else {
            Ok(())
        }
    }

    /// use topological sort to check DAG is not broken
    fn validate_dag_structure(config: &WorkflowConfig) -> Result<(), WorkflowError> {
        let mut indegrees: HashMap<&str, usize> = HashMap::new();
        config.tasks.iter().for_each(|t| {
            indegrees.insert(&t.name, t.dependencies.len());
        });

        let mut q: VecDeque<&str> = std::collections::VecDeque::new();

        let mut passed_count = 0;

        for (t, indegree) in &indegrees {
            if *indegree == 0 {
                q.push_back(t);
                passed_count += 1;
            }
        }

        while !q.is_empty() {
            let current_name = q.pop_front().unwrap();

            config.tasks.iter().for_each(|task| {
                if task.dependencies.iter().any(|d| d.as_str() == current_name)
                    && let Some(indegree) = indegrees.get_mut(task.name.as_str())
                {
                    *indegree -= 1;
                    if *indegree == 0 {
                        q.push_back(&task.name);
                        passed_count += 1;
                    }
                }
            });
        }

        if passed_count != config.tasks.len() {
            return Err(WorkflowError::InvalidDAG);
        }

        Ok(())
    }

    fn build_workflow(config: &WorkflowConfig) -> Workflow {
        let mut name_to_id: HashMap<&str, usize> = HashMap::new();
        let mut id: usize = 1;
        config.tasks.iter().for_each(|t| {
            name_to_id.insert(t.name.as_str(), id);
            id += 1;
        });

        let tasks = config
            .tasks
            .iter()
            .map(|t| {
                Task::new(
                    name_to_id[t.name.as_str()],
                    t.name.clone(),
                    if t.dependencies.is_empty() {
                        TaskStatus::Ready
                    } else {
                        TaskStatus::Waiting
                    },
                    t.duration,
                    t.dependencies
                        .iter()
                        .map(|d| name_to_id[d.as_str()])
                        .collect(),
                )
            })
            .collect();

        Workflow {
            name: config.name.clone(),
            tasks,
        }
    }

    /// Make a new workflow with the given workflow structure
    ///
    /// # Errors
    /// Returns [`WorkflowError::InvalidDAG`] unless the graph meets the DAG properties
    /// Returns [`WorkflowError::DuplicateTaskNames`] unless each task name is unique
    pub fn new(config: &WorkflowConfig) -> Result<Self, WorkflowError> {
        Self::validate_no_duplicate(config)?;
        Self::validate_dag_structure(config)?;

        Ok(Self::build_workflow(config))
    }

    /// Returns tasks that can be assign workers
    pub fn ready_tasks(&self) -> Vec<&Task> {
        self.tasks.iter().filter(|t| t.is_ready()).collect()
    }

    /// Get mutable reference of Task specified the ginve Task Id
    fn get_task_by_id(&mut self, task_id: TaskId) -> &mut Task {
        self.tasks
            .iter_mut()
            .find(|t| t.get_id() == task_id)
            .unwrap()
    }

    /// Start executing task
    /// if task duration is zero from the beginning,
    /// it's immediately done
    /// Returns true if the task is completed otherwise false
    pub fn start_task(&mut self, task_id: TaskId) -> bool {
        let task = self.get_task_by_id(task_id);
        task.start();

        let is_succeeded = task.is_succeeded();
        if is_succeeded {
            self.resolve_dependency(task_id);
        }

        is_succeeded
    }

    /// progress task
    ///
    /// Returns true if the task is completed otherwise false
    pub fn tick(&mut self, task_id: TaskId) -> bool {
        let task = self.get_task_by_id(task_id);

        task.tick();

        let is_succeeded = task.is_succeeded();
        if is_succeeded {
            self.resolve_dependency(task_id);
        }

        is_succeeded
    }

    /// Resolve dependencies of the given Task Id
    fn resolve_dependency(&mut self, task_id: TaskId) {
        self.tasks.iter_mut().for_each(|target| {
            target.resolve_dependency(task_id);
        });
    }

    /// Return the workflow progress status for visualization
    pub fn get_execution_status(&self) -> WorkflowExecutionStatus<'_> {
        WorkflowExecutionStatus {
            workflow_name: &self.name,
            task_statuses: self
                .tasks
                .iter()
                .map(|task| task.get_execution_status())
                .collect(),
        }
    }

    /// Returns if the workflow is completed
    pub fn is_finished(&self) -> bool {
        self.tasks.iter().all(|task| task.is_succeeded())
    }
}

// The following tests were generated with AI assistance.
#[cfg(test)]
mod tests {
    use super::*;

    fn parse_config(content: &str) -> WorkflowConfig {
        toml::from_str(content).unwrap()
    }

    #[test]
    fn rejects_duplicate_task_names() {
        let config = parse_config(
            r#"
            name = "test"

            [[tasks]]
            name = "A"
            duration = 1
            dependencies = []

            [[tasks]]
            name = "A"
            duration = 2
            dependencies = []
        "#,
        );

        assert!(matches!(
            Workflow::new(&config),
            Err(WorkflowError::DuplicateTaskNames)
        ));
    }

    #[test]
    fn rejects_cyclic_dependencies() {
        let config = parse_config(
            r#"
            name = "test"

            [[tasks]]
            name = "A"
            duration = 1
            dependencies = ["B"]

            [[tasks]]
            name = "B"
            duration = 1
            dependencies = ["A"]
        "#,
        );

        assert!(matches!(
            Workflow::new(&config),
            Err(WorkflowError::InvalidDAG)
        ));
    }

    #[test]
    fn rejects_missing_dependency() {
        let config = parse_config(
            r#"
            name = "test"

            [[tasks]]
            name = "A"
            duration = 1
            dependencies = ["B"]
        "#,
        );

        assert!(matches!(
            Workflow::new(&config),
            Err(WorkflowError::InvalidDAG)
        ));
    }

    #[test]
    fn executes_tasks_in_dependency_order() {
        let config = parse_config(
            r#"
            name = "test"

            [[tasks]]
            name = "A"
            duration = 1
            dependencies = []

            [[tasks]]
            name = "B"
            duration = 1
            dependencies = ["A"]
        "#,
        );

        let mut workflow = Workflow::new(&config).unwrap();

        assert_eq!(workflow.ready_tasks().len(), 1);
        assert_eq!(workflow.ready_tasks()[0].get_id(), 1);

        workflow.start_task(1);
        assert!(workflow.ready_tasks().is_empty());

        assert!(workflow.tick(1));
        assert_eq!(workflow.ready_tasks().len(), 1);
        assert_eq!(workflow.ready_tasks()[0].get_id(), 2);
        assert!(!workflow.is_finished());

        workflow.start_task(2);
        assert!(workflow.tick(2));
        assert!(workflow.is_finished());
    }
}
