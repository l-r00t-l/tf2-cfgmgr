use std::path::Path;
use std::fs;

pub fn is_symlink_dir(path: &Path) -> bool {
    let metadata_result = fs::symlink_metadata(path);
    match metadata_result {
        Ok(metadata) => metadata.file_type().is_symlink(), // NOTE: Should also check if its a
        // symlinked dir
        Err(err) => { panic!("Failed to read metadata of '{}': {err}", path.display()); }
    }
}
