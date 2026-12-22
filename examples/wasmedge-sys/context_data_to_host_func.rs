//! This example passes context data to a host function, which receives it as its first argument.
//!
//! To run this example, use the following command:
//!
//! ```bash
//! cargo run --example context_data_to_host_func
//! ```

use wasmedge_sys::{
    instance::function::AsFunc, CallingFrame, Executor, FuncType, Function, Instance, WasmValue,
};
use wasmedge_types::{
    error::{CoreError, CoreExecutionError},
    ValType,
};

#[derive(Debug)]
struct Data<T, S> {
    _x: i32,
    _y: String,
    _v: Vec<T>,
    _s: Vec<S>,
}

fn real_add<T: core::fmt::Debug>(
    host_data: &mut T,
    _inst: &mut Instance,
    _frame: &mut CallingFrame,
    input: Vec<WasmValue>,
) -> Result<Vec<WasmValue>, CoreError> {
    println!("Rust: Entering Rust function real_add");

    println!("host_data: {host_data:?}");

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut data: Data<i32, &str> = Data {
        _x: 12,
        _y: "hello".to_string(),
        _v: vec![1, 2, 3],
        _s: vec!["macos", "linux", "windows"],
    };

    // create a FuncType
    let func_ty = FuncType::new(vec![ValType::I32; 2], vec![ValType::I32]);
    // create a host function, which borrows `data` for as long as it lives
    let result =
        unsafe { Function::create_sync_func(&func_ty, real_add::<Data<i32, &str>>, &mut data, 0) };
    assert!(result.is_ok());
    let mut host_func = result.unwrap();

    // get func type
    let result = host_func.ty();
    assert!(result.is_some());
    let ty = result.unwrap();

    // check parameters
    assert_eq!(ty.args_len(), 2);
    assert_eq!(ty.args(), [ValType::I32; 2]);

    // check returns
    assert_eq!(ty.returns_len(), 1);
    assert_eq!(ty.returns(), [ValType::I32]);

    // run this function
    let result = Executor::create(None, None);
    assert!(result.is_ok());
    let mut executor = result.unwrap();
    let result = executor.call_func(
        &mut host_func,
        vec![WasmValue::from_i32(1), WasmValue::from_i32(2)],
    );
    assert!(result.is_ok());
    let returns = result.unwrap();
    assert_eq!(returns[0].to_i32(), 3);

    Ok(())
}
