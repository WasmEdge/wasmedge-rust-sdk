# Classify an image with the WASI-NN PyTorch plugin

The Rust host registers WASI Preview 1 and the WASI-NN plugin. A WebAssembly guest reads a TorchScript MobileNet model and a JPEG from a preopened directory and prints the five highest-scoring classes.

## Set up the runtime

These commands use the Linux x86_64 manylinux build of WasmEdge 0.17.1. Run them in a shell with Cargo, a C toolchain, libclang, curl, tar with xz support, and unzip. Keep the same shell for the build and run steps.

```sh
demo_dir=$(mktemp -d)
export WASMEDGE_DIR="$demo_dir/runtime"
export WASMEDGE_PLUGIN_PATH="$demo_dir/plugin"
mkdir -p "$WASMEDGE_DIR" "$WASMEDGE_PLUGIN_PATH" "$demo_dir/assets"

release=https://github.com/WasmEdge/WasmEdge/releases/download/0.17.1
curl -fL "$release/WasmEdge-0.17.1-manylinux_2_28_x86_64.tar.xz" -o "$demo_dir/runtime.tar.xz"
tar -xf "$demo_dir/runtime.tar.xz" -C "$WASMEDGE_DIR"
curl -fL "$release/WasmEdge-plugin-wasi_nn-pytorch-0.17.1-manylinux_2_28_x86_64.tar.gz" -o "$demo_dir/plugin.tar.gz"
tar -xzf "$demo_dir/plugin.tar.gz" -C "$WASMEDGE_PLUGIN_PATH"

# The manylinux plugin uses the pre-C++11 ABI build of libtorch CPU 2.5.1.
curl -fL 'https://download.pytorch.org/libtorch/cpu/libtorch-shared-with-deps-2.5.1%2Bcpu.zip' -o "$demo_dir/libtorch.zip"
unzip -q "$demo_dir/libtorch.zip" 'libtorch/lib/*.so*' -d "$demo_dir"
export LD_LIBRARY_PATH="$WASMEDGE_DIR/lib64:$demo_dir/libtorch/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
```

## Run the classifier

Download the guest, model, and input from the [upstream MobileNet example](https://github.com/second-state/WasmEdge-WASINN-examples/tree/9385e2b59bf5c63ee9cff28a24e6aeb32ee491bd/pytorch-mobilenet-image).

```sh
assets="$demo_dir/assets"
guest=wasmedge-wasinn-example-mobilenet-image.wasm
source_url=https://raw.githubusercontent.com/second-state/WasmEdge-WASINN-examples/9385e2b59bf5c63ee9cff28a24e6aeb32ee491bd/pytorch-mobilenet-image
curl -fL "$source_url/$guest" -o "$assets/$guest"
curl -fL "$source_url/mobilenet.pt" -o "$assets/mobilenet.pt"
curl -fL "$source_url/input.jpg" -o "$assets/input.jpg"
```

From the SDK repository root, run

```sh
cargo run --no-default-features --features wasi_nn --example wasi_nn_image -- \
    "$assets/$guest" "$assets" mobilenet.pt input.jpg
```

The guest sees the assets directory as its current directory. For the supplied image, the top prediction is class 954, `banana`, with a score of about 20.67.
