# Serverless Payment Notifications in Rust

> This is a prototype. It is not connected to any real payment provider or production system.

A payment notification pipeline built with Rust on AWS. It handles high volumes of incoming payment events without dropping data or running up a large cloud bill.

## The Problem

When a customer pays online, the payment provider sends a notification to the merchant's server. That works fine when traffic is low.

Now imagine Black Friday. Thousands of payments happening every second. Two things go wrong with a simple setup:

**Events get dropped.** If the server is busy saving to a database when the next notification arrives, it can miss it. The merchant never knows the customer paid. The order never ships.

**It gets expensive.** To handle traffic spikes, teams run large servers around the clock even when most hours are quiet. Node.js or Python functions need 256 MB or more just to start. That cost adds up at scale.

## How This Project Solves It

The pipeline is split into two parts connected by a queue.

The first part accepts incoming notifications as fast as possible and puts them on the queue. It never touches the database directly, so a slow database never slows it down. It just acknowledges the request and moves on.

The queue holds notifications safely. Even if thousands arrive at once, nothing is lost.

The second part reads from the queue and saves each notification to the database. If one fails, only that one is retried. The rest go through fine.

If a message keeps failing after several retries, it moves to a dead-letter queue instead of blocking the main queue. This keeps bad messages from getting stuck in an infinite retry loop and lets you inspect them separately to find out what went wrong.

## Architecture

```
Merchant server
      |
      |  POST /events
      v
+-------------+
| HTTP API    |  public HTTPS endpoint (API Gateway v2)
+------+------+
       |
       v
+-------------+
|  Receiver   |  Lambda 1 (Rust, 128 MB, ARM64)
|   Lambda    |  validates the payload
|             |  puts it on the queue
|             |  returns 202
+------+------+
       |
       v
+-------------+
|  SQS Queue  |  holds messages safely
|             |  survives traffic spikes
|             |  retries failed messages automatically
|             |  moves poison messages to a dead-letter queue
+------+------+
       |  batch of up to 10 messages
       v
+-------------+
|  Processor  |  Lambda 2 (Rust, 128 MB, ARM64)
|   Lambda    |  reads each message
|             |  adds an event ID and timestamp
|             |  saves to DynamoDB
|             |  expires old records automatically (TTL)
|             |  only retries the ones that failed
+------+------+
       |
       v
+-------------+
|  DynamoDB   |  permanent storage, pay-per-request
+-------------+
```

## Why Rust

Rust runs comfortably at 128 MB. The binary itself initialises fast.

At high volume, the memory difference means a lower AWS bill. Rust also has no garbage collector, so there are no random pauses during request handling.

## Project Structure

```
.github/workflows/deploy.yml        runs tests on every push, builds and deploys on merge to main
infra/
  bin/index.ts                      CDK entrypoint, defines dev/staging/prod stacks
  lib/
    payment-ingest-stack.ts         top-level stack wiring
    common/
      compute/
        rust-lambda.ts              base Lambda construct for Rust binaries
        receiver-lambda.ts          HTTP API + receiver Lambda
        processor-lambda.ts         SQS event source + processor Lambda
      messaging/
        payment-queue.ts            SQS queue and dead-letter queue
      storage.ts                    DynamoDB table
src/
  models/
    payment_event.rs                domain model: PaymentEvent
  entities/
    payment_event_record.rs         database record: PaymentEventRecord (owns DynamoDB field mapping)
  errors.rs                         shared error types
  aws/
    queue.rs                        SQS client wrapper (EventQueue)
    dynamodb.rs                     generic DynamoDB client wrapper (DynamoStore)
  stores/
    payment_event_store.rs          PaymentEventSaver trait + PaymentEventStore
  services/
    enqueue.rs                      receiver business logic (publish_event)
    persist.rs                      processor business logic (persist_event)
  bin/
    receiver.rs                     Lambda 1: thin HTTP adapter
    processor.rs                    Lambda 2: thin SQS adapter
tests/
  receiver_test.rs                  unit tests for receiver business logic
  processor_test.rs                 unit tests for processor business logic
infra/
  test/
    infra.test.ts                   CDK infrastructure tests
Cargo.toml
```

## Running Locally

You need [Rust](https://rustup.rs), [AWS CDK](https://docs.aws.amazon.com/cdk/v2/guide/getting_started.html), and AWS credentials configured on your machine.

Install [cargo-lambda](https://www.cargo-lambda.info/guide/installation.html) for building Lambda binaries.

Run all tests:

```bash
cargo test                            # Rust unit tests
cargo lambda build --release --arm64  # build Lambda binaries
cd infra && npm test                  # CDK infrastructure tests
```

Deploy to AWS:

```bash
cd infra
npm install
npx cdk bootstrap   # only needed the first time
npx cdk deploy
```

After deploying, CDK prints the API URL. Send a test event:

```bash
curl -X POST https://<your-api-id>.execute-api.us-east-1.amazonaws.com/events \
  -H "Content-Type: application/json" \
  -d '{
    "id": "evt_1Nls0X2eZvKYlo2C",
    "event_type": "payment_intent.succeeded",
    "amount": 4999,
    "currency": "usd",
    "customer_id": "cus_1234"
  }'
```

You should get back:

```json
{ "status": "accepted" }
```

## CI/CD

Every push runs the test suite (Rust unit tests and CDK infrastructure tests).

Merging to main builds the Lambda binaries and deploys automatically.