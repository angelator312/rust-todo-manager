use minio::s3::MinioClient;
use minio::s3::builders::ObjectContent;
use minio::s3::creds::StaticProvider;
use minio::s3::http::BaseUrl;
use minio::s3::response::BucketExistsResponse;
use minio::s3::types::{ObjectKey, S3Api};

use crate::config::OneBucket;
// #[tokio::main]
async fn get_file(
    bucket:OneBucket,
    filename: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let base_url = bucket.base_url.parse::<BaseUrl>().unwrap();
    let static_provider = StaticProvider::new(&bucket.access_key, &bucket.security_key, None);
    let client = MinioClient::new(base_url, Some(static_provider), None, Some(true)).unwrap();

    let get_object = client
        .get_object(bucket.bucket_name.as_str(), ObjectKey::new(filename)?)?
        .build()
        .send()
        .await?;
    let bytes = get_object.into_bytes().await?;
    Ok(String::from_utf8(bytes.to_vec())?)
}

async fn set_file(
    bucket: OneBucket,
    filename: &str,
    file_content: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let base_url = bucket.base_url.parse::<BaseUrl>().unwrap();
    let static_provider = StaticProvider::new(&bucket.access_key, &bucket.security_key, None);
    let client = MinioClient::new(base_url, Some(static_provider), None, Some(true)).unwrap();
    let content = ObjectContent::from(file_content.into_bytes());

    client
        .put_object_content(bucket.bucket_name.as_str(), ObjectKey::new(filename)?, content)?
        .build()
        .send()
        .await?;
    Ok(())
}
