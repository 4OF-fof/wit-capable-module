#![no_std]

extern crate alloc;

use crate::patchouli::capabilities::{fs_read, fs_write};
use alloc::string::String;

wit_bindgen::generate!({
    path: "wit",
    world: "plugin",
    with: {
        "patchouli:capabilities/fs-read": generate,
        "patchouli:capabilities/fs-write": generate,
    },
});

struct Module;

const SOURCE_PATH: &str = "test/test.txt";
const DESTINATION_PATH: &str = "test/test-copy.txt";

impl Guest for Module {
    fn run(_input: String) -> Result<String, String> {
        let source = fs_read::read_file(SOURCE_PATH)?;
        fs_write::write_file(DESTINATION_PATH, &source)?;

        Ok(String::from("copied test/test.txt to test/test-copy.txt"))
    }
}

export!(Module);
