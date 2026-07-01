import * as cdk from 'aws-cdk-lib';
import * as dynamodb from 'aws-cdk-lib/aws-dynamodb';
import { Construct } from 'constructs';

export interface StorageProps {
  dbPrefix: string;
}

export class Storage extends Construct {
  public readonly paymentEventsDb: dynamodb.Table;

  constructor(scope: Construct, id: string, props: StorageProps) {
    super(scope, id);

    this.paymentEventsDb = new dynamodb.Table(this, 'PaymentEventsDb', {
      tableName: `${props.dbPrefix}-payment-events`,
      partitionKey: { name: 'event_id', type: dynamodb.AttributeType.STRING },
      timeToLiveAttribute: 'ttl',
      billingMode: dynamodb.BillingMode.PAY_PER_REQUEST,
      removalPolicy: cdk.RemovalPolicy.RETAIN,
    });
  }
}
