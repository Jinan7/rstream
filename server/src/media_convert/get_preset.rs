use aws_sdk_mediaconvert::{error::SdkError, operation::{create_job::{CreateJob, builders::CreateJobFluentBuilder}, get_preset::{GetPreset, GetPresetError, GetPresetOutput, builders::GetPresetFluentBuilder}}};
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


#[cfg(test)]
mod test {
    use aws_config::BehaviorVersion;

use crate::media_convert::get_preset;


   #[tokio::test]
   async fn get_preset_test() {

      let config = aws_config::load_defaults(BehaviorVersion::latest()).await;
      let client = aws_sdk_mediaconvert::Client::new(&config);

      let result = get_preset(&client, "").await.expect("failed to get preset");

      dbg!(result);
   }
}