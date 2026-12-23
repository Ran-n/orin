[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Installer,
    # What the installer was built with; the defaults are a release installer's.
    [string]$AppId = 'A79D4647-CB82-4B48-90B2-18D32F8A43C5',
    [string]$AppName = 'Orin'
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$Installer = (Resolve-Path -LiteralPath $Installer).Path
$projectRoot = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$registryPath = 'HKCU:/Software/Microsoft/Windows/CurrentVersion/Uninstall/{' + $AppId + '}_is1'
$startShortcut = Join-Path ([Environment]::GetFolderPath('Programs')) "$AppName.lnk"
$desktopShortcut = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) "$AppName.lnk"
foreach ($existing in @($registryPath, $startShortcut, $desktopShortcut)) {
    if (Test-Path -LiteralPath $existing) { throw "An existing Orin installation or shortcut prevents this test: $existing. Build and test with -AppId and -AppName of their own to run beside it." }
}
$targetDirectory = (Resolve-Path (Join-Path $projectRoot 'target')).Path
$scratch = Join-Path $targetDirectory ('installer-smoke-' + [guid]::NewGuid().ToString('N'))
$appDirectory = Join-Path $scratch 'app'
New-Item -ItemType Directory -Path $scratch | Out-Null
# The installed Orin is started below; its log belongs here, not in the user's data folder.
$previousLogFolder = $env:ORIN_LOG_DIR
$env:ORIN_LOG_DIR = Join-Path $scratch 'logs'

function Invoke-SetupProcess([string]$Program, [string[]]$Options) {
    $process = Start-Process -FilePath $Program -ArgumentList $Options -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "$Program failed with exit code $($process.ExitCode)." }
}

# The icon Explorer shows for a program, as text that can be compared.
function Get-ProgramIcon([string]$Program) {
    $icon = [Drawing.Icon]::ExtractAssociatedIcon($Program)
    $picture = $icon.ToBitmap()
    $bytes = New-Object IO.MemoryStream
    try {
        $picture.Save($bytes, [Drawing.Imaging.ImageFormat]::Png)
        [Convert]::ToBase64String($bytes.ToArray())
    }
    finally { $bytes.Dispose(); $picture.Dispose(); $icon.Dispose() }
}

# An in-app update swaps the binary and leaves the registration behind; the installed Orin
# corrects it when it starts. Make the registration stale, as after such an update, and start it.
function Test-VersionShownAfterUpdate([string]$App, [string]$Version) {
    Set-ItemProperty -LiteralPath $registryPath -Name DisplayVersion -Value '0.0.1'
    Set-ItemProperty -LiteralPath $registryPath -Name DisplayName -Value "$AppName version 0.0.1"
    $options = @('--test-driver', '--settings', ('"' + (Join-Path $scratch 'settings.json') + '"'))
    $process = Start-Process -FilePath $App -ArgumentList $options -PassThru
    try {
        $deadline = (Get-Date).AddSeconds(60)
        while ((Get-ItemProperty -LiteralPath $registryPath).DisplayVersion -ne $Version) {
            if ($process.HasExited) { throw "The installed Orin exited ($($process.ExitCode)) before correcting the version Windows shows." }
            if ((Get-Date) -gt $deadline) {
                throw 'The installed Orin did not correct the version Windows shows. An installer built with -AppId needs a binary built with the same ORIN_INSTALLER_APP_ID.'
            }
            Start-Sleep -Milliseconds 200
        }
        if ((Get-ItemProperty -LiteralPath $registryPath).DisplayName -ne $AppName) { throw 'The name Windows shows still carries a version.' }
    }
    finally {
        if (!$process.HasExited) { Stop-Process -Id $process.Id -Force }
        $process.WaitForExit()
    }
}

# What an update that was stopped half-way leaves beside the program; uninstalling has to delete it.
function Add-UpdateLeftovers {
    $letters = 'a' * 32
    $names = @('orin.orin-update-backup-aB3dE9.exe') + @('relocated', 'temp', 'selfdelete' | ForEach-Object { ".orin.$letters.__${_}__.exe" })
    foreach ($name in $names) { New-Item -ItemType File -Path (Join-Path $appDirectory $name) | Out-Null }
}

# Undoes the installation and the scratch folder, each step even when another fails, and returns
# what went wrong.
function Remove-TestInstallation {
    $uninstaller = Join-Path $appDirectory 'unins000.exe'
    if (Test-Path -LiteralPath $uninstaller) {
        try { Invoke-SetupProcess $uninstaller @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') }
        catch { "The uninstaller failed: $_" }
    }
    foreach ($remaining in @($registryPath, $startShortcut, $desktopShortcut, $appDirectory)) {
        if (Test-Path -LiteralPath $remaining) { "Uninstall left a resource behind: $remaining" }
    }
    $resolvedScratch = (Resolve-Path -LiteralPath $scratch).Path
    if ([IO.Path]::GetDirectoryName($resolvedScratch) -ne $targetDirectory) {
        return "Refusing to remove a scratch directory outside this project's target directory: $resolvedScratch"
    }
    try { Remove-Item -LiteralPath $resolvedScratch -Recurse -Force }
    catch { "The scratch directory could not be removed: $_" }
}

$failure = $null
try {
    $arguments = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/TASKS=desktopicon', ('/DIR="' + $appDirectory + '"'))
    Invoke-SetupProcess $Installer $arguments
    $app = Join-Path $appDirectory 'orin.exe'
    if (!(Test-Path -LiteralPath $app)) { throw 'The installed executable is missing.' }
    if ((Get-ProgramIcon $Installer) -ne (Get-ProgramIcon $app)) { throw "The installer doesn't have Orin's icon." }
    $registration = Get-ItemProperty -LiteralPath $registryPath
    if ($registration.DisplayName -ne $AppName) { throw 'Uninstall registration is incorrect.' }
    $shell = New-Object -ComObject WScript.Shell
    foreach ($shortcut in @($startShortcut, $desktopShortcut)) {
        if (!(Test-Path -LiteralPath $shortcut)) { throw "Shortcut is missing: $shortcut" }
        if ($shell.CreateShortcut($shortcut).TargetPath -ne $app) { throw "Shortcut target is incorrect: $shortcut" }
    }
    $output = Join-Path $scratch 'version.txt'
    $process = Start-Process -FilePath $app -ArgumentList '--version' -RedirectStandardOutput $output -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw 'The installed executable failed.' }
    if ((Get-Content -LiteralPath $output -Raw).Trim() -ne "Orin $($registration.DisplayVersion)") {
        throw 'The installer and installed executable versions disagree.'
    }
    Test-VersionShownAfterUpdate $app $registration.DisplayVersion
    Invoke-SetupProcess $Installer $arguments
    Add-UpdateLeftovers
    Write-Output 'PASS: install, installer icon, both shortcuts, uninstall registration, installed version, version shown after an update, reinstall'
}
catch { $failure = $_ }
finally { $env:ORIN_LOG_DIR = $previousLogFolder }

$problems = @(Remove-TestInstallation)
# The failure that came first says what is wrong; what cleaning up met is often only its consequence.
if ($failure) {
    foreach ($problem in $problems) { Write-Warning $problem }
    throw $failure
}
if ($problems) { throw ($problems -join [Environment]::NewLine) }
Write-Output 'PASS: uninstall removed files, what updates left, both shortcuts, and registration'
