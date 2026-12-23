[CmdletBinding()]
param(
    [string]$Binary,
    [string]$OutputDirectory,
    [string]$Compiler,
    # Only for the installer test: an identity apart from a real installation's.
    [string]$AppId,
    [string]$AppName
)

$ErrorActionPreference = 'Stop'
$projectRoot = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
if (!$Binary) { $Binary = Join-Path $projectRoot 'target/release/orin.exe' }
if (!$OutputDirectory) { $OutputDirectory = Join-Path $projectRoot 'dist' }
$Binary = (Resolve-Path -LiteralPath $Binary).Path
# The installer wears the program's own icon, which the program's build script made beside it.
$icon = Get-ChildItem -Path (Join-Path (Split-Path $Binary) 'build/orin-*/out/orin.ico') -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime | Select-Object -Last 1
if (!$icon) { throw "No orin.ico in the build folder beside $Binary. Build Orin with Cargo first and pass the program where Cargo left it." }
# .NET resolves a relative path against the process's folder, which "cd" doesn't change.
$OutputDirectory = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)

if (!$Compiler) {
    $command = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($command) { $Compiler = $command.Source }
    else {
        $locations = @(
            "${env:ProgramFiles(x86)}/Inno Setup 6/ISCC.exe",
            "$env:ProgramFiles/Inno Setup 6/ISCC.exe",
            "$env:LOCALAPPDATA/Programs/Inno Setup 6/ISCC.exe"
        )
        $Compiler = $locations | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    }
}
if (!$Compiler) { throw 'Install Inno Setup 6 or pass -Compiler with the path to ISCC.exe.' }

Push-Location $projectRoot
try {
    $manifest = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Could not read the Cargo package version.' }
    $version = ($manifest.packages | Where-Object name -EQ 'orin').version
    if (!$version) { throw 'The orin package version is missing.' }
    $defines = @("/DAppVersion=$version", "/DAppBinary=$Binary", "/DAppIcon=$($icon.FullName)", "/DDistDir=$OutputDirectory")
    if ($AppId) { $defines += "/DAppId={{$AppId}" }
    if ($AppName) { $defines += "/DAppName=$AppName" }
    & $Compiler @defines (Join-Path $PSScriptRoot 'orin.iss')
    if ($LASTEXITCODE -ne 0) { throw 'Inno Setup compilation failed.' }
    $installer = Join-Path $OutputDirectory "orin-$version-windows-x86_64-setup.exe"
    if (!(Test-Path -LiteralPath $installer)) { throw 'The installer was not produced.' }
    Write-Output $installer
}
finally { Pop-Location }
