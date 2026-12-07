# Larped

Larped is a Windows x64 build of [Larp](https://github.com/larpcity/larp), a compatibility layer for running a supported Xbox Series title from files you supply. This fork adds opt-in SM86 DLSS frame generation, lighter descriptor cleanup, and an optional slow-submission log. It is distributed under the [GPL-3.0-or-later](LICENSE).

## Install on Windows

1. Download and extract the **Windows FULL** package for your GPU from [upstream Larp Releases](https://github.com/larpcity/larp/releases). This provides the launcher, D3D12 runtime, and vendor upscaling libraries. Keep the whole folder together.
2. Download [Larped-Windows-x64.zip](https://github.com/Rei-SU/Larped/releases/latest/download/Larped-Windows-x64.zip). Close Larp, then extract the ZIP into the folder that contains `configure.cmd`. Allow it to replace `bin\larp.exe`. Install the matching replacement shaders before launching. You can download them in the next section or build them from source.
3. Run `configure.cmd` and point it at your own unpacked game folder. It should contain `game_scarlett_master.exe` and the associated game files.
4. On NVIDIA, open PowerShell as administrator in the Larp folder. Set the shader heap to 2048 MiB for a card with at least 12 GB VRAM, or 1024 MiB for an 8–10 GB card.
   ```powershell
   & .\bin\larp.exe nv-profile --mb 2048
   & .\bin\larp.exe nv-profile
   ```
5. Start `series-s.cmd` for a lighter profile or `series-x.cmd` for the higher-quality profile. The game may hold input at the menu while it warms its pipeline cache.

## Optional download for precompiled shaders

Download [Larped-Precompiled-Shaders.zip](https://github.com/Rei-SU/Larped/releases/latest/download/Larped-Precompiled-Shaders.zip) from the same release as the executable. Extract it into the Larp folder so you get `bin\shader-replace`. Keep the nested directories in the archive. If `bin\shader-replace` already exists, move that folder aside before extracting so the new pack uses a consistent set of files. The standard launchers pick it up automatically.

This download contains the project’s compiled replacement shaders and their metadata. It saves the local DXC build step. Expect a first-run warm-up while Larp translates the game’s shaders and the graphics driver creates pipelines. NVIDIA driver blobs are scoped to the GPU, driver, and capture configuration. An update can also invalidate shader or pipeline entries.

To reuse a cache **you already built**, close Larp and keep a copy of the `cache` folder from your runtime. On the same configuration and Larped build, you can restore its `shaders` and `pipelines` folders into the configured cache directory before launching. Keep `data` separate because it holds saves and settings. Larp checks cache compatibility and recompiles entries it cannot use.

## Optional SM86 frame generation

Follow the [SM86 setup notes](docs/environment-variables.md#display-hdr-upscaling--frame-generation) for the external proxy and Streamline SDK. Use matching components and disable any other MFG unlocker. From the configured Larp folder, this example launches Series X with 2× generation. Adjust the paths to your installation.

```powershell
$env:LARP_GAME_DIR = 'D:\Game'
$env:LARP_CACHE_DIR = Join-Path (Get-Location).Path 'cache'
$env:LARP_DATA_DIR = Join-Path (Get-Location).Path 'data'
$env:LARP_DLSS_PATH = Join-Path (Get-Location).Path 'bin\dlss'
$env:LARP_DLSSG_SM86_DIR = 'C:\Mods\dlssg-for-sm86'
$env:LARP_STREAMLINE_DIR = 'C:\Mods\streamline\bin\x64'
$env:LARP_FG_BACKEND = 'streamline'
$env:LARP_FRAME_GENERATOR = 'dlss'
$env:LARP_FRAME_GENERATION = '2x'
$env:LARP_MFG_UNLOCKER = '0'
Remove-Item Env:LARP_MFG_UNLOCKER_DLL -ErrorAction SilentlyContinue
& .\bin\larp.exe run (Join-Path $env:LARP_GAME_DIR 'game_scarlett_master.exe') --execute --console series-x -- -skipToIIS
```

## Build from source

Install the Rust MSVC toolchain specified in [rust-toolchain.toml](rust-toolchain.toml), the Visual Studio C++ build tools, and a Windows SDK with `dxc.exe`. Run `cargo build --release -p larp`. The executable is written to `target\release\larp.exe` and the replacement shaders to `target\shader-replace`. Copy both to the FULL runtime as described above.

See the [setup guide](docs/setup-and-quickstart.md), [controls](docs/controls-and-input.md), [troubleshooting guide](docs/troubleshooting-and-crashes.md), and [environment-variable reference](docs/environment-variables.md) for more detail.

