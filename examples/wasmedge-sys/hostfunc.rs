//! An example help you using host function for WasmEdge
//!
//! In this example, the `real_add` is a function that run on host, and the WasmEdge VM step up in
//! main function, and the `real_add` registry as an `add` function in an `extern_module`, then
//! the main function call `call_add`, which do nothing just passing the extern reference and the
//! parameters of add function to the `real_add` function.
//!
//! A host function receives the host data of its import module, the calling module instance, the
//! calling frame, and the arguments as `Vec<WasmValue>`, and returns the results or a `CoreError`.
//! `Function::create_sync_func` turns it into a function of the given `FuncType`.
//!
//! To run this example, use the following command:
//!
//! ```bash
//! cargo run --example hostfunc
//! ```

use wasmedge_sys::{
    AsInstance, CallingFrame, Config, Executor, FuncType, Function, ImportModule, Instance, Loader,
    Store, Validator, WasmValue,
};
use wasmedge_types::{
    error::{CoreError, CoreExecutionError},
    wat2wasm, ValType,
};

fn real_add(
    _data: &mut (),
    _inst: &mut Instance,
    _frame: &mut CallingFrame,
    input: Vec<WasmValue>,
) -> Result<Vec<WasmValue>, CoreError> {
    println!("Rust: Entering Rust function real_add");

    if input.len() != 3 {
        return Err(CoreError::Execution(CoreExecutionError::FuncSigMismatch));
    }

    let a = if input[1].ty() == ValType::I32 {
        input[1].to_i32()
    } else {
        return Err(CoreError::Execution(CoreExecutionError::FuncSigMismatch));
    };

    let b = if input[2].ty() == ValType::I32 {
        input[2].to_i32()
    } else {
        return Err(CoreError::Execution(CoreExecutionError::FuncSigMismatch));
    };

    let c = a + b;
    println!("Rust: calcuating in real_add c: {c:?}");

    println!("Rust: Leaving Rust function real_add");
    Ok(vec![WasmValue::from_i32(c)])
}

#[cfg_attr(test, test)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let func_ty = FuncType::new(
        vec![ValType::ExternRef, ValType::I32, ValType::I32],
        vec![ValType::I32],
    );

    // create an import module
    let mut import = ImportModule::<()>::create("extern_module", Box::new(()))?;
    let host_func =
        unsafe { Function::create_sync_func(&func_ty, real_add, import.get_host_data_mut(), 0)? };
    import.add_func("add", host_func)?;

    // create a config
    let config = Config::create()?;

    // create an executor
    let mut executor = Executor::create(Some(&config), None)?;

    // create a store
    let mut store = Store::create()?;

    // register the import module
    executor.register_import_module(&mut store, &import)?;

    // load wasm module from binary
    let wasm_bytes = wat2wasm(
        br#"
        (module
            (type (;0;) (func (param externref i32 i32) (result i32)))
            (import "extern_module" "add" (func (;0;) (type 0)))
            (func (;1;) (type 0) (param externref i32 i32) (result i32)
              local.get 0
              local.get 1
              local.get 2
              call 0)
            (memory (;0;) 1)
            (export "call_add" (func 1))
            (export "memory" (memory 0)))
    "#,
    )?;
    let module = Loader::create(Some(&config))?.from_bytes(wasm_bytes)?;
    Validator::create(Some(&config))?.validate(&module)?;

    let mut active_instance = executor.register_active_module(&mut store, &module)?;
    let mut call_add = active_instance.get_func_mut("call_add")?;

    let mut add = real_add;
    let add_ref = WasmValue::from_extern_ref(&mut add);
    let returns = executor.call_func(
        &mut call_add,
        [
            add_ref,
            WasmValue::from_i32(1234),
            WasmValue::from_i32(5678),
        ],
    )?;
    let ret = returns[0].to_i32();
    assert_eq!(ret, 1234 + 5678);
    println!("result from call_add: {ret}");

    Ok(())
}
