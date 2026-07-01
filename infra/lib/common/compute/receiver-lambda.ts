import * as cdk from 'aws-cdk-lib';
import * as apigwv2 from 'aws-cdk-lib/aws-apigatewayv2';
import { HttpLambdaIntegration } from 'aws-cdk-lib/aws-apigatewayv2-integrations';
import * as sqs from 'aws-cdk-lib/aws-sqs';
import { Construct } from 'constructs';
import { RustLambda } from './rust-lambda';

export interface ReceiverLambdaProps {
  paymentIngestQueue: sqs.Queue;
}

export class ReceiverLambda extends Construct {
  public readonly paymentIngestApi: apigwv2.HttpApi;

  constructor(scope: Construct, id: string, props: ReceiverLambdaProps) {
    super(scope, id);

    const fn = new RustLambda(this, 'Fn', {
      binName: 'receiver',
      timeout: cdk.Duration.seconds(5),
      environment: {
        PAYMENT_INGEST_QUEUE_URL: props.paymentIngestQueue.queueUrl,
      },
    });

    props.paymentIngestQueue.grantSendMessages(fn);

    this.paymentIngestApi = new apigwv2.HttpApi(this, 'PaymentIngestApi', {
      apiName: 'payment-ingest-api',
    });

    this.paymentIngestApi.addRoutes({
      path: '/events',
      methods: [apigwv2.HttpMethod.POST],
      integration: new HttpLambdaIntegration('Receiver', fn),
    });

  }
}
