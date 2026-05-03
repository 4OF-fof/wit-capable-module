use anyhow::Result;

use crate::capability::{Capability, ModuleImports};

const ALLOWED_CAPABILITIES: &[Capability] = &[Capability::FsRead, Capability::FsWrite];

pub fn ensure_allowed(imports: &ModuleImports) -> Result<()> {
    if !imports.unknown().is_empty() {
        anyhow::bail!(
            "module requested unsupported imports: {}",
            imports.unknown().join(", ")
        );
    }

    let denied = imports
        .capabilities()
        .iter()
        .copied()
        .filter(|capability| !ALLOWED_CAPABILITIES.contains(capability))
        .collect::<Vec<_>>();

    if denied.is_empty() {
        return Ok(());
    }

    anyhow::bail!(
        "module requested denied capabilities: {}",
        denied
            .iter()
            .map(Capability::name)
            .collect::<Vec<_>>()
            .join(", ")
    );
}
