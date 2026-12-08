# Larped

Larped is a standalone Windows x64 fork of [Larp](https://github.com/larpcity/larp) with SM86 DLSS Frame Generation, descriptor cleanup improvements, and slow-submission tracing. It runs the supported Xbox Series title from your own unpacked game files. See the [project license](LICENSE) and [bundled component notices](THIRD-PARTY.md).

## Install on Windows

1. Download and extract **[Larped-Windows-FULL.zip](https://github.com/Rei-SU/Larped/releases/latest/download/Larped-Windows-FULL.zip)**. This is the standalone release. It includes Larped, its runtime dependencies, replacement shaders, and the launchers.
2. Double-click **`Configure.cmd`** and select the unpacked game folder containing `game_scarlett_master.exe`. Larped remembers that folder. Run Configure again whenever you move the game.
3. Double-click your launcher.

| Launcher | What it opens |
| --- | --- |
| `Play.cmd` | Series X. |
| `Play-Series-S.cmd` | Series S with lighter settings. |

Press **F10 → Frames → DLSS Frame Generation** on either profile. In the classic layout, the option is under **Picture**. It starts **Off** on a fresh install. Choose a supported multiplier to enable it in-game. Larped saves your choice. The bundled SM86 mode is configured for up to **4×** and lists the multipliers the runtime reports. It requires hardware-accelerated GPU scheduling and an R580-or-newer NVIDIA driver. If your system cannot run DLSS Frame Generation, the F10 setting shows **Unavailable** and you can still play. First-time shader warm-up can hold game input at the menu.

Under **F10 → Upscaling**, choose **DLSS 4.0** (presets J or K, default K) or **DLSS 4.5** (presets L or M, default M). Larped ships the runtime for both and remembers the preset you pick for each model. Switching takes effect in-game. **DLSS quality mode** sets the render resolution for either model. Larped uses the title's original rendering path on systems where DLSS is unavailable.

Under **F10 → Display → Resolution**, the 16:9 and ultrawide presets apply at the next renderer reset on the supported Windows DLSS build. F10 checks the game window's monitor when it opens and adds the ultrawide presets that fit its aspect ratio. Ultrawide with the experimental virtual HUD takes effect on restart.

If you need to set the NVIDIA shader heap, run `Configure.cmd -SetShaderHeapMB 2048` for a card with at least 12 GB VRAM. Use `1024` for an 8–10 GB card. Larp can request administrator approval when applying the profile.

## Reuse the preloaded runtime cache

The FULL archive already includes the compiled replacement shaders. Expect a first-run warm-up while Larp translates the game’s shaders and the graphics driver creates pipelines. The optional runtime-cache downloads can reuse compatible work from an earlier run.

Open the [Windows release downloads](https://github.com/Rei-SU/Larped/releases/latest). Choose the files that suit your setup.

- **Translated shader cache** (`Larped-Translated-Shader-Cache-part*.zip`). Download all of these parts to reuse translated shaders and the recorded pipeline list. Use the matching Larped build and game revision. The driver still compiles pipelines whose driver blobs are unavailable or incompatible.
- **Driver pipeline cache** (`Larped-Driver-Pipeline-Cache-RTX3090-621.47-part*.zip`). Optional. This set was made on Windows with an RTX 3090, driver 621.47, and PIX disabled. Larp also checks the Windows adapter instance, so even another RTX 3090 with the same driver may ignore these files. Use this set for an exact matching cache identity. Leave Larp's cache folder names as shipped.

Close Larped and extract each downloaded ZIP into the folder containing `Configure.cmd`. The numbered ZIPs are independent and already contain the `cache\` prefix. The launchers use `cache\shaders` and `cache\pipelines` there automatically. Rename an existing `cache` folder first if you want a rollback copy. The [manifest](https://github.com/Rei-SU/Larped/releases/latest/download/Runtime-Cache-Manifest.json) lists the parts and SHA-256 checksums.

To reuse a cache **you already built**, close Larp and keep a copy of the `cache` folder from your runtime. On the same configuration and Larped build, you can restore its `shaders` and `pipelines` folders into the configured cache directory before launching. Keep `data` separate because it holds saves and settings. Larp checks cache compatibility and recompiles entries it cannot use.

## Build from source

Install the Rust MSVC toolchain specified in [rust-toolchain.toml](rust-toolchain.toml), the Visual Studio C++ build tools, and a Windows SDK with `dxc.exe`. Run `cargo build --release -p larp`. Use `python tools/package-windows.py --help` to build the standalone ZIP from the pinned component archives. The executable and DLLs are distributed as release assets.

See the [setup guide](docs/setup-and-quickstart.md), [controls](docs/controls-and-input.md), [troubleshooting guide](docs/troubleshooting-and-crashes.md), and [environment-variable reference](docs/environment-variables.md) for more detail.

