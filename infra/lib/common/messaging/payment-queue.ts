import * as cdk from 'aws-cdk-lib';
import * as sqs from 'aws-cdk-lib/aws-sqs';
import { Construct } from 'constructs';

export interface PaymentQueueProps {
  dbPrefix: string;
}

export class PaymentQueue extends Construct {
  public readonly paymentIngestQueue: sqs.Queue;
  public readonly paymentIngestDlq: sqs.Queue;

  constructor(scope: Construct, id: string, props: PaymentQueueProps) {
    super(scope, id);

    this.paymentIngestDlq = new sqs.Queue(this, 'PaymentIngestDlq', {
      queueName: `${props.dbPrefix}-dlq`,
      retentionPeriod: cdk.Duration.days(14),
    });

    this.paymentIngestQueue = new sqs.Queue(this, 'PaymentIngestQueue', {
      queueName: `${props.dbPrefix}`,
      visibilityTimeout: cdk.Duration.seconds(30),
      deadLetterQueue: { queue: this.paymentIngestDlq, maxReceiveCount: 3 },
    });

  }
}
