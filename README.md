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

Press **F10 → Frames → DLSS Frame Generation** on either profile. In the classic layout, the option is under **Picture**. It starts **Off** on a fresh install. Choose a supported multiplier to enable it in-game. Larped saves your choice. The bundled SM86 mode is configured for up to **4×** and lists the multipliers the runtime reports. It requires hardware-accelerated GPU scheduling and an R580-or-newer NVIDIA driver. If your system cannot run DLSS Frame Generation, the F10 setting shows **Unavailable** and you can still play.

Under **F10 → Upscaling**, choose **DLSS 4.0** (presets J or K, default K) or **DLSS 4.5** (presets L or M, default M). Larped ships the runtime for both and remembers the preset you pick for each model. Switching takes effect in-game. **DLSS quality mode** sets the render resolution for either model. Larped uses the title's original rendering path on systems where DLSS is unavailable.

Under **F10 → Display → Resolution**, the 16:9 and ultrawide presets apply at the next renderer reset on the supported Windows DLSS build. F10 checks the game window's monitor when it opens and adds the ultrawide presets that fit its aspect ratio. Ultrawide with the experimental virtual HUD takes effect on restart.

If you need to set the NVIDIA shader heap, run `Configure.cmd -SetShaderHeapMB 2048` for a card with at least 12 GB VRAM. Use `1024` for an 8–10 GB card. Larped can request administrator approval when applying the profile.

**F10 → Display → Lighting → Hardware ray tracing** defaults to On. Off uses a screen-space fallback for indirect lighting and reflections and takes effect after a restart. In the classic layout, the option is under **Picture**. The fallback still requires DXR 1.1. Estimated lighting and reflections can differ from the hardware RT view, especially indoors and for objects outside the frame.

## First launch and shader cache

The FULL archive includes compiled replacement shaders. On first launch, Larped translates the game's shaders and your graphics driver builds pipelines. The menu may hold input while this runs. Larped saves the results locally in `cache` and reuses compatible entries on later launches. An update that changes shader translation can trigger another warm-up.

To back up your local cache, close Larped and copy the `cache` folder next to the launchers. Saves and settings live separately in `data`.

## Build from source

Install the Rust MSVC toolchain specified in [rust-toolchain.toml](rust-toolchain.toml), the Visual Studio C++ build tools, and a Windows SDK with `dxc.exe`. Run `cargo build --release -p larp`. Use `python tools/package-windows.py --help` to build the standalone ZIP from the pinned component archives. The executable and DLLs are distributed as release assets.

See the [setup guide](docs/setup-and-quickstart.md), [controls](docs/controls-and-input.md), [troubleshooting guide](docs/troubleshooting-and-crashes.md), and [environment-variable reference](docs/environment-variables.md) for more detail.

