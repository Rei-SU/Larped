# Bundled components

Larped's source is distributed under the GPL-3.0-or-later. The runtime components below keep their own licenses. The Windows FULL archive includes their notices under `licenses/`.

- [Microsoft DirectX 12 Agility SDK](https://microsoft.github.io/DirectX-Specs/d3d/D3D12Redistributable.html) and [Visual C++ Runtime](https://learn.microsoft.com/en-us/cpp/windows/redistributing-visual-cpp-files). App-local runtime DLLs are shipped with Larped under Microsoft's redistributable terms.
- [NVIDIA Streamline 2.14.16](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16), NVIDIA DLSS, and NVIDIA Reflex. The package includes the production runtime files and the corresponding NVIDIA licenses and Streamline third-party notices.
- [AMD FidelityFX SDK](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK). The package includes the [AMD binary redistribution notice](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/blob/main/Kits/FidelityFX/docs/license.md).
- [dlssg_for_sm86 0.4.3-bugfix](https://github.com/sdli1995/dlssg_for_sm86/releases/tag/0.4.3-bugfix) by sdli1995 and contributors. The included SM86 license and third-party notices identify the proxy, backend, kernel pack, and runtime.

The Microsoft, NVIDIA, AMD, and SM86 runtime files are bundled alongside Larped. Their license terms apply to those components.
