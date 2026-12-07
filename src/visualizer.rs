use crate::{controller::ExecutionStatus, worker, workflow::Workflow};
use std::io::{self, Write};
pub trait Visualizer {
    fn render(&self, status: &ExecutionStatus) -> io::Result<()>;
}

pub struct TuiVisualizer {}

impl TuiVisualizer {
    fn progress_bar(&self, completed: usize, total: usize) -> String {
        let width = 20;
        let filled = completed * width / total;

        format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
    }
}

impl Visualizer for TuiVisualizer {
    fn render(&self, status: &ExecutionStatus) -> io::Result<()> {
        print!("\x1b[H\x1b[2J");

        println!(
            "| {:10} | {:10} | {:20} | Progress",
            "Worker", "Status", "Task"
        );

        for worker_status in &status.worker_statuses {
            if let Some(task_id) = worker_status.task_id {
                let task = status
                    .workflow_status
                    .task_statuses
                    .iter()
                    .find(|t| t.task_id == task_id)
                    .unwrap();
                println!(
                    // "| {:10} | {:15} | {} {:3}%",
                    "| {:<10.10} | {:<10.10} | {:<20.20} | {:<20.20} {:3}% |",
                    format!("Worker {}", worker_status.worker_id),
                    "Running",
                    task.task_name,
                    self.progress_bar(task.processed_duration, task.duration),
                    ((task.processed_duration) as f32 / (task.duration) as f32 * 100.0) as usize,
                );
            } else {
                println!(
                    "| {:<10.10} | {:<10.10} | {:<20.20} | {:<20.20} {:4} |",
                    format!("Worker {}", worker_status.worker_id),
                    "Idle",
                    "-",
                    "-",
                    ""
                );
            }
        }

        println!("\nElapsed time: {} seconds", status.elapsed_unit);

        io::stdout().flush()
    }
}
