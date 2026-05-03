use wasmtime::Engine;
use wasmtime::component::Component;
use wasmtime::component::types::ComponentItem;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    FsRead,
    FsWrite,
}

impl Capability {
    pub fn from_import(name: &str, item: &ComponentItem) -> Option<Self> {
        match (name, item) {
            ("patchouli:capabilities/fs-read", ComponentItem::ComponentInstance(_)) => {
                Some(Self::FsRead)
            }
            ("patchouli:capabilities/fs-write", ComponentItem::ComponentInstance(_)) => {
                Some(Self::FsWrite)
            }
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::FsRead => "fs/read",
            Self::FsWrite => "fs/write",
        }
    }
}

#[derive(Debug)]
pub struct ModuleImports {
    capabilities: Vec<Capability>,
    unknown: Vec<String>,
}

impl ModuleImports {
    pub fn capabilities(&self) -> &[Capability] {
        &self.capabilities
    }

    pub fn unknown(&self) -> &[String] {
        &self.unknown
    }
}

pub fn inspect_imports(engine: &Engine, component: &Component) -> ModuleImports {
    let mut capabilities = Vec::new();
    let mut unknown = Vec::new();

    for (name, item) in component.component_type().imports(engine) {
        if let Some(capability) = Capability::from_import(name, &item) {
            capabilities.push(capability);
        } else {
            unknown.push(name.to_string());
        }
    }

    ModuleImports {
        capabilities,
        unknown,
    }
}

pub fn format_capabilities(capabilities: &[Capability]) -> String {
    let names = capabilities
        .iter()
        .map(Capability::name)
        .collect::<Vec<_>>();

    if names.is_empty() {
        "none".to_string()
    } else {
        names.join(", ")
    }
}
