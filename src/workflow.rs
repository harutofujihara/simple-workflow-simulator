use crate::task::Task;
use crate::workflow_config::TaskConfig;
use crate::workflow_config::WorkflowConfig;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

pub struct Workflow {
    name: String,
    tasks: Vec<Task>,
}

pub enum WorkflowError {
    // Invalid DAG, duplicate tasks
    Invalid,
}

impl Workflow {
    fn has_duplicate_strings(items: &[&str]) -> bool {
        let mut seen = HashSet::with_capacity(items.len());
        items.iter().any(|s| !seen.insert(s))
    }

    /// validate if there is no duplicate nodes
    fn validate_no_duplicate(config: &WorkflowConfig) -> Result<(), WorkflowError> {
        let task_names: Vec<&str> = config.tasks.iter().map(|t| t.name.as_str()).collect();
        if !Self::has_duplicate_strings(&task_names) {
            Err(WorkflowError::Invalid)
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
            let current: &TaskConfig = config
                .tasks
                .iter()
                .find(|t| t.name == current_name)
                .unwrap();

            for next_name in &current.dependencies {
                if indegrees.contains_key(next_name.as_str()) {
                    *indegrees.get_mut(next_name.as_str()).unwrap() -= 1;
                }
                if *indegrees.get(next_name.as_str()).unwrap() == 0 {
                    q.push_back(next_name);
                }
            }
        }

        if passed_count != config.tasks.len() {
            return Err(WorkflowError::Invalid);
        }

        Ok(())
    }

    fn build_workflow(config: &WorkflowConfig) -> Workflow {
        let mut name_to_id: HashMap<&str, usize> = HashMap::new();
        let mut id: usize = 1;
        config.tasks.iter().for_each(|t| {
            name_to_id.insert(&t.name.as_str(), id);
            id += 1;
        });

        let tasks = config
            .tasks
            .iter()
            .map(|t| {
                Task::new(
                    name_to_id[t.name.as_str()],
                    t.name.clone(),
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

    pub fn new(config: &WorkflowConfig) -> Result<Self, WorkflowError> {
        Self::validate_no_duplicate(config)?;
        Self::validate_dag_structure(config)?;

        Ok(Self::build_workflow(config))
    }

    fn status() {
        todo!()
    }

    fn ready_tasks() {
        todo!()
    }
}
