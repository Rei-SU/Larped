[CmdletBinding()]
param(
    [string]$GameDir,
    [ValidateSet('series-x', 'series-s')][string]$Profile = 'series-x',
    [ValidateSet(1024, 2048)][int]$SetShaderHeapMB,
    [Alias('SetupOnly')][switch]$Configure,
    [switch]$FrameGeneration
)

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$bin = Join-Path $root 'bin'
$exe = Join-Path $bin 'larp.exe'
$folderFile = Join-Path $root 'game-dir.txt'
$shaders = Join-Path $bin 'shader-replace'

function Resolve-GameDirectory([string]$Path) {
    if ([string]::IsNullOrWhiteSpace($Path)) { return }
    $folder = $Path.Trim().Trim('"')
    if (Test-Path -LiteralPath (Join-Path $folder 'game_scarlett_master.exe') -PathType Leaf) {
        (Resolve-Path -LiteralPath $folder).Path
    }
}

function Select-GameDirectory([string]$Previous) {
    Add-Type -AssemblyName System.Windows.Forms
    $dialog = New-Object System.Windows.Forms.FolderBrowserDialog
    try {
        $dialog.Description = 'Select the unpacked game folder containing game_scarlett_master.exe.'
        $dialog.ShowNewFolderButton = $false
        if ($Previous) { $dialog.SelectedPath = $Previous }
        if ($dialog.ShowDialog() -eq [Windows.Forms.DialogResult]::OK) {
            $dialog.SelectedPath
        }
    } finally {
        $dialog.Dispose()
    }
}

try {
    if (![Environment]::Is64BitProcess) { throw 'Use 64-bit Windows PowerShell.' }

    $previous = if (Test-Path -LiteralPath $folderFile -PathType Leaf) {
        Get-Content -LiteralPath $folderFile -TotalCount 1 -Encoding UTF8
    }
    if ($GameDir) {
        $game = Resolve-GameDirectory $GameDir
    } elseif ($Configure) {
        $selection = Select-GameDirectory (Resolve-GameDirectory $previous)
        if (!$selection) { exit 0 }
        $game = Resolve-GameDirectory $selection
    } else {
        $game = Resolve-GameDirectory $previous
    }
    if (!$game) { throw 'Run Configure.cmd and select the folder containing game_scarlett_master.exe.' }

    foreach ($path in @($exe, "$bin/D3D12/D3D12Core.dll", "$bin/dlss/nvngx_dlss.dll",
            "$bin/fsr/amd_fidelityfx_loader_dx12.dll", $shaders)) {
        if (!(Test-Path -LiteralPath $path)) { throw "Missing $path. Extract the complete Windows FULL ZIP." }
    }

    if ($GameDir -or $Configure) {
        [IO.File]::WriteAllText($folderFile, $game + [Environment]::NewLine, [Text.UTF8Encoding]::new($false))
    }
    if ($SetShaderHeapMB) {
        & $exe nv-profile --mb $SetShaderHeapMB
        if ($LASTEXITCODE -ne 0) { throw 'Setting the NVIDIA shader heap failed.' }
    }
    if ($Configure) {
        Write-Host "Game folder saved: $game"
        Write-Host 'Run Play.cmd or Play-DLSS-FG.cmd.'
        exit 0
    }

    $env:LARP_GAME_DIR = $game
    $env:LARP_CACHE_DIR = Join-Path $root 'cache'
    $env:LARP_PIPELINE_CACHE_DIR = Join-Path $env:LARP_CACHE_DIR 'pipelines'
    $env:LARP_DATA_DIR = Join-Path $root 'data'
    $env:LARP_SHADER_REPLACE = $shaders
    $env:LARP_DLSS_PATH = Join-Path $bin 'dlss'
    $env:LARP_FSR_PATH = Join-Path $bin 'fsr'
    Remove-Item Env:LARP_INPUT_SCRIPT -ErrorAction SilentlyContinue

    if ($FrameGeneration) {
        $env:LARP_STREAMLINE_DIR = Join-Path $bin 'streamline'
        $env:LARP_DLSSG_SM86_DIR = Join-Path $bin 'sm86'
        if (!(Test-Path -LiteralPath "$env:LARP_STREAMLINE_DIR/sl.interposer.dll") -or
            !(Test-Path -LiteralPath "$env:LARP_DLSSG_SM86_DIR/version.dll")) {
            throw 'Frame generation files are missing. Extract the complete Windows FULL ZIP.'
        }
        $env:LARP_UPSCALER = 'dlss'
        $env:LARP_FG_BACKEND = 'streamline'
        $env:LARP_FRAME_GENERATOR = 'dlss'
        $env:LARP_FRAME_GENERATION = '2x'
        $env:LARP_MFG_UNLOCKER = '0'
        $env:LARP_NO_MODS = '1'
        Remove-Item Env:LARP_MFG_UNLOCKER_DLL -ErrorAction SilentlyContinue
    } else {
        Remove-Item Env:LARP_DLSSG_SM86_DIR -ErrorAction SilentlyContinue
    }

    Set-Location -LiteralPath $root
    $tag = if ($FrameGeneration) { "$Profile, DLSS Frame Generation 2x" } else { $Profile }
    Write-Host "Starting Larped ($tag)..."
    & $exe run (Join-Path $game 'game_scarlett_master.exe') --execute --console $Profile -- -skipToIIS
    exit $LASTEXITCODE
} catch {
    Write-Error -ErrorAction Continue $_.Exception.Message
    exit 1
}
