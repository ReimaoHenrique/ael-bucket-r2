use std::sync::OnceLock;
use std::time::Duration;

use aws_config::BehaviorVersion;
use aws_sdk_s3::config::{Credentials, Region};
use aws_sdk_s3::presigning::PresigningConfig;
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::Client;
use bytes::Bytes;
use serde::Serialize;

pub struct AppError(pub Box<dyn std::error::Error + Send + Sync>);

impl<E: std::error::Error + Send + Sync + 'static> From<E> for AppError {
    fn from(e: E) -> Self {
        AppError(Box::new(e))
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::fmt::Debug for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

static CLIENT: OnceLock<Client> = OnceLock::new();
static BUCKET: OnceLock<String> = OnceLock::new();

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("Faltam variaveis de ambiente R2_* ({name})"))
}

pub fn client() -> &'static Client {
    CLIENT.get_or_init(build_client)
}

pub fn bucket() -> &'static str {
    let _ = client();
    BUCKET.get().map(|s| s.as_str()).unwrap_or("")
}

fn build_client() -> Client {
    let account_id = env("R2_ACCOUNT_ID");
    let access_key = env("R2_ACCESS_KEY_ID");
    let secret_key = env("R2_SECRET_ACCESS_KEY");
    let bucket = env("R2_BUCKET");
    BUCKET.set(bucket.clone()).ok();

    let creds = Credentials::new(access_key, secret_key, None, None, "r2");
    let conf = aws_sdk_s3::Config::builder()
        .endpoint_url(format!("https://{account_id}.r2.cloudflarestorage.com"))
        .region(Region::new("auto"))
        .credentials_provider(creds)
        .force_path_style(true)
        .behavior_version(BehaviorVersion::latest())
        .build();
    Client::from_conf(conf)
}

#[derive(Serialize)]
pub struct FileInfo {
    pub key: String,
    pub size: Option<i64>,
    pub modified: Option<String>,
}

#[derive(Serialize)]
pub struct ListOutput {
    pub files: Vec<FileInfo>,
    pub folders: Vec<String>,
}

pub async fn list_files(prefix: Option<&str>) -> Result<ListOutput, AppError> {
    let c = client();

    let req = if let Some(prefix) = prefix.filter(|p| !p.is_empty()) {
        c.list_objects_v2()
            .bucket(bucket())
            .prefix(prefix)
            .delimiter("/")
    } else {
        c.list_objects_v2()
            .bucket(bucket())
            .delimiter("/")
    };

    let resp = req.send().await?;

    let files = resp
        .contents()
        .iter()
        .map(|o| FileInfo {
            key: o.key().unwrap_or_default().to_string(),
            size: o.size(),
            modified: o.last_modified().map(|d| d.to_string()),
        })
        .collect();

    let folders = resp
        .common_prefixes()
        .iter()
        .map(|p| p.prefix().unwrap_or_default().to_string())
        .collect();

    Ok(ListOutput { files, folders })
}

pub async fn presign_put(key: &str, content_type: &str) -> Result<String, AppError> {
    let c = client();
    let presigned = c
        .put_object()
        .bucket(bucket())
        .key(key)
        .content_type(content_type)
        .presigned(PresigningConfig::expires_in(Duration::from_secs(600))?)
        .await?;
    Ok(presigned.uri().to_string())
}

pub async fn upload(key: &str, content_type: &str, data: Vec<u8>) -> Result<(), AppError> {
    let c = client();
    c.put_object()
        .bucket(bucket())
        .key(key)
        .content_type(content_type)
        .body(ByteStream::from(data))
        .send()
        .await?;
    Ok(())
}

pub struct Object {
    pub bytes: Bytes,
    pub content_type: Option<String>,
    pub content_length: Option<i64>,
}

pub async fn download(key: &str) -> Result<Object, AppError> {
    let c = client();
    let resp = c.get_object().bucket(bucket()).key(key).send().await?;
    let content_type = resp.content_type().map(|s| s.to_string());
    let content_length = resp.content_length();
    let bytes = resp.body.collect().await?.into_bytes();
    Ok(Object {
        bytes,
        content_type,
        content_length,
    })
}

pub async fn delete(key: &str) -> Result<(), AppError> {
    let c = client();
    c.delete_object().bucket(bucket()).key(key).send().await?;
    Ok(())
}
