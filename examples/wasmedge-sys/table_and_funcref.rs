//! This example stores a host function in a table as a function reference and recovers it.
//!
//! To run this example, use the following command:
//!
//! ```bash
//! cargo run --example table_and_funcref
//! ```

use wasmedge_sys::{
    instance::function::AsFunc, AsInstance, CallingFrame, Config, Executor, FuncType, Function,
    ImportModule, Instance, Store, Table, TableType, WasmValue,
};
use wasmedge_types::{
    error::{CoreError, CoreExecutionError},
    RefType, ValType,
};

fn real_add(
    _data: &mut (),
    _inst: &mut Instance,
    _frame: &mut CallingFrame,
    input: Vec<WasmValue>,
) -> Result<Vec<WasmValue>, CoreError> {
    println!("Rust: Entering Rust function real_add");

    if input.len() != 2 {
        return Err(CoreError::Execution(CoreExecutionError::FuncSigMismatch));
    }

    let a = if input[0].ty() == ValType::I32 {
        input[0].to_i32()
    } else {
        return Err(CoreError::Execution(CoreExecutionError::FuncSigMismatch));
    };

    let b = if input[1].ty() == ValType::I32 {
        input[1].to_i32()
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
    // create an import module, whose host data the host function borrows
    let mut import = ImportModule::<()>::create("extern", Box::new(()))?;

    // create a FuncType
    let func_ty = FuncType::new(vec![ValType::I32; 2], vec![ValType::I32]);
    // create a host function
    let host_func =
        unsafe { Function::create_sync_func(&func_ty, real_add, import.get_host_data_mut(), 0)? };

    // create a TableType instance
    let ty = TableType::new(RefType::FuncRef, 10, Some(20));
    // create a Table instance
    let mut table = Table::create(ty)?;
    // call set_data to store a function reference at the given index of the table instance
    table.set_data(WasmValue::from_func_ref(&host_func), 3)?;

    // add the table instance to the import module
    import.add_table("my-table", table)?;

    // create a config
    let mut config = Config::create()?;
    config.bulk_memory_operations(true);

    // create an executor
    let mut executor = Executor::create(Some(&config), None)?;

    // create a store
    let mut store = Store::create()?;

    // register the import module
    executor.register_import_module(&mut store, &import)?;

    //get the module instance named "extern"
    let instance = store.module("extern")?;

    // get the exported table named "my-table"
    let table = instance.get_table("my-table")?;
    // call get_data to recover the function reference from the value at the given index of the table instance
    let value = table.get_data(3)?;
    let result = value.func_ref();
    assert!(result.is_some());
    let func_ref = result.unwrap();

    // get the function type by func_ref
    let func_ty = func_ref.ty().ok_or("the function reference has no type")?;
    assert_eq!(func_ty.args_len(), 2);
    assert_eq!(func_ty.args(), [ValType::I32, ValType::I32]);
    assert_eq!(func_ty.returns_len(), 1);
    assert_eq!(func_ty.returns(), [ValType::I32]);

    Ok(())
}
