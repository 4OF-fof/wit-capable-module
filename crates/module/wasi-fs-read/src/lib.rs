use std::fs;

wit_bindgen::generate!({
    path: "wit",
    world: "plugin",
});

struct Module;

impl Guest for Module {
    fn run(input: String) -> Result<String, String> {
        fs::read_to_string(input).map_err(|error| error.to_string())
    }
}

export!(Module);
