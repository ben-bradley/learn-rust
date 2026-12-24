# Deployment (GitHub Actions → AWS Lambda)

This project deploys the Rust/Axum app to **AWS Lambda** automatically when changes are pushed to the `master` branch.

## High-level flow

1. Developer pushes code to `master` on GitHub (`ben-bradley/learn-rust`).
2. GitHub Actions workflow (`.github/workflows/deploy.yml`) runs on `ubuntu-latest`.
3. The workflow builds a Lambda `provided.al2023` bootstrap zip with `cargo-lambda` (x86_64).
4. The workflow requests a GitHub OIDC token and exchanges it with AWS STS for temporary AWS credentials (`AssumeRoleWithWebIdentity`).
5. The workflow calls `aws lambda update-function-code` to upload the new zip to the existing Lambda function.
6. Lambda serves the app via the function’s **Function URL** (public).

## Architecture diagram

```mermaid
flowchart TD
    Dev["Developer<br/>git push to master"] --> GH["GitHub<br/>ben-bradley/learn-rust"]

    subgraph GitHub_Actions["GitHub Actions (.github/workflows/deploy.yml)"]
        W1["Checkout + build<br/>cargo lambda build --release --x86-64"]
        W2["Request OIDC JWT<br/>(aud=sts.amazonaws.com)"]
        W3["Update Lambda code<br/>aws lambda update-function-code"]
        W1 --> W2 --> W3
    end

    GH -->|"push trigger (master)"| GitHub_Actions

    OIDC["GitHub OIDC issuer<br/>https://token.actions.githubusercontent.com"] -. "issues JWT (sub = repo/branch)" .-> W2

    subgraph AWS["AWS account <AWS_ACCOUNT_ID> (us-east-2)"]
        Provider["IAM OIDC Provider<br/>token.actions.githubusercontent.com<br/>audience: sts.amazonaws.com"]
        Role["IAM Role (deploy)<br/>github-deploy-learn-rust<br/>trust: provider + scoped sub/aud<br/>perms: lambda:UpdateFunctionCode/GetFunction*"]
        STS["AWS STS"]
        Lambda["Lambda function<br/>learn-rust<br/>provided.al2023 / x86_64"]
        URL["Lambda Function URL<br/>public HTTPS"]
        ExecRole["IAM Role (runtime)<br/>learn-lambda-execution"]
        Lambda --- ExecRole
        URL --> Lambda
    end

    W2 -->|"AssumeRoleWithWebIdentity"| STS
    Provider -. "trusted by" .-> Role
    STS -->|"validates trust policy"| Role
    STS -->|"temporary AWS credentials"| W3
    W3 -->|"UpdateFunctionCode (zip)"| Lambda

    User["Client / Browser / curl"] -->|"HTTPS request"| URL
```

## Components

### GitHub

- **Repository:** `ben-bradley/learn-rust`
- **Branch trigger:** `master` (`push` to `master`; also supports manual `workflow_dispatch`)
- **Workflow:** `.github/workflows/deploy.yml`
  - `permissions: id-token: write` — allows the job to request a GitHub OIDC JWT.
  - `permissions: contents: read` — allows checkout.
  - Builds: `cargo lambda build --release --x86-64 --output-format zip`
  - Deploys: `aws lambda update-function-code --function-name learn-rust --zip-file fileb://target/lambda/learn/bootstrap.zip`
- **GitHub OIDC token (issued by GitHub):** short-lived JWT used to authenticate to AWS (no long-lived AWS keys stored in GitHub). The workflow configures the token audience as `sts.amazonaws.com`.

### AWS

- **AWS account / region:** `<AWS_ACCOUNT_ID>` / `us-east-2`

- **IAM OIDC Identity Provider** (trusts GitHub’s token issuer)
  - ARN: `arn:aws:iam::<AWS_ACCOUNT_ID>:oidc-provider/token.actions.githubusercontent.com`
  - Provider URL/issuer: `https://token.actions.githubusercontent.com`
  - Audience: `sts.amazonaws.com`

- **IAM deploy role** (assumed by GitHub Actions via OIDC)
  - Role: `github-deploy-learn-rust`
  - ARN: `arn:aws:iam::<AWS_ACCOUNT_ID>:role/github-deploy-learn-rust`
  - Trust policy: allows `sts:AssumeRoleWithWebIdentity` from the GitHub OIDC provider, restricted to this repo/branch by `sub` (and `aud` = `sts.amazonaws.com`).
  - Important: GitHub’s OIDC `sub` for this repo includes immutable owner/repo IDs, e.g.  
    `repo:ben-bradley@2473094/learn-rust@1510255908:ref:refs/heads/master`
  - Permissions (inline, least privilege): `lambda:UpdateFunctionCode`, `lambda:GetFunction`, `lambda:GetFunctionConfiguration` on  
    `arn:aws:lambda:us-east-2:<AWS_ACCOUNT_ID>:function:learn-rust` only.

- **Lambda function** (the deployed app)
  - Name: `learn-rust`
  - Runtime: `provided.al2023` (Amazon Linux 2023 custom runtime)
  - Architecture: `x86_64`
  - Handler entrypoint: Rust `bootstrap` (built by `cargo-lambda`), using `lambda_http` to adapt API Gateway/Function URL requests to the Axum router.
  - Package deployed: `target/lambda/learn/bootstrap.zip`

- **Lambda Function URL** (public HTTP endpoint)
  - URL: `https://2gtoojdivb2xfdo6uiju5dn5tu0jdaxo.lambda-url.us-east-2.on.aws/`
  - Auth: `NONE` (public)
  - Invoke mode: `BUFFERED`

- **Lambda execution role** (used by the function at runtime, separate from the GitHub deploy role)
  - Role: `learn-lambda-execution`
  - Purpose: basic Lambda execution permissions (e.g. CloudWatch Logs). It is *not* the role GitHub assumes.

## Security model

- No AWS access keys are stored in GitHub. GitHub Actions receives a short-lived OIDC JWT and AWS STS exchanges it for temporary credentials.
- The IAM trust policy is scoped to a single repo and branch (`master`) via the OIDC `sub` claim.
- The deploy role permissions are scoped to a single Lambda function (update/get only).
- The runtime execution role is separate from the CI deploy role.

## Verify a deployment

```bash
# endpoint responds
curl https://2gtoojdivb2xfdo6uiju5dn5tu0jdaxo.lambda-url.us-east-2.on.aws/

# confirm last modified time / code hash
aws lambda get-function-configuration \
  --function-name learn-rust \
  --region us-east-2 \
  --query '{LastModified:LastModified,Runtime:Runtime,CodeSha256:CodeSha256,CodeSize:CodeSize}'
```

## Notes / caveats

- **In-memory state:** `UserStore` is in-memory, so data is lost on cold starts, scale-out, or redeploys. Add durable storage (e.g. DynamoDB) for persistence.
- **Branch name:** the workflow and IAM trust policy are bound to `master`. Renaming the branch requires updating both.
- **OIDC subject format:** GitHub includes immutable IDs in `sub`; if the repo is transferred/renamed or GitHub changes claim settings, confirm the trust policy `sub` matches the actual token claim.
- **Architecture:** built for x86_64 to match the Lambda function configuration.
- **Build artifact:** `target/lambda/` is generated build output (ignored by git). The deployable artifact is `bootstrap.zip` produced in CI.
