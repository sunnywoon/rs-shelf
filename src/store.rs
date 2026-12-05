use std::{
    env,
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf},
};

use crate::{error::Error, model::Shelf};

pub struct Store {
    path: PathBuf,
    _lock: File,
}

impl Store {
    pub fn open_default() -> Result<Self, Error> {
        let absolute_path = |name| {
            env::var_os(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
        };
        let directory = absolute_path("XDG_DATA_HOME")
            .or_else(|| absolute_path("HOME").map(|home| home.join(".local/share")))
            .ok_or(Error::MissingDataDirectory)?;
        Self::open(&directory.join("rs-shelf"))
    }

    pub fn open(directory: &Path) -> Result<Self, Error> {
        fs::create_dir_all(directory).map_err(|source| io_error("创建目录", directory, source))?;
        let lock_path = directory.join("shelf.lock");
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|source| io_error("打开锁文件", &lock_path, source))?;
        lock.lock()
            .map_err(|source| io_error("锁定", &lock_path, source))?;

        // 让 Store 持有文件句柄，锁随句柄释放，覆盖整个读取、修改和保存过程。
        Ok(Self {
            path: directory.join("shelf.json"),
            _lock: lock,
        })
    }

    pub fn load(&self) -> Result<Shelf, Error> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(Shelf::default()),
            Err(source) => return Err(io_error("读取", &self.path, source)),
        };
        let corrupt = |reason| Error::Corrupt {
            path: self.path.clone(),
            reason,
        };
        let shelf: Shelf =
            serde_json::from_slice(&bytes).map_err(|source| corrupt(source.to_string()))?;
        if !shelf.has_valid_ids() {
            return Err(corrupt("条目 ID 或计数器无效".into()));
        }
        Ok(shelf)
    }

    pub fn save(&self, shelf: &Shelf) -> Result<(), Error> {
        let bytes = serde_json::to_vec_pretty(shelf).map_err(Error::Serialize)?;
        let temporary = self.path.with_extension("json.tmp");
        fs::write(&temporary, bytes).map_err(|source| io_error("写入", &temporary, source))?;
        // 临时文件与目标在同一目录，写完后再替换，避免留下只写了一半的 JSON。
        fs::rename(&temporary, &self.path).map_err(|source| io_error("替换", &self.path, source))
    }
}

fn io_error(action: &'static str, path: &Path, source: io::Error) -> Error {
    Error::Io {
        action,
        path: path.to_owned(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_no_id_reuse() -> Result<(), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let id = {
            let store = Store::open(directory.path())?;
            let mut shelf = store.load()?;
            assert!(shelf.list(None, None).is_empty());
            let id = shelf
                .add(
                    "Rust".into(),
                    vec!["书".into()],
                    Some("https://example.org".into()),
                )?
                .id
                .clone();
            shelf.set_status(&id, crate::model::Status::Done)?;
            store.save(&shelf)?;
            id
        };
        let store = Store::open(directory.path())?;
        let mut shelf = store.load()?;
        let entry = shelf.remove(&id)?;
        assert_eq!(entry.title, "Rust");
        assert_eq!(entry.tags, ["书"]);
        assert_eq!(entry.url.as_deref(), Some("https://example.org"));
        assert_eq!(entry.status, crate::model::Status::Done);
        assert_ne!(shelf.add("借用".into(), vec![], None)?.id, id);
        Ok(())
    }

    #[test]
    fn rejects_corrupt_files() -> Result<(), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let store = Store::open(directory.path())?;
        for invalid in ["{", r#"{"next_id":0,"entries":[]}"#] {
            fs::write(&store.path, invalid)?;
            assert!(matches!(store.load(), Err(Error::Corrupt { .. })));
            assert_eq!(fs::read_to_string(&store.path)?, invalid);
        }
        Ok(())
    }
}
