//! Provides terminal visualization for the workflow simulator.
//!
//! A substantial portion of this module was implemented with AI assistance.

use crate::controller::ExecutionStatus;
use std::io::{self, Write};

/// A visualizer responsible for displaying the workflow progress
pub trait Visualizer {
    fn init(&self) -> io::Result<()>;
    fn render(&self, status: &ExecutionStatus) -> io::Result<()>;
    fn finish(&self, status: &ExecutionStatus) -> io::Result<()>;
}

/// A visualizer displaying the progress through Terminal
#[derive(Default)]
pub struct TuiVisualizer {}

impl TuiVisualizer {
    fn progress_bar(&self, completed: usize, total: usize) -> String {
        let width = 20;
        let filled = completed * width / total;

        format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
    }

    fn draw(&self, status: &ExecutionStatus) -> io::Result<()> {
        println!("Workflow: {}", status.workflow_status.workflow_name);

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

impl Visualizer for TuiVisualizer {
    fn init(&self) -> io::Result<()> {
        // switch Alternate Screen Buffer
        print!("\x1b[?1049h");
        io::stdout().flush()
    }

    fn render(&self, status: &ExecutionStatus) -> io::Result<()> {
        // move cursor top left and erase rendering
        print!("\x1b[H\x1b[2J");
        self.draw(status)
    }

    fn finish(&self, status: &ExecutionStatus) -> io::Result<()> {
        // close Alternate Screen Buffer
        print!("\x1b[?1049l");
        self.draw(status)
    }
}
