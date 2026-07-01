import * as cdk from 'aws-cdk-lib';
import { SqsEventSource } from 'aws-cdk-lib/aws-lambda-event-sources';
import * as sqs from 'aws-cdk-lib/aws-sqs';
import { Construct } from 'constructs';
import { Storage } from '../storage';
import { RustLambda } from './rust-lambda';

export interface ProcessorLambdaProps {
  paymentIngestQueue: sqs.Queue;
  storage: Storage;
  dbPrefix: string;
}

export class ProcessorLambda extends Construct {
  constructor(scope: Construct, id: string, props: ProcessorLambdaProps) {
    super(scope, id);

    const fn = new RustLambda(this, 'Fn', {
      binName: 'processor',
      timeout: cdk.Duration.seconds(10),
      environment: {
        DB_PREFIX: props.dbPrefix,
      },
    });

    props.storage.paymentEventsDb.grantWriteData(fn);

    fn.addEventSource(
      new SqsEventSource(props.paymentIngestQueue, {
        batchSize: 10,
        reportBatchItemFailures: true,
        maxBatchingWindow: cdk.Duration.seconds(5),
      })
    );
  }
}
