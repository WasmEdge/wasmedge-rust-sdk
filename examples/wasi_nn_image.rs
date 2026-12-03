//! Run a WASI-NN image classifier with a model and image in a preopened directory.

use std::{collections::HashMap, env};
use wasmedge_sdk::{plugin::PluginManager, vm::SyncInst, wasi::WasiModule, Module, Store, Vm};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [guest, assets, model, image] = args.as_slice() else {
        return Err(
            "usage: wasi_nn_image <guest.wasm> <assets-dir> <model-file> <image-file>".into(),
        );
    };

    PluginManager::load(None)?;
    let mut wasi_nn = PluginManager::load_plugin_wasi_nn()?;
    let preopen = format!(".:{assets}");
    let mut wasi = WasiModule::create(Some(vec![guest, model, image]), None, Some(vec![&preopen]))?;
    {
        let mut instances: HashMap<String, &mut dyn SyncInst> = HashMap::new();
        instances.insert(wasi.name().into(), wasi.as_mut());
        instances.insert("wasi_ephemeral_nn".into(), &mut wasi_nn);
        let mut vm = Vm::new(Store::new(None, instances)?);
        vm.register_module(None, Module::from_file(None, guest)?)?;
        vm.run_func(None, "_start", [])?;
    }
    let code = wasi.exit_code();
    if code != 0 {
        return Err(format!("classifier exited with status {code}").into());
    }
    Ok(())
}
