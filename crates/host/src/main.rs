mod capability;
mod host_state;
mod policy;
mod runner;

use anyhow::Result;

fn main() -> Result<()> {
    runner::run()
}
