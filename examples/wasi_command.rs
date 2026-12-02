//! Pass arguments, an environment variable, and a directory to a WASI command.

use std::{collections::HashMap, env};
use wasmedge_sdk::{wasi::WasiModule, Module, Store, Vm};

fn main() -> anyhow::Result<()> {
    let wasm = env::args_os()
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("usage: wasi_command <guest.wasm>"))?;
    let mut wasi = WasiModule::create(
        Some(vec!["guest", "README.md"]),
        Some(vec!["EXAMPLE_GREETING=hello"]),
        Some(vec![".:examples"]),
    )?;
    let imports = HashMap::from([(wasi.name().to_owned(), wasi.as_mut())]);
    let mut vm = Vm::new(Store::new(None, imports)?);
    vm.register_module(None, Module::from_file(None, wasm)?)?;
    vm.run_func(None, "_start", [])?;
    anyhow::ensure!(
        wasi.exit_code() == 0,
        "guest exited with status {}",
        wasi.exit_code()
    );
    Ok(())
}
