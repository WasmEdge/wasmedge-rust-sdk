//! This example demonstrates that the function in interpreter mode calls the functions in AOT mode, and vice versa.
//!
//! To run this example, use the following command:
//!
//! ```bash
//! cargo run --features aot --example func_call_across_different_modes
//! ```

use wasmedge_sys::{
    AsInstance, CallingFrame, Compiler, Config, Executor, FuncType, Function, ImportModule,
    Instance, Loader, Store, Validator, WasmValue,
};
use wasmedge_types::{error::CoreError, wat2wasm, RunMode, ValType};

fn host_print_i32(
    _data: &mut (),
    _inst: &mut Instance,
    _frame: &mut CallingFrame,
    val: Vec<WasmValue>,
) -> Result<Vec<WasmValue>, CoreError> {
    println!("-- Host Function: print I32: {}", val[0].to_i32());

    Ok(vec![])
}

fn host_print_f64(
    _data: &mut (),
    _inst: &mut Instance,
    _frame: &mut CallingFrame,
    val: Vec<WasmValue>,
) -> Result<Vec<WasmValue>, CoreError> {
    println!("-- Host Function: print F64: {}", val[0].to_f64());

    Ok(vec![])
}

/// The function in interpreter mode (defined in module1) calls the functions in AOT mode (defined in module2)
fn interpreter_call_aot() -> Result<(), Box<dyn std::error::Error>> {
    // create a config of the AOT run mode, the only mode in which a loader loads compiled code
    let mut config = Config::create()?;
    config.set_run_mode(RunMode::Aot);

    // create an executor
    let mut executor = Executor::create(Some(&config), None)?;

    // create a store
    let mut store = Store::create()?;

    // create an import module
    let mut import = ImportModule::<()>::create("host", Box::new(()))?;

    // import host_print_i32 as a host function
    let func_ty = FuncType::new(vec![ValType::I32], vec![]);
    let host_func_print_i32 = unsafe {
        Function::create_sync_func(&func_ty, host_print_i32, import.get_host_data_mut(), 0)?
    };
    import.add_func("host_printI32", host_func_print_i32)?;

    // import host_print_f64 as a host function
    let func_ty = FuncType::new(vec![ValType::F64], vec![]);
    let host_func_print_f64 = unsafe {
        Function::create_sync_func(&func_ty, host_print_f64, import.get_host_data_mut(), 0)?
    };
    import.add_func("host_printF64", host_func_print_f64)?;

    // register the import module
    executor.register_import_module(&mut store, &import)?;

    // compile the "module2" into AOT mode
    let out_dir = tempfile::tempdir()?;
    let out_path = out_dir.path().join("module2-uni.wasm");
    let compiler = Compiler::create(Some(&config))?;
    compiler.compile_from_bytes(wat2wasm(include_bytes!("data/module2.wat"))?, &out_path)?;

    // register a named module from "module2-uni.wasm"
    let module = Loader::create(Some(&config))?.from_file(&out_path)?;
    Validator::create(Some(&config))?.validate(&module)?;
    let _instance = executor.register_named_module(&mut store, &module, "module")?;

    // register an active module from "module1.wat", which a loader of the default interpreter mode loads
    let active_module =
        Loader::create(None)?.from_bytes(wat2wasm(include_bytes!("data/module1.wat"))?)?;
    Validator::create(None)?.validate(&active_module)?;
    let mut active_instance = executor.register_active_module(&mut store, &active_module)?;

    // run "printAdd" function exported from "module1.wasm"
    let mut fn_print_add = active_instance.get_func_mut("printAdd")?;
    let returns = executor.call_func(
        &mut fn_print_add,
        [WasmValue::from_i32(1234), WasmValue::from_i32(5678)],
    )?;
    assert_eq!(returns.len(), 0);

    // run "printDiv" function exported from "module1.wasm"
    let mut fn_print_div = active_instance.get_func_mut("printDiv")?;
    let returns = executor.call_func(
        &mut fn_print_div,
        [WasmValue::from_f64(9876.0), WasmValue::from_f64(4321.0)],
    )?;
    assert_eq!(returns.len(), 0);

    // run "printI32" function exported from "module1.wasm"
    let mut fn_print_i32 = active_instance.get_func_mut("printI32")?;
    let returns = executor.call_func(&mut fn_print_i32, [WasmValue::from_i32(87654321)])?;
    assert_eq!(returns.len(), 0);

    // run "printF64" function exported from "module1.wasm"
    let mut fn_print_f64 = active_instance.get_func_mut("printF64")?;
    let returns = executor.call_func(&mut fn_print_f64, [WasmValue::from_f64(5566.1122)])?;
    assert_eq!(returns.len(), 0);

    Ok(())
}

