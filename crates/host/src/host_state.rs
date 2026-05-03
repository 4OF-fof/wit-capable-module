use std::fs;
use std::path::Path;

pub struct HostState;

impl HostState {
    pub fn sample() -> Self {
        Self
    }

    pub fn read_file(&mut self, path: String) -> Result<String, String> {
        fs::read_to_string(&path).map_err(|error| format!("failed to read {path}: {error}"))
    }

    pub fn write_file(&mut self, path: String, contents: String) -> Result<(), String> {
        if let Some(parent) = Path::new(&path).parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
        }

        fs::write(&path, contents).map_err(|error| format!("failed to write {path}: {error}"))
    }
}
