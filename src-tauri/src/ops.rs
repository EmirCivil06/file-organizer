//! API functions exposed to frontend (Tauri commands).

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

/// Moves a file or folder from `source` to `destination`.
///
/// `destination` is the full new path of the item (not the folder to move it into).
/// Missing parent folders of `destination` are created.
///
/// - Refuses to overwrite: fails if `destination` already exists.
/// - Refuses to move a folder into itself or one of its subfolders.
/// - Uses a plain rename when possible.
#[tauri::command]
pub fn move_path(source: String, destination: String) -> Result<(), String> {
    move_item(Path::new(&source), Path::new(&destination)).map_err(|e| {
        format!(
            "Could not move '{}' to '{}': {}",
            source, destination, e
        )
    })
}

/// The helper function for `ops::move_path`.
pub fn move_item(source: &Path, destination: &Path) -> io::Result<()> {
    // symlink_metadata so a dangling symlink still counts as existing.
    let meta = fs::symlink_metadata(source)?;

    // Checks if the destination already has an item
    if fs::symlink_metadata(destination).is_ok() {
        return Err(io::Error::new(
            ErrorKind::AlreadyExists,
            "destination already exists",
        ));
    }
    
    // Creates the parent folders in the path if the target doesn't have it 
    if let Some(parent) = destination.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    
    // Safeguard for trying to move parent folder inside itself
    if meta.is_dir() {
        let src = fs::canonicalize(source)?;
        // Destination doesn't exist yet, so resolve its parent instead.
        if let (Some(parent), Some(name)) = (destination.parent(), destination.file_name()) {
            let dst = fs::canonicalize(if parent.as_os_str().is_empty() {
                Path::new(".")
            } else {
                parent
            })?
            .join(name);
            if dst.starts_with(&src) {
                return Err(io::Error::new(
                    ErrorKind::InvalidInput,
                    "cannot move a folder into itself",
                ));
            }
        }
    }
    
    // Uses OS renaming call if needed to rename the file
    match fs::rename(source, destination) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::CrossesDevices => { // CrossesDevices: source and destination are in different drives
            if let Err(e) = copy_recursive(source, destination) {
                // Don't leave a half-copied destination behind
                let _ = remove_any(destination);
                return Err(e);
            }
            remove_any(source)
        }
        Err(e) => Err(e),
    }
}

/// Helper function for copying.
fn copy_recursive(source: &Path, destination: &Path) -> io::Result<()> {
    let file_type = fs::symlink_metadata(source)?.file_type();

    if file_type.is_symlink() {
        Err(io::Error::new(
            ErrorKind::Unsupported,
            format!("symbolic links can't be moved across drives: {}", source.display()),
        ))
    } else if file_type.is_dir() { // Copies all children recursively
        fs::create_dir(destination)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            copy_recursive(&entry.path(), &destination.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        fs::copy(source, destination).map(|_| ())
    }
}

/// Helper function to delete the unnecessary copy of a file.
fn remove_any(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}