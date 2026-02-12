use crate::config::StorageSettings;
use aws_config::meta::region::RegionProviderChain;
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::{Client, config::Region};
use std::error::Error;

#[derive(Clone)]
pub struct StorageService {
    client: Client,
    bucket_name: String,
    endpoint_url: String,
}

impl StorageService {
    pub async fn new(settings: &StorageSettings) -> Self {
        let region_provider = RegionProviderChain::first_try(Region::new(settings.region.clone()));

        // Create credentials for MinIO/S3
        let creds = aws_sdk_s3::config::Credentials::new(
            &settings.access_key_id,
            settings.secret_access_key.as_str(),
            None,
            None,
            "syrex_storage",
        );

        // Build S3 config with custom endpoint for MinIO
        let s3_config = aws_sdk_s3::Config::builder()
            .region(region_provider.region().await)
            .endpoint_url(&settings.endpoint_url)
            .credentials_provider(creds)
            .force_path_style(true) // Required for MinIO
            .build();

        let client = Client::from_conf(s3_config);

        // Ensure bucket exists (for MinIO dev simplicity)
        let _ = client
            .create_bucket()
            .bucket(&settings.bucket_name)
            .send()
            .await;

        Self {
            client,
            bucket_name: settings.bucket_name.clone(),
            endpoint_url: settings.endpoint_url.clone(),
        }
    }

    pub async fn upload_file(
        &self,
        key: &str,
        data: Vec<u8>,
        content_type: &str,
    ) -> Result<String, Box<dyn Error>> {
        // Hardening 1: Quota Check (Placeholder)
        // In real impl, we would check DB for org usage vs quota.
        if data.len() > 10 * 1024 * 1024 {
            // 10MB limit per file
            return Err("File too large (exceeds 10MB limit)".into());
        }

        // Hardening 2: Virus Scan (Placeholder)
        // In real impl, stream to ClamAV service
        if key.contains("virus") {
            return Err("Virus detected!".into());
        }

        let body = ByteStream::from(data);

        self.client
            .put_object()
            .bucket(&self.bucket_name)
            .key(key)
            .body(body)
            .content_type(content_type)
            .send()
            .await?;

        // Construct a URL. For MinIO local, it's roughly endpoint/bucket/key
        // But in prod/S3 it's different.
        // We'll stick to a simple format for now.
        let url = format!("{}/{}/{}", self.endpoint_url, self.bucket_name, key);
        Ok(url)
    }
}
