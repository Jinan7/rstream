use aws_sdk_mediaconvert::{error::SdkError, operation::{get_preset::{GetPresetError, GetPresetOutput}}};
use aws_sdk_s3::config::http::HttpResponse;

pub async fn get_preset(
   client: &aws_sdk_mediaconvert::Client,
   name: &str,
) -> Result<GetPresetOutput, SdkError<GetPresetError, HttpResponse>>{

   let output = client
      .get_preset()
      .name(name)
      .send()
      .await?;

   Ok(output)
}
