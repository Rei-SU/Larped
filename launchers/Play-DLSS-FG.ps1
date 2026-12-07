[CmdletBinding()]
param(
    [string]$GameDir,
    [ValidateSet('series-x', 'series-s')][string]$Profile = 'series-x',
    [ValidateSet(1024, 2048)][int]$SetShaderHeapMB,
    [switch]$SetupOnly
)

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$bin = Join-Path $root 'bin'
$exe = Join-Path $bin 'larp.exe'
$shaders = Join-Path $bin 'shader-replace'
$setup = Join-Path $root '.larped'
$downloads = Join-Path $setup 'downloads'

function Resolve-GameDirectory([string]$Path) {
    if ([string]::IsNullOrWhiteSpace($Path)) { return }
    $folder = $Path.Trim().Trim('"')
    if (Test-Path -LiteralPath (Join-Path $folder 'game_scarlett_master.exe') -PathType Leaf) {
        (Resolve-Path -LiteralPath $folder).Path
    }
}

function Get-VerifiedArchive([string]$Name, [string]$Url, [string]$Sha256) {
    $archive = Join-Path $downloads $Name
    if ((Test-Path -LiteralPath $archive) -and (Get-FileHash -LiteralPath $archive).Hash -eq $Sha256) {
        return $archive
    }
    $partial = "$archive.part"
    try {
        Write-Host "Downloading $Name..."
        & curl.exe --fail --location --retry 2 --silent --show-error --output $partial $Url
        if ($LASTEXITCODE -ne 0) { throw "Download failed for $Name." }
        if ((Get-FileHash -LiteralPath $partial).Hash -ne $Sha256) { throw "Checksum mismatch for $Name." }
        Move-Item -LiteralPath $partial -Destination $archive -Force
    } finally {
        if (Test-Path -LiteralPath $partial) { Remove-Item -LiteralPath $partial }
    }
    $archive
}

