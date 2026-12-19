# JobRivet

**A Distributed Job Execution System built with Rust, Tokio, and PostgreSQL.**

JobRivet is a job execution system designed to run background jobs using multiple concurrent workers.

The goal of this project is to explore and implement distributed systems concepts in a practical way, using Rust and its async ecosystem.

Instead of keeping these concepts limited to system design diagrams and theory, JobRivet puts them into working code.

## Tech Stack

- **Rust** – Core implementation.
- **Tokio** – Asynchronous runtime and concurrency.
- **Axum** – HTTP API.
- **PostgreSQL** – Persistent job storage and job queue.
- **SQLx** – Database access and migrations.
- **Docker** – Local development environment.

## How It Works

At a high level:

1. A client submits a job through the API.
2. The job is stored in PostgreSQL.
3. Workers continuously look for available jobs.
4. A worker atomically claims a job before executing it.
5. The worker executes the corresponding handler.
6. The job status is updated based on the execution result.
7. Failed or interrupted jobs can be retried or recovered based on their execution state.

Multiple workers can operate concurrently while PostgreSQL coordinates job claiming.

## Features — Phase 1

- Job submission through HTTP API.
- Job status tracking.
- Multiple concurrent workers.
- Atomic job claiming using PostgreSQL.
- Transaction-safe claiming with `FOR UPDATE SKIP LOCKED`.
- Job execution and status management.
- Retry handling for failed jobs.
- Worker leases and failure recovery.
- Heartbeats and worker health tracking.
- Recovery of jobs left unfinished by failed workers.

## Reliability

JobRivet includes mechanisms to handle common worker failures.

For example:
- A worker fails while executing a job.
- A job remains in the running state without being completed.
- A job needs to be made available for another execution attempt.

Leases, retries, and recovery mechanisms help handle these situations.

**Important:** JobRivet is currently an evolving project. These mechanisms provide a foundation for reliability, but production readiness, failure testing, and further improvements are still ongoing.

## Scalability

The architecture supports multiple workers executing jobs concurrently.

Workers coordinate through PostgreSQL rather than relying on in-memory coordination.

Currently, job handlers are implemented within the project. To adapt JobRivet to a different use case, you will need to fork the repository and implement your own handlers.

## Project Status

<badge color="success">Phase 1 completed</badge>

The first phase focuses on building the core job execution flow, API, database operations, and worker execution model.

Future development may explore:

- External handler support.
- Reusable Rust crate architecture.
- Better worker coordination and management.
- Improved monitoring and observability.
- Advanced scheduling capabilities.
- Performance and load testing.
- Exploring alternative queue backends.

## Why This Project?

This project is part of my journey to get deeper into Rust, asynchronous programming, and backend system design.

It gives me an opportunity to understand how concepts like concurrency, atomic operations, retries, leases, and failure recovery work when implemented in a real system.

There is still a lot to explore, and this is just the beginning.

---

**Built with Rust 🦀**
