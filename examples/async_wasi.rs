//! Run a WASI Preview 1 command on an async VM.

#[cfg(target_os = "linux")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::collections::HashMap;
    use wasmedge_sdk::{
        r#async::{
            vm::Vm,
            wasi::{
                async_wasi::{snapshots::env::vfs::virtual_sys::DiskFileSys, WasiCtx},
                AsyncWasiModule,
            },
        },
        Module, Store,
    };

    let wasm = std::env::args_os()
        .nth(1)
        .ok_or("usage: async_wasi <guest.wasm>")?;
    let mut context = WasiCtx::new();
    context.push_args(vec!["guest".to_owned(), "README.md".to_owned()]);
    context.push_env("EXAMPLE_GREETING=hello".to_owned());
    context.mount_file_sys(".", Box::new(DiskFileSys::new("examples".into())?));

    let mut wasi = AsyncWasiModule::create_from_wasi_context(context)?;
    let instances = HashMap::from([(wasi.name().to_owned(), wasi.as_mut())]);
    let mut vm = Vm::new(Store::new(None, instances)?);
    vm.register_module(None, Module::from_file(None, wasm)?)?;
    vm.run_func(None, "_start", []).await?;
    if wasi.exit_code() != 0 {
        return Err(format!("guest exited with status {}", wasi.exit_code()).into());
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This example requires Linux for async WasmEdge support.");
    std::process::exit(1);
}
