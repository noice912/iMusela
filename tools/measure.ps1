param(
  # Process names to measure, without ".exe". Each is measured together with
  # every process it started (the app's WebView2 processes, for example).
  [string[]]$Names = @('app-name', 'AppleMusic'),
  [int]$Seconds = 60,
  [int]$Every = 5
)
# Measures running apps side by side: memory, processor and graphics-card use,
# averaged over a stretch of time. Start the apps and the music first.
#
#   powershell -File tools\measure.ps1
#
# "Memory" is the private working set, the number Task Manager shows.
$ErrorActionPreference = 'Stop'
$cores = [Environment]::ProcessorCount

function Get-Tree([int[]]$Roots) {
  $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId
  $ids = New-Object System.Collections.Generic.List[int]
  foreach ($r in $Roots) { if (-not $ids.Contains($r)) { $ids.Add($r) } }
  for ($i = 0; $i -lt $ids.Count; $i++) {
    foreach ($p in $all) { if ($p.ParentProcessId -eq $ids[$i] -and -not $ids.Contains([int]$p.ProcessId)) { $ids.Add([int]$p.ProcessId) } }
  }
  return $ids.ToArray()
}
function Get-Gpu([int[]]$Ids) {
  $total = 0.0
  $samples = (Get-Counter '\GPU Engine(*engtype_3D)\Utilization Percentage' -ErrorAction SilentlyContinue).CounterSamples
  foreach ($s in $samples) { foreach ($id in $Ids) { if ($s.InstanceName -like "pid_${id}_*") { $total += $s.CookedValue } } }
  return $total
}
function Read-App([string]$Name) {
  $roots = @(Get-Process -Name $Name -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
  if ($roots.Count -eq 0) { return $null }
  $ids = Get-Tree $roots
  $ps = @(Get-Process -Id $ids -ErrorAction SilentlyContinue)
  $perf = Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Property IDProcess, WorkingSetPrivate | Where-Object { $ids -contains [int]$_.IDProcess }
  return [pscustomobject]@{
    processes = $ps.Count
    memoryMB  = ($perf | Measure-Object WorkingSetPrivate -Sum).Sum / 1MB
    workingMB = ($ps | Measure-Object WorkingSet64 -Sum).Sum / 1MB
    commitMB  = ($ps | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
    cpuSec    = ($ps | Measure-Object CPU -Sum).Sum
    gpu       = Get-Gpu $ids
    at        = Get-Date
  }
}

$readings = @{}; foreach ($n in $Names) { $readings[$n] = New-Object System.Collections.Generic.List[object] }
$rounds = [Math]::Max(2, [int]($Seconds / $Every) + 1)
for ($i = 0; $i -lt $rounds; $i++) {
  foreach ($n in $Names) { $r = Read-App $n; if ($r) { $readings[$n].Add($r) } }
  if ($i -lt $rounds - 1) { Start-Sleep -Seconds $Every }
}

foreach ($n in $Names) {
  $list = $readings[$n]
  if ($list.Count -lt 2) { "${n}: not running"; continue }
  $first = $list[0]; $last = $list[$list.Count - 1]
  $span = ($last.at - $first.at).TotalSeconds
  $cpu = 100 * ($last.cpuSec - $first.cpuSec) / $span / $cores
  [pscustomobject]@{
    app                  = $n
    processes            = $last.processes
    memoryAvgMB          = [Math]::Round(($list | Measure-Object memoryMB -Average).Average, 1)
    memoryPeakMB         = [Math]::Round(($list | Measure-Object memoryMB -Maximum).Maximum, 1)
    workingSetSummedMB   = [Math]::Round(($list | Measure-Object workingMB -Average).Average, 1)
    committedMB          = [Math]::Round(($list | Measure-Object commitMB -Average).Average, 1)
    cpuPercentOfMachine  = [Math]::Round($cpu, 3)
    cpuPercentOfOneCore  = [Math]::Round($cpu * $cores, 2)
    gpu3dPercentAvg      = [Math]::Round(($list | Measure-Object gpu -Average).Average, 2)
    seconds              = [int]$span
  } | Format-List
}
