# Larped

Larped is a Windows x64 build of [Larp](https://github.com/larpcity/larp), a compatibility layer for running a supported Xbox Series title from files you supply. This fork adds opt-in SM86 DLSS frame generation, lighter descriptor cleanup, and an optional slow-submission log. It is distributed under the [GPL-3.0-or-later](LICENSE).

## Install on Windows

1. Download and extract [Larped-Ready-to-Play.zip](https://github.com/Rei-SU/Larped/releases/latest/download/Larped-Ready-to-Play.zip). The ZIP includes Larped, the matching replacement shaders, and the DLSS Frame Generation launchers.
2. Double-click **`Play-DLSS-FG.cmd`** for Series X or **`Play-DLSS-FG-Series-S.cmd`** for the lighter profile. On the first run, paste the path to your own unpacked game folder. The folder should contain `game_scarlett_master.exe` and the associated game files.
3. The launcher downloads and checks approximately 530 MiB of D3D12, DLSS, Streamline, and SM86 dependencies on the first run. It remembers the game path and reuses those files on subsequent launches. The game may hold input at the menu while it warms its pipeline cache.

Use this launcher on a supported RTX 20- or 30-series GPU with hardware-accelerated GPU scheduling enabled and an R580-or-newer NVIDIA driver. It starts with DLSS upscaling and 2× frame generation. Use `F10` to choose the DLSS upscaling quality.

If you need to set the NVIDIA shader heap, run `Play-DLSS-FG.cmd -SetupOnly -SetShaderHeapMB 2048` once for a card with at least 12 GB VRAM. Use `1024` for an 8–10 GB card. Larp can request administrator approval when applying the profile.

The [executable-only update](https://github.com/Rei-SU/Larped/releases/latest/download/Larped-Windows-x64.zip) and the separate shader pack remain available for existing installations.

## Optional downloads for shaders and runtime cache

Download [Larped-Precompiled-Shaders.zip](https://github.com/Rei-SU/Larped/releases/latest/download/Larped-Precompiled-Shaders.zip) from the same release as the executable. Extract it into the Larp folder so you get `bin\shader-replace`. Keep the nested directories in the archive. If `bin\shader-replace` already exists, move that folder aside before extracting so the new pack uses a consistent set of files. The standard launchers pick it up automatically.

This download contains the project’s compiled replacement shaders and their metadata. It saves the local DXC build step. Expect a first-run warm-up while Larp translates the game’s shaders and the graphics driver creates pipelines. NVIDIA driver blobs are scoped to the GPU, driver, and capture configuration. An update can also invalidate shader or pipeline entries.

### Reuse the preloaded runtime cache

Open the [Windows release downloads](https://github.com/Rei-SU/Larped/releases/latest). Choose the files that suit your setup.

- **Translated shader cache** (`Larped-Translated-Shader-Cache-part*.zip`). Download all of these parts to reuse translated shaders and the recorded pipeline list. Use the matching Larped build and game revision. The driver still compiles pipelines whose driver blobs are unavailable or incompatible.
- **Driver pipeline cache** (`Larped-Driver-Pipeline-Cache-RTX3090-621.47-part*.zip`). Optional. This set was made on Windows with an RTX 3090, driver 621.47, and PIX disabled. Larp also checks the Windows adapter instance, so even another RTX 3090 with the same driver may ignore these files. Use this set for an exact matching cache identity. Leave Larp's cache folder names as shipped.

Close Larp, rename your current `cache` folder if you want a rollback copy, and extract each downloaded ZIP into the folder containing `Play-DLSS-FG.cmd`. Each ZIP extracts independently under `cache\`. After extraction, `cache\shaders` should be present. With the optional driver set, the driver files also appear under `cache\pipelines\blobs-windows-v1-*`. If you use a custom cache location, copy the extracted `shaders` and `pipelines` folders to the locations configured for your launch. The [manifest](https://github.com/Rei-SU/Larped/releases/latest/download/Runtime-Cache-Manifest.json) lists the parts and their SHA-256 checksums.

To reuse a cache **you already built**, close Larp and keep a copy of the `cache` folder from your runtime. On the same configuration and Larped build, you can restore its `shaders` and `pipelines` folders into the configured cache directory before launching. Keep `data` separate because it holds saves and settings. Larp checks cache compatibility and recompiles entries it cannot use.

To change which copy of the game the launcher uses, run `Play-DLSS-FG.cmd -GameDir "D:\Game"` once with the new path.

## Build from source

Install the Rust MSVC toolchain specified in [rust-toolchain.toml](rust-toolchain.toml), the Visual Studio C++ build tools, and a Windows SDK with `dxc.exe`. Run `cargo build --release -p larp`. Copy `target\release\larp.exe` and the `target\shader-replace` folder into `bin\` in your installation. Copy the files from [`launchers/`](launchers/) to the installation root, then run `Play-DLSS-FG.cmd`.

See the [setup guide](docs/setup-and-quickstart.md), [controls](docs/controls-and-input.md), [troubleshooting guide](docs/troubleshooting-and-crashes.md), and [environment-variable reference](docs/environment-variables.md) for more detail.

