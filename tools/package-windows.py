"""Build Larped's offline Windows archive from the pinned distribution ZIPs."""
import argparse
import hashlib
from pathlib import Path, PurePosixPath
from shutil import copyfileobj
from zipfile import ZIP_DEFLATED, ZipFile


ROOT = Path(__file__).resolve().parents[1]
RUNTIME = "fe327978f17801c4fb8e0afb344db21d95fe9382c462578db70c8adf6fd37449"
STREAMLINE = "32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b"
SM86 = "e36771be0c5e49b63cd54532d6adcc99b285c1f8ab30cdcc8c2265f7e357aa44"
STREAMLINE_FILES = {
    "sl.interposer.dll", "sl.common.dll", "sl.dlss_g.dll", "sl.reflex.dll",
    "sl.pcl.dll", "nvngx_dlssg.dll",
}
SM86_FILES = {
    "version.dll", "dlssg_sm86/backend/sm86_backend.dll",
    "dlssg_sm86/kernels/fg_kernels.dll", "dlssg_sm86/runtime/nvngx_dlssg.dll",
}
RUNTIME_DLLS = {"msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll", "SDL3.dll"}


def sha256(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def copy_entry(inputs, archive, name, destination):
    with inputs.open(name) as source, archive.open(destination, "w") as target:
        copyfileobj(source, target, 1024 * 1024)


def include_runtime(inputs, archive):
    for entry in inputs.infolist():
        path = PurePosixPath(entry.filename)
        if entry.is_dir() or path.parts[:2] != ("Larp", "bin"):
            continue
        relative = path.relative_to("Larp/bin")
        if ".." in relative.parts:
            raise ValueError(f"Invalid runtime archive path: {entry.filename}")
        if (len(relative.parts) == 2 and relative.parts[0] in {"D3D12", "dlss", "fsr"}
                and relative.suffix.lower() == ".dll") or relative.as_posix() in RUNTIME_DLLS:
            copy_entry(inputs, archive, entry, f"bin/{relative}")


def main():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--runtime", required=True, type=Path, help="Upstream Windows FULL v1.2.3 ZIP")
    args.add_argument("--streamline", required=True, type=Path, help="NVIDIA Streamline x64 2.14.16 ZIP")
    args.add_argument("--sm86", required=True, type=Path, help="SM86 0.4.3-bugfix x64 ZIP")
    args.add_argument("--fsr-license", required=True, type=Path, help="AMD FidelityFX SDK binary redistribution notice")
    args.add_argument("--output", required=True, type=Path)
    params = args.parse_args()
    for path, digest in [(params.runtime, RUNTIME), (params.streamline, STREAMLINE), (params.sm86, SM86)]:
        if sha256(path) != digest:
            args.error(f"Unexpected archive checksum: {path}")

    shader_root = ROOT / "target" / "shader-replace"
    shaders = sorted(p for p in shader_root.rglob("*") if p.suffix in {".dxil", ".interface", ".views"})
    if not shaders:
        args.error("Build Larped before packaging it.")
    fsr_notice = params.fsr_license.read_text(encoding="utf-8")
    if "REDISTRIBUTION:" not in fsr_notice or "Advanced Micro Devices" not in fsr_notice:
        args.error("The AMD license file does not contain the expected redistribution notice.")

    with ZipFile(params.output, "x", compression=ZIP_DEFLATED, compresslevel=3) as archive:
        archive.write(ROOT / "target/release/larp.exe", "bin/larp.exe")
        for path in shaders:
            archive.write(path, f"bin/shader-replace/{path.relative_to(shader_root).as_posix()}")
        for path in sorted((ROOT / "launchers").iterdir()):
            if path.suffix in {".cmd", ".ps1"}:
                archive.write(path, path.name)
        for name in ("README.md", "LICENSE", "THIRD-PARTY.md"):
            archive.write(ROOT / name, name)
        archive.write(params.fsr_license, "licenses/AMD-FidelityFX.txt")

        with ZipFile(params.runtime) as inputs:
            include_runtime(inputs, archive)
        with ZipFile(params.streamline) as inputs:
            for name in sorted(STREAMLINE_FILES):
                copy_entry(inputs, archive, f"bin/x64/{name}", f"bin/streamline/{name}")
            for name in ("license.txt", "3rd-party-licenses.md"):
                copy_entry(inputs, archive, name, f"licenses/Streamline-{name}")
            for name in ("nvngx_dlss.license.txt", "reflex.license.txt"):
                copy_entry(inputs, archive, f"bin/x64/{name}", f"licenses/NVIDIA-{name}")
        with ZipFile(params.sm86) as inputs:
            for name in sorted(SM86_FILES):
                copy_entry(inputs, archive, name, f"bin/sm86/{name}")
            for name in ("LICENSE.md", "THIRD_PARTY_NOTICES.txt"):
                copy_entry(inputs, archive, name, f"licenses/SM86-{name}")
        archive.write(ROOT / "launchers/sm86-dlss.ini", "bin/sm86/dlssg_sm86.ini")

    with ZipFile(params.output) as archive:
        broken = archive.testzip()
        if broken:
            raise ValueError(f"Archive verification failed: {broken}")
        names = archive.namelist()
        if len(names) != len(set(names)):
            raise ValueError("The archive contains duplicate file paths.")
        for required in ("bin/D3D12/D3D12Core.dll", "bin/dlss/nvngx_dlss.dll",
                         "bin/fsr/amd_fidelityfx_loader_dx12.dll", "Configure.cmd", "Play.cmd", "Play-Series-S.cmd"):
            if required not in names:
                raise ValueError(f"The archive is missing {required}")
    print(f"{sha256(params.output)}  {params.output.name}")


if __name__ == "__main__":
    main()
