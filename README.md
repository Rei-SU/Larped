# Larped

Larped is a standalone Windows x64 fork of [Larp](https://github.com/larpcity/larp) with SM86 DLSS Frame Generation, descriptor cleanup improvements, and slow-submission tracing. It runs the supported Xbox Series title from your own unpacked game files. See the [project license](LICENSE) and [bundled component notices](THIRD-PARTY.md).

## Install on Windows

1. Download and extract **[Larped-Windows-FULL.zip](https://github.com/Rei-SU/Larped/releases/latest/download/Larped-Windows-FULL.zip)**. This is the standalone release. It includes Larped, its runtime dependencies, replacement shaders, and the launchers.
2. Double-click **`Configure.cmd`** and select the unpacked game folder containing `game_scarlett_master.exe`. Larped remembers that folder. Run Configure again whenever you move the game.
3. Double-click your launcher.

| Launcher | What it opens |
| --- | --- |
| `Play.cmd` | Series X with the standard Larp renderer and settings. |
| `Play-Series-S.cmd` | Series S with the standard renderer and lighter settings. |
| `Play-DLSS-FG.cmd` | Series X with DLSS upscaling and 2× Frame Generation. |
| `Play-DLSS-FG-Series-S.cmd` | Series S with DLSS upscaling and 2× Frame Generation. |

The SM86 launchers target RTX 30-series cards and use NVIDIA DLSS Frame Generation at 2×. They require hardware-accelerated GPU scheduling and an R580-or-newer NVIDIA driver. Press `F10` to adjust DLSS upscaling quality. First-time shader warm-up can hold game input at the menu.

If you need to set the NVIDIA shader heap, run `Configure.cmd -SetShaderHeapMB 2048` for a card with at least 12 GB VRAM. Use `1024` for an 8–10 GB card. Larp can request administrator approval when applying the profile.

## Optional downloads for shaders and runtime cache

The Windows FULL archive includes the precompiled replacement shaders. The separate [replacement shader ZIP](https://github.com/Rei-SU/Larped/releases/latest/download/Larped-Precompiled-Shaders.zip) is available if you need to restore `bin\shader-replace` on an existing installation.

This download contains the project’s compiled replacement shaders and their metadata. It saves the local DXC build step. Expect a first-run warm-up while Larp translates the game’s shaders and the graphics driver creates pipelines. NVIDIA driver blobs are scoped to the GPU, driver, and capture configuration. An update can also invalidate shader or pipeline entries.

### Reuse the preloaded runtime cache

Open the [Windows release downloads](https://github.com/Rei-SU/Larped/releases/latest). Choose the files that suit your setup.

- **Translated shader cache** (`Larped-Translated-Shader-Cache-part*.zip`). Download all of these parts to reuse translated shaders and the recorded pipeline list. Use the matching Larped build and game revision. The driver still compiles pipelines whose driver blobs are unavailable or incompatible.
- **Driver pipeline cache** (`Larped-Driver-Pipeline-Cache-RTX3090-621.47-part*.zip`). Optional. This set was made on Windows with an RTX 3090, driver 621.47, and PIX disabled. Larp also checks the Windows adapter instance, so even another RTX 3090 with the same driver may ignore these files. Use this set for an exact matching cache identity. Leave Larp's cache folder names as shipped.

Close Larped and extract each downloaded ZIP into the folder containing `Configure.cmd`. The numbered ZIPs are independent and already contain the `cache\` prefix. The launchers use `cache\shaders` and `cache\pipelines` there automatically. Rename an existing `cache` folder first if you want a rollback copy. The [manifest](https://github.com/Rei-SU/Larped/releases/latest/download/Runtime-Cache-Manifest.json) lists the parts and SHA-256 checksums.

To reuse a cache **you already built**, close Larp and keep a copy of the `cache` folder from your runtime. On the same configuration and Larped build, you can restore its `shaders` and `pipelines` folders into the configured cache directory before launching. Keep `data` separate because it holds saves and settings. Larp checks cache compatibility and recompiles entries it cannot use.

## Build from source

Install the Rust MSVC toolchain specified in [rust-toolchain.toml](rust-toolchain.toml), the Visual Studio C++ build tools, and a Windows SDK with `dxc.exe`. Run `cargo build --release -p larp`. Use `python tools/package-windows.py --help` to build the standalone ZIP from the pinned component archives. The executable and DLLs are distributed as release assets.

See the [setup guide](docs/setup-and-quickstart.md), [controls](docs/controls-and-input.md), [troubleshooting guide](docs/troubleshooting-and-crashes.md), and [environment-variable reference](docs/environment-variables.md) for more detail.

