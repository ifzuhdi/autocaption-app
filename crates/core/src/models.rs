//! Checks the models folder of an installed copy against the list written when it was packaged.
use crate::error::{AppError, ErrorKind, Result};
use std::collections::BTreeMap;
use std::path::Path;

fn refused(message: &str) -> AppError {
    AppError::new(ErrorKind::ToolMissing, message, "Run the Autocaption installer again with its models folder beside it.")
}

pub fn check(folder: &Path) -> Result<()> {
    if !folder.is_dir() {
        return Err(refused("The speech models are missing."));
    }
    let list: BTreeMap<String, u64> = std::fs::read(folder.join("manifest.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .ok_or_else(|| refused("The models folder is incomplete."))?;
    for (file, size) in list {
        match std::fs::metadata(folder.join(&file)) {
            Err(_) => return Err(refused("The models folder is incomplete.")),
            Ok(found) if found.len() != size => return Err(refused("A file in the models folder is damaged.")),
            Ok(_) => {}
        }
    }
    Ok(())
}
