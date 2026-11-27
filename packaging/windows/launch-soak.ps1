# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/11/17 22:27:51.801489
#+ Revised: 	2026/11/26 15:30:47.004416
# ------------------------------------------------------------------------------

# Launch Orin many times in a row and catch the runs that end by themselves.
#
# Each run starts the given build with a project restored from a scratch settings file, waits
# up to -Seconds, then closes the window the way a user does. A run that ended before that is
# "short": its log (ORIN_LOG_DIR points each run at its own folder) is copied to -Out with its
# number, so the last lines say why. A short run whose log has no "orin::exit" or "orin::panic"
# line ended without Orin knowing, which needs native crash dumps to explain. A run that takes
# over 10 s to close after the window is closed is counted as slow and its log is kept too, as is
# one that closes with an exit code other than 0 or a panic in its log.
#
# The window is shown, as for a user: run this when nobody is using the machine.

param(
    [Parameter(Mandatory)] [string] $Executable,
    [Parameter(Mandatory)] [string] $Project,
    [int] $Runs = 30,
    [int] $Seconds = 20,
    [string] $Out = (Join-Path $env:LOCALAPPDATA "orin-soak")
)

$ErrorActionPreference = "Stop"
# .NET resolves a relative path against the process's folder, which "cd" doesn't change.
$Out = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Out)

function New-SoakSettings([string] $Folder, [string] $ProjectPath) {
    $settings = @{ schema_version = 3; project = $ProjectPath } | ConvertTo-Json
    $path = Join-Path $Folder "settings.json"
    # Windows PowerShell's "-Encoding utf8" adds a byte order mark; write plain UTF-8 like Orin does.
    [System.IO.File]::WriteAllText($path, $settings, (New-Object System.Text.UTF8Encoding $false))
    $path
}

# Closes the window like a user and returns the seconds the process took to end. A process
# still there after 10 s is ended by force; one already exiting may refuse that, so wait for it.
function Stop-Gently([System.Diagnostics.Process] $Process) {
    if ($Process.HasExited) { return 0 }
    $asked = Get-Date
    [void] $Process.CloseMainWindow()
    if (-not $Process.WaitForExit(10000)) {
        Write-Warning "Run did not close within 10 s; stopping it"
        try { $Process.Kill() } catch { Write-Warning "Could not stop it ($($_.Exception.Message)); waiting" }
        $Process.WaitForExit()
    }
    ((Get-Date) - $asked).TotalSeconds
}

function Test-Explained([string] $Log) {
    if (-not (Test-Path $Log)) { return $false }
    $text = Get-Content -Raw -Path $Log
    $text -match '"orin::exit"' -or $text -match '"orin::panic"'
}

function Test-Panicked([string] $Log) {
    (Test-Path $Log) -and ((Get-Content -Raw -Path $Log) -match '"orin::panic"')
}

New-Item -ItemType Directory -Force -Path $Out | Out-Null
# A run folder that is already there holds someone's files: the script refuses to reuse it, so it
# only ever removes the folders it made.
foreach ($run in 1..$Runs) {
    $existing = Join-Path $Out "run-$run"
    if (Test-Path -LiteralPath $existing) {
        throw "Run folder already exists: $existing. Pass an empty -Out folder."
    }
}
$short = 0
$unexplained = 0
$slow = 0
$failed = 0
$previousLogFolder = $env:ORIN_LOG_DIR
try {
    foreach ($run in 1..$Runs) {
        $folder = Join-Path $Out "run-$run"
        New-Item -ItemType Directory -Path $folder | Out-Null
        $settings = New-SoakSettings $folder $Project
        $env:ORIN_LOG_DIR = Join-Path $folder "logs"
        $started = Get-Date
        $process = Start-Process -FilePath $Executable -ArgumentList @("--settings", "`"$settings`"") -PassThru
        $ended = $process.WaitForExit($Seconds * 1000)
        $lasted = ((Get-Date) - $started).TotalSeconds
        if ($ended) {
            $short++
            $log = Join-Path $env:ORIN_LOG_DIR "orin.log"
            if (-not (Test-Explained $log)) { $unexplained++ }
            Write-Output ("Run {0}: ended by itself after {1:N1} s, exit code {2}; log in {3}" -f $run, $lasted, $process.ExitCode, $folder)
        } else {
            $closing = Stop-Gently $process
            if ($closing -gt 10) {
                $slow++
                Write-Output ("Run {0}: took {1:N1} s to close; log in {2}" -f $run, $closing, $folder)
            } elseif ($process.ExitCode -ne 0 -or (Test-Panicked (Join-Path $env:ORIN_LOG_DIR "orin.log"))) {
                # A crash while closing, or one just after the wait, ends quickly too.
                $failed++
                Write-Output ("Run {0}: closed with exit code {1} or a panic; log in {2}" -f $run, $process.ExitCode, $folder)
            } else {
                Remove-Item -Recurse -Force -Path $folder
            }
        }
    }
}
finally { $env:ORIN_LOG_DIR = $previousLogFolder }
Write-Output "Runs: $Runs; ended early: $short; with no exit or panic line: $unexplained; slow to close: $slow; failed while closing: $failed"
