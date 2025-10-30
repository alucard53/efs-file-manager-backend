use axum::{extract::Path, routing::get, Json, Router};
use serde::Serialize;
use std::cmp;
use std::io::Result;
use std::time::UNIX_EPOCH;
use std::{fs, os::unix::fs::MetadataExt, str::FromStr};
use tower_http::cors::{AllowOrigin, CorsLayer};

#[derive(Serialize, PartialEq, Eq)]
enum FileType {
    DIRECTORY,
    FILE,
}

#[derive(Serialize)]
struct FileDTO {
    path: String,
    size: u64,
    #[serde(rename = "fileType")]
    file_type: FileType,
    #[serde(rename = "lastModified")]
    last_modified_on: u128,
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/{*key}", get(root))
        .layer(CorsLayer::new().allow_origin(AllowOrigin::any()));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

fn list_dir(cwd: String) -> Result<Vec<FileDTO>> {
    let dir = fs::read_dir(cwd)?;

    let mut files: Vec<FileDTO> = dir
        .map(|file| {
            let file = file.unwrap();
            let metadata = file.metadata().unwrap();
            FileDTO {
                path: format!(
                    "{}{}",
                    if metadata.is_dir() { "/" } else { "" },
                    file.file_name().into_string().unwrap()
                ),
                size: metadata.size(),
                file_type: if metadata.is_dir() {
                    FileType::DIRECTORY
                } else {
                    FileType::FILE
                },
                last_modified_on: metadata.modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_millis(),
            }
        })
        .collect();

    files.sort_by(|a, b| {
        if a.file_type == b.file_type {
            return a.path.cmp(&b.path);
        }

        match a.file_type {
            FileType::DIRECTORY => cmp::Ordering::Less,
            _ => cmp::Ordering::Greater
        }
    });

    Ok(files)
}

async fn root(Path(mut cwd): Path<String>) -> Json<Vec<FileDTO>> {
    cwd = String::from_str("/").unwrap() + &cwd;
    println!("cwd {cwd}");

    Json(list_dir(cwd).unwrap_or(vec![]))
}
