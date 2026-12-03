# Generate text with WASI-NN and GGML

The [Rust host](wasi_nn_ggml.rs) loads the WASI-NN plugin, registers a GGUF model under the alias `default`, and runs a WASI guest. The guest looks up the model by alias and generates up to eight tokens from the supplied prompt. The model stays on the host, so the guest needs no preopened directories.

## Prepare the plugin and fixtures

Start from the SDK repository root with a dynamically linked WasmEdge 0.17.1 installation. Set `WASMEDGE_DIR` to its installation prefix. On macOS, add its `lib` directory to `DYLD_LIBRARY_PATH`. On Linux, add its `lib64` or `lib` directory to `LD_LIBRARY_PATH`.

The following commands download the matching plugin for Apple Silicon. For 64-bit glibc Linux, set `platform` to `manylinux_2_28_x86_64` or `manylinux_2_28_aarch64`. The macOS plugin also requires Homebrew `openssl@3`. [WasmEdge 0.17.1 release assets](https://github.com/WasmEdge/WasmEdge/releases/tag/0.17.1)

```sh
platform=darwin_arm64
fixtures=$(mktemp -d)
mkdir "$fixtures/plugin"
curl -fL "https://github.com/WasmEdge/WasmEdge/releases/download/0.17.1/WasmEdge-plugin-wasi_nn-ggml-0.17.1-$platform.tar.gz" -o "$fixtures/plugin.tar.gz"
tar -xzf "$fixtures/plugin.tar.gz" -C "$fixtures/plugin"
export WASMEDGE_PLUGIN_PATH="$fixtures/plugin"

curl -fL https://raw.githubusercontent.com/second-state/WasmEdge-WASINN-examples/f66cd2bbcef56bb7199432b724febcaddc2b9e93/wasmedge-ggml/basic/wasmedge-ggml-basic.wasm -o "$fixtures/guest.wasm"
curl -fL https://huggingface.co/ggml-org/models/resolve/499bc8821c6b12b4e53c5bffcb21ec206f212d81/tinyllamas/stories260K.gguf -o "$fixtures/model.gguf"
```

## Run inference

```sh
cargo run --example wasi_nn_ggml --features wasi_nn -- \
  "$fixtures/guest.wasm" "$fixtures/model.gguf" 'Once upon a time, '
```

The prompt and generated continuation appear on standard output. The exact words can vary. One run produced this output.

```text
Prompt:
Once upon a time,
Response:
Anna and Ben we
```
