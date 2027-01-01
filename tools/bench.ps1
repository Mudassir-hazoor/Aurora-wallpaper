param(
    [ValidateRange(1, 20)]
    [int]$Runs = 5,

    [ValidateSet("PluggedIn", "Battery", "Both")]
    [string]$PowerMode = "Both",

    [string]$OutputDir = ".\bench-results"
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null

$timestamp = Get-Date -Format "yyyyMMdd-HHmmss"
$csvPath = Join-Path $OutputDir "aurora-reference-$timestamp.csv"
$rows = New-Object System.Collections.Generic.List[object]

$presentMon = Get-Command PresentMon -ErrorAction SilentlyContinue
$liteWallpaper = Get-ItemProperty `
    "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*" `
    "HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*" `
    "HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*" `
    -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayName -match "Lite Wallpaper" }

$exeCandidates = @(
    "$env:LOCALAPPDATA\Programs\LiteWallpaper\LiteWallpaper.exe",
    "$env:LOCALAPPDATA\LiteWallpaper\LiteWallpaper.exe"
)
$referenceExe = $exeCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1

if (-not $referenceExe) {
    throw "Lite Wallpaper executable was not found. It must be installed for this benchmark."
}

$version = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($referenceExe).FileVersion
$computer = Get-CimInstance Win32_ComputerSystem
$cpu = Get-CimInstance Win32_Processor
$os = Get-CimInstance Win32_OperatingSystem
$battery = Get-CimInstance Win32_Battery

function Get-ProcessLiteWallpaper {
    Get-Process -ErrorAction SilentlyContinue |
        Where-Object { $_.ProcessName -match "LiteWallpaper" } |
        ForEach-Object {
            [pscustomobject]@{
                ProcessName = $_.ProcessName
                PrivateMemorySize64 = $_.PrivateMemorySize64
                WorkingSet64 = $_.WorkingSet64
                CPU = $_.CPU
            }
        }
}

$metadata = [ordered]@{
    Timestamp = (Get-Date).ToString("o")
    Runs = $Runs
    PowerMode = $PowerMode
    ReferenceVersion = $version
    ReferenceExe = $referenceExe
    WindowsCaption = $os.Caption
    WindowsBuild = $os.BuildNumber
    WindowsArchitecture = $os.OSArchitecture
    CPU = ($cpu | Select-Object -First 1 -ExpandProperty Name)
    RAM_GB = [math]::Round($computer.TotalPhysicalMemory / 1GB, 1)
    BatteryPresent = [bool]$battery
    PresentMonAvailable = [bool]$presentMon
}

$metadata | ConvertTo-Json -Depth 4 | Set-Content -Encoding UTF8 `
    (Join-Path $OutputDir "aurora-reference-$timestamp.json")

for ($run = 1; $run -le $Runs; $run++) {
    $before = Get-ProcessLiteWallpaper
    $started = Get-Date
    Start-Process -FilePath $referenceExe -PassThru | Out-Null

    Start-Sleep -Seconds 3
    $processes = Get-ProcessLiteWallpaper
    $elapsed = [math]::Round(((Get-Date) - $started).TotalMilliseconds)

    $row = [pscustomobject]@{
        Run = $run
        PowerMode = $PowerMode
        StartMilliseconds = $elapsed
        ReferenceVersion = $version
        PrivateBytes = ($processes | Measure-Object PrivateMemorySize64 -Sum).Sum
        WorkingSetBytes = ($processes | Measure-Object WorkingSet64 -Sum).Sum
        ProcessCount = $processes.Count
        PresentMonAvailable = [bool]$presentMon
        MeasurementStatus = "UNVERIFIED"
    }
    $rows.Add($row)

    if ($before) {
        # This script never closes or changes Lite Wallpaper settings.
        # Stop by hand before each run when the same desktop state is required.
    }
}

$rows | Export-Csv -Path $csvPath -NoTypeInformation -Encoding UTF8
Write-Host "Benchmark metadata and measurements written to $OutputDir"
Write-Host "Rows marked UNVERIFIED until the 5-run study is manually checked."
