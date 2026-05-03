use std::collections::HashMap;

pub struct HostState {
    files: HashMap<String, String>,
}

impl HostState {
    pub fn sample() -> Self {
        Self {
            files: HashMap::from([("hello.txt".to_string(), "hello from host".to_string())]),
        }
    }

    pub fn read_file(&mut self, path: String) -> Result<String, String> {
        self.files
            .get(&path)
            .cloned()
            .ok_or_else(|| format!("file not found: {path}"))
    }

    pub fn write_file(&mut self, path: String, contents: String) -> Result<(), String> {
        self.files.insert(path, contents);
        Ok(())
    }
}
