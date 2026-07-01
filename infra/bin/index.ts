#!/usr/bin/env node
import * as cdk from 'aws-cdk-lib';
import { PaymentIngestStack } from '../lib/payment-ingest-stack';

const app = new cdk.App();

new PaymentIngestStack(app, 'PaymentIngestStack-Dev', {
  dbPrefix: 'payment-ingest-dev',
});

// new PaymentIngestStack(app, 'PaymentIngestStack-Staging', {
//   dbPrefix: 'payment-ingest-staging',
//   env: {
//     account: process.env.STAGING_ACCOUNT_ID,
//     region: 'ap-southeast-1',
//   },
// });

// new PaymentIngestStack(app, 'PaymentIngestStack-Prod', {
//   dbPrefix: 'payment-ingest-prod',
//   env: {
//     account: process.env.PROD_ACCOUNT_ID,
//     region: 'ap-southeast-1',
//   },
// });
