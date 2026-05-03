#![no_std]

extern crate alloc;

use crate::patchouli::capabilities::{fs_read, fs_write};
use alloc::format;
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

impl Guest for Module {
    fn run(input: String) -> Result<String, String> {
        let source = fs_read::read_file(&input)?;
        let output_path = format!("{input}.copy");
        fs_write::write_file(&output_path, &source)?;

        Ok(format!("copied {input} to {output_path}"))
    }
}

export!(Module);
