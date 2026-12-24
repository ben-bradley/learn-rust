# learn-rust

A small learning project I built to get hands-on experience with **Rust** and with designing a **CI/CD pipeline** that deploys a service to **AWS Lambda** using **GitHub Actions**.

## Purpose

This repository is intentionally simple as an application, but it represents real end-to-end work I wanted to practice and demonstrate:

- Building a small HTTP API in Rust
- Packaging a Rust service for AWS Lambda
- Automating build and deployment with GitHub Actions
- Using GitHub Actions OIDC to authenticate to AWS (no long-lived AWS credentials in CI)

## What it demonstrates

- **Rust web service:** An Axum-based API with basic routes and JSON request/response handling.
- **Serverless deployment:** The same Rust app runs on AWS Lambda (`provided.al2023`, custom runtime/bootstrap) behind a Lambda Function URL.
- **CI/CD pipeline:** Pushing to `master` triggers a GitHub Actions workflow that builds and deploys the Lambda automatically.
- **Secure AWS access from CI:** GitHub Actions assumes an AWS IAM role via OpenID Connect (OIDC), using short-lived credentials scoped to the deployment role/function.

## Tech stack

- **Language:** Rust
- **Web framework:** Axum
- **Lambda adapter/runtime:** `lambda_http` + `cargo-lambda` (custom `provided.al2023` bootstrap)
- **CI/CD:** GitHub Actions
- **Cloud:** AWS Lambda, IAM (OIDC provider + roles), Lambda Function URL

## API

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/` | Health/simple response (`Hello, World!`) |
| `POST` | `/users` | Create a user |
| `GET` | `/users` | List users |
| `GET` | `/users/{id}` | Get a user by ID |

> Note: user data is stored in memory for simplicity, so it does not persist across Lambda cold starts, scale-out, or redeployments.

## CI/CD & deployment

On push to `master`, GitHub Actions:

1. Builds the Rust Lambda package (`cargo lambda build --release --x86-64 --output-format zip`)
2. Authenticates to AWS using OIDC (`AssumeRoleWithWebIdentity`)
3. Updates the Lambda function code (`aws lambda update-function-code`)

For the detailed architecture and AWS/GitHub configuration, see [docs/deployment.md](docs/deployment.md).

## Local development

Prerequisites: Rust toolchain (`cargo`).

```bash
# run locally
cargo run

# run tests/checks
cargo test
cargo check
```

To build the Lambda artifact locally (requires `cargo-lambda`):

```bash
cargo lambda build --release --x86-64 --output-format zip
```

## Project status

This is a learning/portfolio project and a foundation I can extend with things like persistent storage (e.g. DynamoDB), structured logging/observability, infrastructure-as-code, and more complete test coverage.
