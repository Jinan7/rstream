use aws_sdk_mediaconvert::{Client, error::SdkError, operation::create_job::{CreateJobError, CreateJobOutput}, types::{AudioSelector, HlsGroupSettings, Input, JobSettings, Output, OutputGroup, OutputGroupSettings}};
use aws_sdk_s3::config::http::HttpResponse;

use crate::media_convert::create_job;


pub async fn create_hls_job(
    client: &Client,
    input_src: &str,
    destination: &str,
) -> Result<CreateJobOutput, SdkError<CreateJobError, HttpResponse>> {

    let audio_selector = AudioSelector::builder()
        .build();

    let input = Input::builder()
        .file_input(input_src)
        .audio_selectors("Audio Selector 1", audio_selector)
        .build();

    let output_1080 = Output::builder()
        .name_modifier("-1080p")
        .preset("System-Avc_16x9_1080p_29_97fps_8500kbps")
        .build();

    let output_720 = Output::builder()
        .name_modifier("-720p")
        .preset("System-Avc_16x9_720p_29_97fps_3500kbps")
        .build();

    let output_360 = Output::builder()
        .name_modifier("-360p")
        .preset("System-Avc_16x9_360p_29_97fps_600kbps")
        .build();

    let hls_group_settings = HlsGroupSettings::builder()
        .destination(destination)
        .segment_length(10)
        .min_segment_length(0)
        .build();

    let output_group_settings = OutputGroupSettings::builder()
        .r#type(aws_sdk_mediaconvert::types::OutputGroupType::HlsGroupSettings)
        .hls_group_settings(hls_group_settings)
        .build();

    let output_groups = OutputGroup::builder()
        .output_group_settings(output_group_settings)
        .outputs(output_1080)
        .outputs(output_720)
        .outputs(output_360)
        .build();

    let job_settings = JobSettings::builder()
        .inputs(input)
        .output_groups(output_groups)
        .build();

    let output = create_job(client, job_settings)
        .await?;

    Ok(output)
}

#[cfg(test)]
mod test {
    use aws_config::BehaviorVersion;
    use crate::media_convert::{create_hls_job};


   #[tokio::test]
   async fn create_hls_job_test() {

      let config = aws_config::load_defaults(BehaviorVersion::latest()).await;
      let client = aws_sdk_mediaconvert::Client::new(&config);

      let result = create_hls_job(
            &client,
             "s3://rstream-blob-storage/gran_prix.mp4",
            "s3://rstream-blob-storage/")
        .await
        .expect("failed to get preset");

      dbg!(result);
   }
}