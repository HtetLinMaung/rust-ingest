import * as cdk from 'aws-cdk-lib';
import { Construct } from 'constructs';
import { ReceiverLambda } from './common/compute/receiver-lambda';
import { ProcessorLambda } from './common/compute/processor-lambda';
import { PaymentQueue } from './common/messaging/payment-queue';
import { Storage } from './common/storage';

export interface PaymentIngestStackProps extends cdk.StackProps {
  dbPrefix: string;
}

export class PaymentIngestStack extends cdk.Stack {
  constructor(scope: Construct, id: string, props: PaymentIngestStackProps) {
    super(scope, id, props);

    const storage = new Storage(this, 'Storage', { dbPrefix: props.dbPrefix });
    const { paymentIngestQueue, paymentIngestDlq } = new PaymentQueue(this, 'Messaging', { dbPrefix: props.dbPrefix });
    const { paymentIngestApi } = new ReceiverLambda(this, 'Receiver', { paymentIngestQueue });
    new ProcessorLambda(this, 'Processor', { paymentIngestQueue, storage, dbPrefix: props.dbPrefix });

    this.registerOutputs([
      { key: 'ApiEndpoint', value: `${paymentIngestApi.url}events`, description: 'POST payment events here' },
      { key: 'DlqUrl', value: paymentIngestDlq.queueUrl, description: 'Monitor this queue for poison-pill messages' },
    ]);
  }

  private registerOutputs(outputs: { key: string; value: string; description: string }[]): void {
    for (const { key, value, description } of outputs) {
      new cdk.CfnOutput(this, key, { value, description });
    }
  }
}
