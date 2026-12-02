//! Compile a WebAssembly module ahead of time and invoke its native artifact.

use std::collections::HashMap;
use wasmedge_sdk::{
    config::{CompilerConfigOptions, ConfigBuilder},
    params,
    vm::SyncInst,
    wat2wasm, Compiler, CompilerOutputFormat, Module, Store, Vm, WasmVal,
};

fn main() -> anyhow::Result<()> {
    let config = ConfigBuilder::default()
        .with_compiler_config(CompilerConfigOptions::new().out_format(CompilerOutputFormat::Native))
        .build()?;
    let compiler = Compiler::new(Some(&config))?;
    let wasm = wat2wasm(include_bytes!("wasmedge-sys/data/fibonacci.wat"))?;
    let directory = tempfile::tempdir()?;
    let artifact = compiler.compile_from_bytes(wasm, "fibonacci", directory.path())?;

    let module = Module::from_file(Some(&config), &artifact)?;
    let store = Store::<dyn SyncInst>::new(Some(&config), HashMap::new())?;
    let mut vm = Vm::new(store);
    vm.register_module(None, module)?;
    let result = vm.run_func(None, "fib", params!(5))?[0].to_i32();
    assert_eq!(result, 8);
    println!("fib(5) = {result}");
    Ok(())
}
