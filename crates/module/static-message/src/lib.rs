#![no_std]

extern crate alloc;

use alloc::string::String;

wit_bindgen::generate!({
    path: "wit",
    world: "plugin",
});

struct Module;

impl Guest for Module {
    fn run(_input: String) -> Result<String, String> {
        Ok(String::from("static module says hello"))
    }
}

export!(Module);
