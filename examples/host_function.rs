//! Let a guest call a Rust function that maintains a running total.

use std::collections::HashMap;
use wasmedge_sdk::{
    error::{CoreError, CoreExecutionError},
    params, wat2wasm, CallingFrame, ImportObjectBuilder, Instance, Module, Store, Vm, WasmVal,
    WasmValue,
};

fn add_to_total(
    total: &mut i32,
    _instance: &mut Instance,
    _frame: &mut CallingFrame,
    args: Vec<WasmValue>,
) -> Result<Vec<WasmValue>, CoreError> {
    let [amount] = args.as_slice() else {
        return Err(CoreError::Execution(CoreExecutionError::FuncSigMismatch));
    };
    *total = total.wrapping_add(amount.to_i32());
    Ok(vec![WasmValue::from_i32(*total)])
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut builder = ImportObjectBuilder::new("counter", 0i32)?;
    builder.with_func::<i32, i32>("add", add_to_total)?;
    let mut counter = builder.build();
    let instances = HashMap::from([("counter".to_owned(), &mut counter)]);
    let mut vm = Vm::new(Store::new(None, instances)?);

    let guest = wat2wasm(
        br#"(module
            (import "counter" "add" (func $add (param i32) (result i32)))
            (func (export "record") (param $amount i32) (result i32)
                (call $add (local.get $amount))))"#,
    )?;
    vm.register_module(None, Module::from_bytes(None, guest)?)?;

    for (amount, expected) in [(3, 3), (5, 8)] {
        let result = vm.run_func(None, "record", params!(amount))?;
        let total = result[0].to_i32();
        assert_eq!(total, expected);
        println!("Recorded {amount}, total is {total}");
    }
    Ok(())
}
