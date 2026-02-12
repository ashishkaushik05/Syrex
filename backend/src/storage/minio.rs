use aws_config::BehaviorVersion;
use aws_sdk_s3::{
    Client,
    config::{Credentials, Region},
    presigning::PresigningConfig,
};
use std::time::Duration;

#[derive(Clone)]
pub struct MinioClient {
    client: Client,
    bucket: String,
}

impl MinioClient {
    pub async fn new(
        endpoint: String,
        access_key: String,
        secret_key: String,
        bucket: String,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let credentials = Credentials::new(access_key, secret_key, None, None, "minio-provider");

        let config = aws_config::defaults(BehaviorVersion::latest())
            .region(Region::new("us-east-1"))
            .credentials_provider(credentials)
            .endpoint_url(endpoint)
            .load()
            .await;

        let s3_config = aws_sdk_s3::config::Builder::from(&config)
            .force_path_style(true)
            .build();

        let client = Client::from_conf(s3_config);

        Ok(Self { client, bucket })
    }

    /// Generate presigned upload URL
    pub async fn generate_presigned_upload(
        &self,
        key: &str,
        _mime_type: &str,
        _size: i64,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let presigning_config = PresigningConfig::builder()
            .expires_in(Duration::from_secs(3600)) // 1 hour
            .build()?;

        let presigned_request = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .presigned(presigning_config)
            .await?;

        Ok(presigned_request.uri().to_string())
    }

    /// Generate presigned download URL
    pub async fn generate_presigned_download(
        &self,
        key: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let presigning_config = PresigningConfig::builder()
            .expires_in(Duration::from_secs(3600)) // 1 hour
            .build()?;

        let presigned_request = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(key)
            .presigned(presigning_config)
            .await?;

        Ok(presigned_request.uri().to_string())
    }

    /// Delete object from MinIO
    pub async fn delete_object(&self, key: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.client
            .delete_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await?;

        Ok(())
    }
    pub async fn health_check(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.client.list_buckets().send().await?;
        Ok(())
    }
}
