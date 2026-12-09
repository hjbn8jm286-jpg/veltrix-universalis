//! Host single-file durable replace helpers (std).

use crate::error::{Error, Result};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// tmp → sync_all → rename → parent sync. Not multi-file atomic.
pub fn write_durable(path: &Path, bytes: &[u8], budget: Option<usize>) -> Result<()> {
    if let Some(limit) = budget {
        if bytes.len() > limit {
            return Err(Error::DiskFull);
        }
    }
    let tmp = {
        let mut p = PathBuf::from(path);
        let mut os = p
            .file_name()
            .map(|s| s.to_os_string())
            .unwrap_or_default();
        os.push(".tmp");
        p.set_file_name(os);
        p
    };
    {
        let mut file = File::create(&tmp).map_err(|e| Error::Io(e.to_string()))?;
        file.write_all(bytes).map_err(|e| Error::Io(e.to_string()))?;
        file.sync_all().map_err(|e| Error::Io(e.to_string()))?;
    }
    if path.exists() {
        let bak = {
            let mut p = PathBuf::from(path);
            let mut os = p
                .file_name()
                .map(|s| s.to_os_string())
                .unwrap_or_default();
            os.push(".bak");
            p.set_file_name(os);
            p
        };
        let _ = fs::remove_file(&bak);
        fs::rename(path, &bak).map_err(|e| Error::Io(e.to_string()))?;
    }
    fs::rename(&tmp, path).map_err(|e| Error::Io(e.to_string()))?;
    sync_parent_dir(path)?;
    Ok(())
}

pub fn sync_parent_dir(path: &Path) -> Result<()> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    if parent.as_os_str().is_empty() {
        return Ok(());
    }
    let dir = File::open(parent).map_err(|e| Error::Io(e.to_string()))?;
    dir.sync_all().map_err(|e| Error::Io(e.to_string()))?;
    Ok(())
}
