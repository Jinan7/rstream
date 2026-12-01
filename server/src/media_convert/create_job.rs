use aws_sdk_mediaconvert::{error::SdkError, operation::create_job::{CreateJobError, CreateJobOutput}, types::JobSettings};
use aws_sdk_s3::config::http::HttpResponse;

pub async fn create_job(
    client: &aws_sdk_mediaconvert::Client,
    settings: JobSettings
) -> Result<CreateJobOutput, SdkError<CreateJobError, HttpResponse>> {

    let output = client
        .create_job()
        .role("arn:aws:iam::094807032753:role/service-role/MediaConvert_Default_Role")
        .settings(settings)
        .send()
        .await?;

    Ok(output)
}