# WasmEdge Rust SDK examples

Run these commands from the root of this repository with the matching WasmEdge runtime installed. For the core examples, you can also let Cargo download and statically link the runtime by adding the `bundled` feature. See the [build requirements](../README.md#quick-start).

## Calling guest and host functions

| Example | Command | Expected result |
| --- | --- | --- |
| [Call a Rust host function from a guest](host_function.rs) | `cargo run --example host_function` | Two calls update shared host state from 0 to 3 to 8. |
| [Link two guest modules by name](link_modules.rs) | `cargo run --example link_modules` | The consumer calls the provider twice and returns 28. |
| [Access exported linear memory](linear_memory.rs) | `cargo run --example linear_memory` | Rust grows memory and writes 41. The guest increments it and Rust reads 42. |
| [Compile and load a native AOT artifact](aot.rs) | `cargo run --features aot --example aot` | The compiled Fibonacci function returns 8 for input 5. |
| [Await a Rust host function](async_host_function.rs) | `cargo run --features async --example async_host_function` | On Linux, the guest receives 1 and 2 after awaiting two Tokio timers. |

To call an export from a compiled Rust library, build the repository's [guest crate](../test-wasm) and pass it to [run_wasm](run_wasm.rs). The `add` export takes two `i32` arguments and returns 5 here.

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --manifest-path test-wasm/Cargo.toml --target wasm32-unknown-unknown --target-dir target/guests
cargo run --example run_wasm -- target/guests/wasm32-unknown-unknown/release/test_wasm.wasm add 2 3
```

## Run a WASI command

The [guest](guests/wasi_command.rs) reads a filename from its argument list and a greeting from the environment. The [host](wasi_command.rs) preopens the repository's `examples/` directory as the guest's working directory. The guest prints the greeting and the first line of this README.

```sh
rustup target add wasm32-wasip1
mkdir -p target
rustc --edition 2021 --target wasm32-wasip1 examples/guests/wasi_command.rs -o target/wasi-command.wasm
cargo run --example wasi_command -- target/wasi-command.wasm
```

On Linux, run the same guest with the [async WASI host](async_wasi.rs).

```sh
cargo run --features async --example async_wasi -- target/wasi-command.wasm
```

The [socket guest](guests/socket_addr/src/main.rs) uses the WasmEdge socket extension to resolve `localhost:3000`. Run it with the same async host on Linux.

```sh
cargo build --release --manifest-path examples/guests/socket_addr/Cargo.toml --target wasm32-wasip1 --target-dir target/guests
cargo run --features async --example async_wasi -- target/guests/wasm32-wasip1/release/socket-addr.wasm
```

For Unix file descriptor redirection, [wasi_stdio](wasi_stdio.rs) runs a WASI command with separate files for standard input, output, and error.

## WASI-NN inference

These examples use a dynamically installed WasmEdge runtime and the matching backend plugin. Each guide includes the model, guest module, and run command.

- [Classify an image with MobileNet and the PyTorch backend](wasi_nn_image.md)
- [Generate text from a GGUF model with the GGML backend](wasi_nn_ggml.md)
