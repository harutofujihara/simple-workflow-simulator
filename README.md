# Simple Workflow Simulator
Haruto Fujihara 2026

Simple Workflow Simulator is a simulation of a simple DAG-based workflow system, written in Rust.
A workflow consists of tasks with dependencies, task duration.
The scheduling algorithm in which the next task is prioritized is allowed to switch to observe the behavior differences.
The simulator displays workflow progress through a simple TUI.

This is the project for the CS-523 course at PSU.

## Quickstart
```sh
% git clone https://github.com/harutofujihara/simple-workflow-simulator.git
% cd simple-workflow-simulator
% cargo run
```

## Usage
To execute the simulation, run the command below:
```
% cargo run -- [--config <config_file>] [--workflow <workflow_file>]
```
For example,
```
% cargo run -- --config config-ljf.toml --workflow workflow-with-empty-task.toml
```

Both arguments are optional. If they are not given, fallback to `config.toml` and `workflow.toml` respectively.

## Configuration
### Simulation Configuration Example (config.toml)
```toml
[worker]
count = 2

[scheduler]
# Scheduling algorithm
#
# In this project, the scheduling algorithm refers to how to choose next one from multiple ready tasks
# when there is at least one idle worker and multiple ready tasks.
#
# You can choose sjf or ljf
algorithm = "sjf"
```

### Workflow Example (workflow.toml)
Task names must be unique, and dependencies must form a directed acyclic graph (DAG).
```toml
name = "mini-ex-etl"

[[tasks]]
name = "extract_orders"
duration = 3
dependencies = []

[[tasks]]
name = "extract_products"
duration = 2
dependencies = []

[[tasks]]
name = "transform"
duration = 4
dependencies = ["extract_orders", "extract_products"]

[[tasks]]
name = "load"
duration = 8
dependencies = ["transform"]
```

## Example
The same workflow with SJF and LJF scheduling algorithms:
```sh
% cargo run -- --config config.toml 
   Compiling simple-workflow-simulator v0.1.0 (/Users/haruto/Desktop/psu/CS523-Rust-Programming/simple-workflow-simulator)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.65s
     Running `target/debug/simple-workflow-simulator --config config.toml`
Workflow: scheduling-comparison
| Worker     | Status     | Task                 | Progress
| Worker 1   | Running    | load                 | ████████████████████ 100% |
| Worker 2   | Idle       | -                    | -                         |

Elapsed time: 15 seconds
%
% cargo run -- --config config-ljf.toml 
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running `target/debug/simple-workflow-simulator --config config-ljf.toml`
Workflow: scheduling-comparison
| Worker     | Status     | Task                 | Progress
| Worker 1   | Running    | load                 | ████████████████████ 100% |
| Worker 2   | Idle       | -                    | -                         |

Elapsed time: 11 seconds
```

By changing the workflow structure, the number of workers, and the scheduling algorithm, we can observe different emergent behaviors at the workflow level.

## Testing
Some component files include basic unit tests.
```sh
% cargo test
```

I checked the behavior by executing the cli.
I also did some monkey testings with different workflows or configurations.

## Project Review
- I felt like I didn't understand the ownership system and the lifetimes well enough to utilize them effectively. However, I also found that the excellent compiler suggestions enabled me to at least make the program work.
- I was able to leverage traits and trait objects to abstract and separate behaviors.
- In this project I didn't tackle lower layers or system programming. I want to explore such areas in Rust next time so that I can understand more how we benefit from Rust in such areas.

I'm somewhat satisfied in that I managed to build something that works largely as originally intended.
However, there were some parts that I couldn't implement well as I expected or had to leave out due to time and size concern.

- I omitted the failure rate and retry mechanisms that I intended at first.
- Workflow progress history is not saved anywhere. Kind of output files or	richer visualization is needed.

There is also room for improvement in the future

- Introduce resource consumptions such as each worker's CPU or memory limits considerations.
- Expand the options of some components such as worker, scheduler, and visualizer since I tried to make them interchangeable.
- Enable multiple execution simulations simultaneously. It requires refactoring and reconsidering the architecture to resolve tight coupling.


## AI acknowledgement
I designed and implemented most parts of the code myself.

However, I utilized ChatGPT assistance in some parts including:

- Unit tests were generated with AI assistance.
- Terminal visualization code was generated with AI assistance.
- A sample `workflow.toml` was generated with AI assistance.
- Toml file deserialization code was generated with AI assistance.
- I discussed a few parts regarding the architecture, such as components and responsibilities separations.

## License
This project is licensed under either of

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)
