use std::{
    fs,
    io::{self, Write},
    path::{self, Path, PathBuf},
};

use crate::error;
use uuid::Uuid;

#[derive(strum::Display)]
pub enum MediaType {
    Image,
    Audio,
}

pub fn init() -> PathBuf {
    let root = PathBuf::from(std::env::var("STORAGE_ROOT").expect("STORAGE_ROOT must be set"));

    fs::create_dir_all(&root).expect("Failed to create STORAGE_ROOT");
    let storage = fs::canonicalize(&root).expect("Failed to canonicalize STORAGE_ROOT");

    fs::create_dir_all(std::path::PathBuf::from(format!(
        "{}/image",
        storage.display()
    )))
    .expect("Could not create images directory in STORAGE_ROOT");

    fs::create_dir_all(std::path::PathBuf::from(format!(
        "{}/audio",
        storage.display()
    )))
    .expect("Could not create audio directory in STORAGE_ROOT");

    storage
}

pub fn write<S: std::string::ToString>(
    media: MediaType,
    storage: &Path,
    course: i64,
    item: i64,
    content: Vec<u8>,
    ext: S,
) -> Result<String, error::Code> {
    let id = Uuid::now_v7();

    let key = format!(
        "{}/{course}/{item}/{id}.{}",
        media.to_string().to_lowercase(),
        ext.to_string()
    );
    let path = storage.join(Path::new(&key));
    let Some(img_parent) = path.parent() else {
        return Err(error::Code::IO);
    };

    fs::create_dir_all(img_parent)?;

    let tmp_path = img_parent.join(format!(".tmp-{}", Uuid::now_v7()));

    let file = fs::File::create(&tmp_path)?;

    let mut writer = io::BufWriter::new(file);
    writer.write_all(&content)?;
    writer.flush()?;
    writer.get_ref().sync_all()?;
    drop(writer);

    fs::rename(&tmp_path, path)?;

    Ok(key)
}

pub fn read(storage: &Path, key: String) -> Result<Vec<u8>, error::Code> {
    let path = storage.join(Path::new(&key));

    let file = fs::File::open(path);

    let reader = io::BufReader::new(file);
}
