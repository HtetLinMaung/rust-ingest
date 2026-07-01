import * as cdk from 'aws-cdk-lib';
import * as lambda from 'aws-cdk-lib/aws-lambda';
import { Construct } from 'constructs';
import * as path from 'path';

export interface RustLambdaProps extends Omit<lambda.FunctionProps, 'runtime' | 'handler' | 'code'> {
  /** Binary name under target/lambda/<binName>/bootstrap */
  binName: string;
}

export class RustLambda extends lambda.Function {
  constructor(scope: Construct, id: string, props: RustLambdaProps) {
    const { binName, ...rest } = props;

    super(scope, id, {
      tracing: lambda.Tracing.ACTIVE,
      architecture: lambda.Architecture.ARM_64,
      runtime: lambda.Runtime.PROVIDED_AL2023,
      handler: 'bootstrap',
      code: lambda.Code.fromAsset(
        path.join(__dirname, `../../../../target/lambda/${binName}`)
      ),
      ...rest,
    });
  }
}
