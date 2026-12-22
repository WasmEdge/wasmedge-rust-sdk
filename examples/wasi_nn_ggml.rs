//! Preload a GGUF model for a WASI-NN guest and generate a short continuation.

use std::collections::HashMap;
use wasmedge_sdk::{
    plugin::{ExecutionTarget, GraphEncoding, NNPreload, PluginManager},
    wasi::WasiModule,
    AsInstance, Module, Store, Vm,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [guest, model, prompt] = args.as_slice() else {
        return Err("usage: wasi_nn_ggml <guest.wasm> <model.gguf> <prompt>".into());
    };

    PluginManager::load(None)?;
    PluginManager::nn_preload(vec![NNPreload::new(
        "default",
        GraphEncoding::GGML,
        ExecutionTarget::CPU,
        model,
    )]);
    let mut nn = PluginManager::load_plugin_wasi_nn()?;
    let mut wasi = WasiModule::create(
        Some(vec![guest, "default", prompt]),
        // The plug-in warns at every token if the context is smaller than its batch, 2048 by default.
        Some(vec!["n_predict=8", "n_gpu_layers=0", "ctx_size=2048"]),
        None,
    )?;
    let imports = HashMap::from([
        (wasi.name().to_owned(), wasi.as_mut()),
        (nn.name().ok_or("WASI-NN instance needs a name")?, &mut nn),
    ]);
    let mut vm = Vm::new(Store::new(None, imports)?);
    vm.register_module(None, Module::from_file(None, guest)?)?;
    vm.run_func(None, "_start", [])?;
    if wasi.exit_code() != 0 {
        return Err(format!("guest exited with status {}", wasi.exit_code()).into());
    }
    Ok(())
}