fn aot_call_interpreter() -> Result<(), Box<dyn std::error::Error>> {
    // create a config of the AOT run mode, the only mode in which a loader loads compiled code
    let mut config = Config::create()?;
    config.set_run_mode(RunMode::Aot);

    // create an executor
    let mut executor = Executor::create(Some(&config), None)?;

    // create a store
    let mut store = Store::create()?;

    // create an import module
    let mut import = ImportModule::<()>::create("host", Box::new(()))?;

    // import host_print_i32 as a host function
    let func_ty = FuncType::new(vec![ValType::I32], vec![]);
    let host_func_print_i32 = unsafe {
        Function::create_sync_func(&func_ty, host_print_i32, import.get_host_data_mut(), 0)?
    };
    import.add_func("host_printI32", host_func_print_i32)?;

    // import host_print_f64 as a host function
    let func_ty = FuncType::new(vec![ValType::F64], vec![]);
    let host_func_print_f64 = unsafe {
        Function::create_sync_func(&func_ty, host_print_f64, import.get_host_data_mut(), 0)?
    };
    import.add_func("host_printF64", host_func_print_f64)?;

    // register the import module
    executor.register_import_module(&mut store, &import)?;

    // register a named module from "module2.wat", which a loader of the default interpreter mode loads
    let module2 =
        Loader::create(None)?.from_bytes(wat2wasm(include_bytes!("data/module2.wat"))?)?;
    Validator::create(None)?.validate(&module2)?;
    let _named_instance = executor.register_named_module(&mut store, &module2, "module")?;

    // compile the "module1" into AOT mode
    let out_dir = tempfile::tempdir()?;
    let out_path = out_dir.path().join("module1-uni.wasm");
    let compiler = Compiler::create(Some(&config))?;
    compiler.compile_from_bytes(wat2wasm(include_bytes!("data/module1.wat"))?, &out_path)?;

    // register an active module from "module1-uni.wasm"
    let active_module = Loader::create(Some(&config))?.from_file(&out_path)?;
    Validator::create(Some(&config))?.validate(&active_module)?;
    let mut active_instance = executor.register_active_module(&mut store, &active_module)?;

    // run "printAdd" function exported from "module1.wasm"
    let mut fn_print_add = active_instance.get_func_mut("printAdd")?;
    let returns = executor.call_func(
        &mut fn_print_add,
        [WasmValue::from_i32(1234), WasmValue::from_i32(5678)],
    )?;
    assert_eq!(returns.len(), 0);

    // run "printDiv" function exported from "module1.wasm"
    let mut fn_print_div = active_instance.get_func_mut("printDiv")?;
    let returns = executor.call_func(
        &mut fn_print_div,
        [WasmValue::from_f64(9876.0), WasmValue::from_f64(4321.0)],
    )?;
    assert_eq!(returns.len(), 0);

    // run "printI32" function exported from "module1.wasm"
    let mut fn_print_i32 = active_instance.get_func_mut("printI32")?;
    let returns = executor.call_func(&mut fn_print_i32, [WasmValue::from_i32(87654321)])?;
    assert_eq!(returns.len(), 0);

    // run "printF64" function exported from "module1.wasm"
    let mut fn_print_f64 = active_instance.get_func_mut("printF64")?;
    let returns = executor.call_func(&mut fn_print_f64, [WasmValue::from_f64(5566.1122)])?;
    assert_eq!(returns.len(), 0);

    Ok(())
}

#[cfg_attr(test, test)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The function in interpreter mode calls the functions in AOT mode
    interpreter_call_aot()?;

    // The function in AOT mode calls the functions in interpreter mode
    aot_call_interpreter()?;

    Ok(())
}
