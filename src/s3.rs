use minio::s3::MinioClient;
use minio::s3::builders::ObjectContent;
use minio::s3::creds::StaticProvider;
use minio::s3::http::BaseUrl;
// use minio::s3::response::BucketExistsResponse;
use minio::s3::types::{ObjectKey, S3Api};

use crate::config::{Config, OneBucket};
use crate::notifications;
pub(crate) async fn get_file(
    bucket: &OneBucket,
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

pub(crate) async fn set_file(
    bucket: &OneBucket,
    filename: &str,
    file_content: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let base_url = bucket.base_url.parse::<BaseUrl>().unwrap();
    let static_provider = StaticProvider::new(&bucket.access_key, &bucket.security_key, None);
    let client = MinioClient::new(base_url, Some(static_provider), None, Some(true)).unwrap();
    let content = ObjectContent::from(file_content.into_bytes());

    client
        .put_object_content(
            bucket.bucket_name.as_str(),
            ObjectKey::new(filename)?,
            content,
        )?
        .build()
        .send()
        .await?;
    Ok(())
}

// gets file, it didnt check is there ' :// '
pub(crate) async fn get_file_from_bucket(config: &Config, str: String) -> Result<String, String> {
    let start = str.find("://").unwrap();
    if let Some(buck) = config.get_bucket(&str[0..=(start - 1)]) {
        let a = get_file(buck, &str[(start + 3)..]).await.map_err(|e| {
            let _ = notifications::warning("Bucket error", &format!("{}", e.to_string()));
            e
        });
        if let Ok(s) = a {
            let out = s;
            Ok(out)
        } else {
            Err(("Some problem with bucket loading".to_string()).into())
        }
    } else {
        Err("No Bucket with that name in config ".to_owned() + &str[0..=(start - 1)])
    }
}

// sets file, it didnt check is there ' :// '
pub(crate) async fn set_file_from_bucket(
    config: &Config,
    str: String,
    contents: String,
) -> Result<(), String> {
    let start = str.find("://").unwrap();
    if let Some(buck) = config.get_bucket(&str[0..=(start - 1)]) {
        let a = set_file(buck, &str[(start + 3)..], contents)
            .await
            .map_err(|e| {
                let _ = notifications::warning("Bucket error", &format!("{}", e.to_string()));
                e
            });
        if let Ok(s) = a {
            Ok(s)
        } else {
            Err(("Some problem with bucket loading".to_string()).into())
        }
    } else {
        Err("No Bucket with that name in config! ".to_owned() + &str[0..=(start - 1)])
    }
}
