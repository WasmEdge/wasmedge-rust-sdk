//! Register a provider module so another WebAssembly module can import its export.

use std::collections::HashMap;
use wasmedge_sdk::{params, vm::SyncInst, wat2wasm, Module, Store, Vm, WasmVal};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut vm = Vm::new(Store::new(
        None,
        HashMap::<String, &mut dyn SyncInst>::new(),
    )?);
    let provider = wat2wasm(
        br#"(module
            (func (export "double") (param $n i32) (result i32)
                (i32.mul (local.get $n) (i32.const 2))))"#,
    )?;
    vm.register_module(Some("math"), Module::from_bytes(None, provider)?)?;

    let consumer = wat2wasm(
        br#"(module
            (import "math" "double" (func $double (param i32) (result i32)))
            (func (export "quadruple") (param $n i32) (result i32)
                (call $double (call $double (local.get $n)))))"#,
    )?;
    vm.register_module(None, Module::from_bytes(None, consumer)?)?;

    let result = vm.run_func(None, "quadruple", params!(7))?;
    let value = result[0].to_i32();
    assert_eq!(value, 28);
    println!("quadruple(7) = {value}");
    Ok(())
}
