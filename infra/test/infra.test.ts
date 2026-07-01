import * as cdk from "aws-cdk-lib";
import { Match, Template } from "aws-cdk-lib/assertions";
import { execSync } from "child_process";
import * as path from "path";
import { PaymentIngestStack } from "../lib/payment-ingest-stack";

function synthesize(): Template {
  const app = new cdk.App();
  const stack = new PaymentIngestStack(app, "TestStack", { dbPrefix: "test" });
  return Template.fromStack(stack);
}

describe("PaymentIngestStack", () => {
  let template: Template;

  beforeAll(() => {
    template = synthesize();
  });

  test("DynamoDB has TTL enabled", () => {
    template.hasResourceProperties("AWS::DynamoDB::Table", {
      TimeToLiveSpecification: { AttributeName: "ttl", Enabled: true },
    });
  });

  test("DynamoDB uses pay-per-request billing", () => {
    template.hasResourceProperties("AWS::DynamoDB::Table", {
      BillingMode: "PAY_PER_REQUEST",
    });
  });

  test("processor reports partial batch failures", () => {
    template.hasResourceProperties("AWS::Lambda::EventSourceMapping", {
      FunctionResponseTypes: ["ReportBatchItemFailures"],
    });
  });

  test("receiver has queue URL env var", () => {
    // The main queue has a RedrivePolicy (pointing to DLQ); the DLQ does not.
    const queues = template.findResources("AWS::SQS::Queue", {
      Properties: { RedrivePolicy: Match.anyValue() },
    });
    const queueLogicalId = Object.keys(queues)[0];

    template.hasResourceProperties("AWS::Lambda::Function", {
      Timeout: 5,
      Environment: {
        Variables: { PAYMENT_INGEST_QUEUE_URL: { Ref: queueLogicalId } },
      },
    });
  });

  test("processor has db prefix env var", () => {
    template.hasResourceProperties("AWS::Lambda::Function", {
      Environment: { Variables: { DB_PREFIX: "test" } },
    });
  });
});
