//! Grow an exported memory and exchange a value between Rust and WebAssembly.

use std::collections::HashMap;
use wasmedge_sdk::{params, vm::SyncInst, wat2wasm, AsInstance, Module, Store, Vm, WasmVal};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut vm = Vm::new(Store::new(
        None,
        HashMap::<String, &mut dyn SyncInst>::new(),
    )?);
    let guest = wat2wasm(
        br#"(module
            (memory (export "memory") 1 2)
            (func (export "increment") (param $address i32)
                (i32.store (local.get $address)
                    (i32.add (i32.load (local.get $address)) (i32.const 1)))))"#,
    )?;
    vm.register_module(None, Module::from_bytes(None, guest)?)?;

    // The second page starts 64 KiB from the beginning of memory.
    let address = 65_536u32;
    {
        let instance = vm.active_module_mut().ok_or("missing active module")?;
        let mut memory = instance.get_memory_mut("memory")?;
        assert_eq!(memory.size(), 1);
        memory.grow(1)?;
        memory.set_data(41i32.to_le_bytes(), address)?;
    }
    vm.run_func(None, "increment", params!(address as i32))?;

    let instance = vm.active_module().ok_or("missing active module")?;
    let memory = instance.get_memory_ref("memory")?;
    let bytes = memory.get_data(address, 4)?;
    let value = i32::from_le_bytes(bytes.as_slice().try_into()?);
    assert_eq!(value, 42);
    println!("Value at byte offset {address} after the guest incremented it: {value}");
    Ok(())
}
