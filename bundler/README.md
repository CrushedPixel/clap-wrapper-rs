# clap-wrapper-rs bundler tool

This is a simple tool that can be used to automate the bundling process of VST3 and AUv2 plugins created with `clap-wrapper-rs`. 

## iOS AUv3

Use `auv3::Auv3Options::build` with a Rust static library exporting `clap_entry`
and a build directory dedicated to the selected SDK. The library must target
`IosTarget::triple()` and expose the CLAP UIKit window API for an editor.
The component string uses the same `type:subtype:manufacturer` identity as AUv2.

The Xcode generator requires CMake 3.27 or newer and full Xcode. Both the
`Standalone` app and its embedded `AudioUnit` extension link the archive directly.
`CLAP_WRAPPER_CPP_DIR` can select an external clap-wrapper checkout. Omit the
team for an unsigned device build, then select a team in Xcode before running.

Use a clap-wrapper checkout with the `IOS_MAIN_QUEUE` option on
`target_add_auv3_wrapper`. The bundler enables it for the extension and the
containing app so CLAP callbacks can update the editor during playback.
State and render-resource calls from background threads wait for the main
queue. Hosts must keep that queue free to service these calls.

The bundler forwards `CLAP_WRAPPER_AUV3_LARGEST_VIEW_ONLY` (default `OFF`)
and `CLAP_WRAPPER_AUV3_MIN_VIEW_HEIGHT` (default `0` points) from the
environment to CMake for wrappers supporting iOS view negotiation.

## Usage

The bundler is a command line tool that can be run after building your plugin library. It will copy the necessary files to the correct directories and optionally install the plugin to the system folder. 


The bundler is intended to be used as an [xtask](https://github.com/matklad/cargo-xtask) in your workspace. You can add a separate binary to your workspace with the following dependency in `Cargo.toml`:
```toml
[dependencies]
clap-wrapper-bundler = { git = "https://github.com/blepfx/clap-wrapper-rs.git" }
```

and the following `main.rs`:
```rust
fn main() {
    clap_wrapper_bundler::run();
}
```

Additionally, you can add a cargo alias to make it easier to run the bundler:
```toml
[alias]
bundle = "run --package <your-bundler-package-name-here> --"
```

Then, you can run the bundler with the following command:
```bash
cargo bundle --help
```

### Arguments

The bundler accepts the following arguments:
```
clap-wrapper-bundler [-i] [--vst3-folder] [--auv2-id <auv2-id>] [--] [<libraries...>]
```

- `libraries`: The paths to the plugin libraries to bundle. Must be used on the output dynamic library emitted by the build step (`cargo build`). If the filename is not in the format of `my_plugin.dll` (Windows), `libmy_plugin.so` (Linux) or `libmy_plugin.dylib` (MacOS), you can provide it as `my_plugin` and the bundler will try to find the correct file by adding the appropriate prefix and suffix for the current platform.

- `-i, --install`: Whether to install the plugin to the system folder after bundling. This is optional and can be used if you want to test the plugin without having to manually copy it to the system folder.

- `--vst3-folder`: Whether to bundle VST3 plugins as a folder on Windows. By default, VST3 plugins are emitted as a single .vst3 file on Windows. Single file VST3 plugins are technically deprecated by Steinberg but many plugin developers use them and they work just fine.

- `--auv2-id <type:subt:manu>`: Set the AUv2 plugin ID. By default, the bundler will use the information provided by the `plugin-factory-info-as-auv2` extension if present.
If the plugin does not implement said extension, you **have** to provide the ID yourself.
This only works for single-plugin AUv2 plugin bundles, as multi-plugin bundles have to use the `plugin-factory-info-as-auv2` extension to provide the ID for each plugin.