function Install-Dependency(
    [string]$Name, [string]$Url, [string]$Sha256,
    [string]$Filter, [string]$StripPrefix, [string[]]$Required
) {
    $dest = Join-Path $setup $Name
    $marker = Join-Path $dest '.larped-complete'
    if ((Test-Path -LiteralPath $marker) -and
        (Get-Content -LiteralPath $marker -TotalCount 1) -eq $Sha256 -and
        -not ($Required | Where-Object { -not (Test-Path -LiteralPath (Join-Path $dest $_) -PathType Leaf) })) {
        return $dest
    }
    $archive = Get-VerifiedArchive "$Name.zip" $Url $Sha256
    $stage = Join-Path $setup ("install-" + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $stage | Out-Null
    $reader = [IO.Compression.ZipFile]::OpenRead($archive)
    try {
        foreach ($entry in $reader.Entries) {
            if (!$entry.Name -or $entry.FullName -notmatch $Filter) { continue }
            $name = $entry.FullName -replace $StripPrefix, ''
            $target = [IO.Path]::GetFullPath((Join-Path $stage $name))
            if (!$target.StartsWith($stage + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
                throw "Invalid path in $Name."
            }
            New-Item -ItemType Directory -Path (Split-Path -Parent $target) -Force | Out-Null
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $target)
        }
    } finally {
        $reader.Dispose()
    }
    foreach ($path in $Required) {
        if (!(Test-Path -LiteralPath (Join-Path $stage $path) -PathType Leaf)) {
            throw "$Name is missing $path. Setup files are in $stage."
        }
    }
    Set-Content -LiteralPath "$stage/.larped-complete" -Value $Sha256 -Encoding ASCII
    if (Test-Path -LiteralPath $dest) {
        Move-Item -LiteralPath $dest -Destination "$dest.previous-$([guid]::NewGuid().ToString('N'))"
    }
    Move-Item -LiteralPath $stage -Destination $dest
    $dest
}

try {
    if (!(Test-Path -LiteralPath $exe -PathType Leaf) -or !(Test-Path -LiteralPath $shaders -PathType Container)) {
        throw 'Extract the Larped Ready to Play ZIP first. The launcher should sit beside the bin folder.'
    }
    if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT -or ![Environment]::Is64BitProcess) {
        throw 'This launcher requires 64-bit Windows PowerShell.'
    }
    $folderFile = Join-Path $root 'game-dir.txt'
    if ($GameDir) {
        $game = Resolve-GameDirectory $GameDir
        if (!$game) { throw 'The supplied game folder does not contain game_scarlett_master.exe.' }
    } else {
        $game = Resolve-GameDirectory $env:LARP_GAME_DIR
        if (!$game -and (Test-Path -LiteralPath $folderFile -PathType Leaf)) {
            $game = Resolve-GameDirectory (Get-Content -LiteralPath $folderFile -TotalCount 1 -Encoding UTF8)
        }
        if (!$game) {
            $game = Resolve-GameDirectory (Read-Host 'Paste the folder containing game_scarlett_master.exe')
            if (!$game) { throw 'Choose the unpacked game folder and run this launcher again.' }
        }
    }

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    New-Item -ItemType Directory -Path $downloads -Force | Out-Null
    $lock = [IO.File]::Open((Join-Path $setup 'setup.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
    try {
        $package = @{
            Name = 'upstream-windows-v1.2.3'
            Url = 'https://github.com/larpcity/larp/releases/download/v1.2.3/larp-v1.2.3-windows-FULL.zip'
            Sha256 = 'FE327978F17801C4FB8E0AFB344DB21D95FE9382C462578DB70C8ADF6FD37449'
            Filter = '^(?:Larp/)?bin/(?:D3D12/|fsr/|dlss/|(?:msvcp140|vcruntime140|vcruntime140_1|SDL3)\.dll$)'
            StripPrefix = '^(?:Larp/)?bin/'
            Required = @('D3D12/D3D12Core.dll', 'dlss/nvngx_dlss.dll')
        }
        $runtime = Install-Dependency @package

        $package = @{
            Name = 'streamline-v2.14.16'
            Url = 'https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip'
            Sha256 = '32041E51DB0CAB709A271B72A352281B690C2ABBD669A827809401A5DD23956B'
            Filter = '^bin/x64/[^/]+\.dll$'
            StripPrefix = '^bin/x64/'
            Required = @('sl.interposer.dll', 'sl.common.dll', 'sl.dlss_g.dll', 'sl.reflex.dll', 'sl.pcl.dll', 'nvngx_dlssg.dll')
        }
        $streamline = Install-Dependency @package

        $package = @{
            Name = 'dlssg-sm86-0.4.3-bugfix'
            Url = 'https://github.com/sdli1995/dlssg_for_sm86/releases/download/0.4.3-bugfix/dlssg-release-0.4.3-bugfix-x64.zip'
            Sha256 = 'E36771BE0C5E49B63CD54532D6ADCC99B285C1F8AB30CDCC8C2265F7E357AA44'
            Filter = '^(?:version\.dll$|dlssg_sm86\.ini$|dlssg_sm86/)'
            StripPrefix = '^$'
            Required = @('version.dll', 'dlssg_sm86.ini', 'dlssg_sm86/backend/sm86_backend.dll',
                'dlssg_sm86/kernels/fg_kernels.dll', 'dlssg_sm86/runtime/nvngx_dlssg.dll')
        }
        $sm86 = Install-Dependency @package

        # These DLLs resolve alongside larp.exe.
        $sdkSource = Join-Path $runtime 'D3D12'
        $sdkDest = Join-Path $bin 'D3D12'
        New-Item -ItemType Directory -Path $sdkDest -Force | Out-Null
        foreach ($pair in @(@($runtime, $bin), @($sdkSource, $sdkDest))) {
            foreach ($file in Get-ChildItem -LiteralPath $pair[0] -File -Filter '*.dll') {
                if (!(Test-Path -LiteralPath (Join-Path $pair[1] $file.Name))) {
                    Copy-Item -LiteralPath $file.FullName -Destination $pair[1]
                }
            }
        }
        [IO.File]::WriteAllText($folderFile, $game + [Environment]::NewLine, [Text.UTF8Encoding]::new($false))
    } finally {
        $lock.Dispose()
    }

    if ($SetShaderHeapMB) {
        & $exe nv-profile --mb $SetShaderHeapMB
        if ($LASTEXITCODE -ne 0) { throw 'Setting the NVIDIA shader heap failed.' }
    }
    if ($SetupOnly) {
        Write-Host 'Larped dependencies are ready.'
        exit 0
    }

    $env:LARP_GAME_DIR = $game
    $env:LARP_CACHE_DIR = Join-Path $root 'cache'
    $env:LARP_DATA_DIR = Join-Path $root 'data'
    $env:LARP_SHADER_REPLACE = $shaders
    $env:LARP_DLSS_PATH = Join-Path $runtime 'dlss'
    $env:LARP_FSR_PATH = Join-Path $runtime 'fsr'
    $env:LARP_STREAMLINE_DIR = $streamline
    $env:LARP_DLSSG_SM86_DIR = $sm86
    $env:LARP_UPSCALER = 'dlss'
    $env:LARP_FG_BACKEND = 'streamline'
    $env:LARP_FRAME_GENERATOR = 'dlss'
    $env:LARP_FRAME_GENERATION = '2x'
    $env:LARP_MFG_UNLOCKER = '0'
    $env:LARP_NO_MODS = '1'
    Remove-Item Env:LARP_MFG_UNLOCKER_DLL, Env:LARP_INPUT_SCRIPT -ErrorAction SilentlyContinue

    Set-Location -LiteralPath $root
    Write-Host "Starting Larped ($Profile, DLSS Frame Generation 2x)..."
    & $exe run (Join-Path $game 'game_scarlett_master.exe') --execute --console $Profile -- -skipToIIS
    exit $LASTEXITCODE
} catch {
    Write-Error -ErrorAction Continue $_.Exception.Message
    exit 1
}
