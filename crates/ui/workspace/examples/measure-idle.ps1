# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/11/23 11:00:33.158414
#+ Revised: 	2026/11/23 11:00:33.158414
# ------------------------------------------------------------------------------

# Idle cost of a cloaked window: CPU and context switches per second over 15 s, after 8 s to
# settle, with the terminal opened at a prompt through the test driver; the median of $Runs runs.
# The method behind the idle budget (docs/design-decisions.md, row 8).
param(
    [Parameter(Mandatory)] [string] $Exe,
    [string] $Label = (Split-Path $Exe -Leaf),
    [int] $Runs = 3,
    [switch] $NoTerminal
)

$scratch = Join-Path $env:TEMP ("orin-idle-" + [guid]::NewGuid())
$project = Join-Path $scratch 'project'
New-Item -ItemType Directory -Force $project | Out-Null
[IO.File]::WriteAllText((Join-Path $project 'README.md'), '# Idle')

# Context switches so far, summed over the process's live threads (raw cumulative counts).
function Get-Switches([int] $processId) {
    $threads = Get-CimInstance Win32_PerfRawData_PerfProc_Thread -Filter "IDProcess = $processId"
    ($threads | Measure-Object ContextSwitchesPersec -Sum).Sum
}

function Measure-Run([int] $run) {
    $settings = Join-Path $scratch "settings-$run.json"
    $info = New-Object System.Diagnostics.ProcessStartInfo $Exe
    $info.Arguments = "--test-driver --settings `"$settings`" --project `"$project`""
    $info.UseShellExecute = $false
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $process = [System.Diagnostics.Process]::Start($info)
    Start-Sleep -Seconds 3
    if (-not $NoTerminal) {
        $process.StandardInput.WriteLine('{"id":1,"command":"key","keys":"ctrl-`"}')
    }
    Start-Sleep -Seconds 5
    $process.Refresh()
    $cpu0 = $process.TotalProcessorTime
    $switches0 = Get-Switches $process.Id
    $started = Get-Date
    Start-Sleep -Seconds 15
    $process.Refresh()
    $elapsed = ((Get-Date) - $started).TotalMilliseconds
    $cpu = ($process.TotalProcessorTime - $cpu0).TotalMilliseconds / $elapsed * 100
    $switches = ((Get-Switches $process.Id) - $switches0) / ($elapsed / 1000)
    try { $process.StandardInput.WriteLine('{"id":2,"command":"quit"}') } catch {}
    if (-not $process.WaitForExit(5000)) { $process.Kill() }
    [pscustomobject]@{ Cpu = [math]::Round($cpu, 2); Switches = [math]::Round($switches, 1) }
}

$results = 1..$Runs | ForEach-Object { Measure-Run $_ }
# The shell Orin started may still be letting go of the project folder.
foreach ($attempt in 1..10) {
    try { Remove-Item -Recurse -Force $scratch -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 500 }
}
$middle = [int][math]::Floor($Runs / 2)
$cpu = ($results.Cpu | Sort-Object)[$middle]
$switches = ($results.Switches | Sort-Object)[$middle]
"{0}: CPU {1}% of one core (runs {2}); context switches {3}/s (runs {4})" -f $Label, $cpu, ($results.Cpu -join ' / '), $switches, ($results.Switches -join ' / ')
