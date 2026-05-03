use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use wasmtime::component::{Component, Linker};
use wasmtime::{Config, Engine, Store};

use crate::capability::{format_capabilities, inspect_imports};
use crate::host_state::HostState;
use crate::policy::ensure_allowed;

const DEFAULT_MODULE_DIR: &str = "modules";
const DEFAULT_RUN_INPUT: &str = "hello.txt";

pub fn run() -> Result<()> {
    let engine = component_engine()?;
    let module_paths = module_paths()?;

    for module_path in module_paths {
        println!("module: {}", module_path.display());
        if let Err(error) = run_module(&engine, &module_path) {
            println!("Error: {error:#}");
        }
    }

    Ok(())
}

fn module_paths() -> Result<Vec<PathBuf>> {
    if let Some(path) = std::env::args_os().nth(1) {
        return Ok(vec![PathBuf::from(path)]);
    }

    let mut paths = fs::read_dir(DEFAULT_MODULE_DIR)
        .with_context(|| format!("failed to read module directory: {DEFAULT_MODULE_DIR}"))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<Vec<_>>>()?;

    paths.retain(|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(".component.wasm"))
    });
    paths.sort();

    Ok(paths)
}

fn run_module(engine: &Engine, module_path: &Path) -> Result<()> {
    let component = Component::from_file(engine, module_path)?;

    let imports = inspect_imports(engine, &component);
    println!(
        "module capabilities: {}",
        format_capabilities(imports.capabilities())
    );
    ensure_allowed(&imports)?;

    let linker = capability_linker(&engine)?;

    let mut store = Store::new(&engine, HostState::sample());
    let instance = linker.instantiate(&mut store, &component)?;
    let result = instance
        .get_typed_func::<(&str,), (Result<String, String>,)>(&mut store, "run")?
        .call(&mut store, (DEFAULT_RUN_INPUT,))?
        .0
        .map_err(anyhow::Error::msg)
        .context("module run failed")?;

    println!("{result}");
    Ok(())
}

fn component_engine() -> Result<Engine> {
    let mut config = Config::new();
    config.wasm_component_model(true);
    Ok(Engine::new(&config)?)
}

fn capability_linker(engine: &Engine) -> Result<Linker<HostState>> {
    let mut linker: Linker<HostState> = Linker::new(engine);

    linker
        .instance("patchouli:capabilities/fs-read")?
        .func_wrap("read-file", |mut store, (path,): (String,)| {
            Ok((store.data_mut().read_file(path),))
        })?;

    linker
        .instance("patchouli:capabilities/fs-write")?
        .func_wrap(
            "write-file",
            |mut store, (path, contents): (String, String)| {
                Ok((store.data_mut().write_file(path, contents),))
            },
        )?;

    Ok(linker)
}
