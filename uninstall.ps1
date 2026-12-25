<#
.SYNOPSIS
    Uninstalls agy-statusline and/or cc-statusline on Windows and restores previous statusLine settings.

.EXAMPLE
    .\uninstall.ps1
    .\uninstall.ps1 -Agent claude -Mode Unattended
    .\uninstall.ps1 -Agent all -Mode DryRun -Purge
#>
[CmdletBinding()]
param(
    [ValidateSet("auto", "agy", "claude", "all")]
    [string]$Agent = "auto",

    [ValidateSet("Interactive", "Unattended", "DryRun")]
    [string]$Mode = "Interactive",

    [switch]$Purge
)

$ErrorActionPreference = "Stop"

function Write-SteLog {
    param([string]$Message)
    Write-Host "[STATUS] $Message"
}

function Write-Utf8NoBom {
    param([string]$Path, [string]$Content)
    $tmp = "$Path.agent-statusline.tmp"
    $utf8NoBom = [System.Text.UTF8Encoding]::new($false)
    [System.IO.File]::WriteAllText($tmp, $Content, $utf8NoBom)
    Move-Item -Path $tmp -Destination $Path -Force
}

function Read-JsonHashtable {
    param([string]$Path)
    $raw = Get-Content -Path $Path -Raw -Encoding utf8
    if ([string]::IsNullOrWhiteSpace($raw)) {
        return [ordered]@{}
    }
    return ($raw | ConvertFrom-Json -AsHashtable)
}

$agyDir = Join-Path $env:USERPROFILE ".gemini\antigravity-cli"
$claudeDir = if ($env:CLAUDE_CONFIG_DIR) { $env:CLAUDE_CONFIG_DIR } else { Join-Path $env:USERPROFILE ".claude" }

$targets = switch ($Agent) {
    "agy"    { @("agy") }
    "claude" { @("claude") }
    "all"    { @("agy", "claude") }
    "auto" {
        $detected = @()
        if (Test-Path -Path (Join-Path $agyDir "agy-statusline.exe")) { $detected += "agy" }
        if (Test-Path -Path (Join-Path $claudeDir "cc-statusline\cc-statusline.exe")) { $detected += "claude" }
        if ($detected.Count -eq 0) {
            Write-SteLog "No installed agent-statusline binaries found."
            return
        }
        $detected
    }
}

Write-SteLog "Selected agents for uninstall: $($targets -join ', ')"

if ($Mode -eq "Interactive") {
    $confirm = Read-Host "Uninstall status line for [$($targets -join ', ')]? (y/N)"
    if ($confirm -ne "y" -and $confirm -ne "Y") {
        Write-SteLog "Operation stopped by user."
        return
    }
}

if ($targets -contains "agy") {
    $targetBin = Join-Path $agyDir "agy-statusline.exe"
    $targetConfig = Join-Path $agyDir "statusline_config.json"
    $previousPath = Join-Path $agyDir "previous_statusline.json"
    $settingsPath = Join-Path $agyDir "settings.json"

    if ($Mode -eq "DryRun") {
        Write-SteLog "[agy] DRY RUN: Restore or disable statusLine in $settingsPath."
        Write-SteLog "[agy] DRY RUN: Remove $targetBin."
        if ($Purge) { Write-SteLog "[agy] DRY RUN: Remove $targetConfig." }
    } else {
        if (Test-Path -Path $settingsPath) {
            $settings = Read-JsonHashtable -Path $settingsPath
            if ($settings.Contains("statusLine") -and $settings["statusLine"] -is [System.Collections.IDictionary] -and $settings["statusLine"]["command"] -eq $targetBin) {
                if (Test-Path -Path $previousPath) {
                    $settings["statusLine"] = Read-JsonHashtable -Path $previousPath
                    Write-SteLog "[agy] Restored previous statusLine configuration."
                } else {
                    $settings["statusLine"]["enabled"] = $false
                    Write-SteLog "[agy] Disabled statusLine in $settingsPath."
                }
                Write-Utf8NoBom -Path $settingsPath -Content ($settings | ConvertTo-Json -Depth 10)
            }
        }
        if (Test-Path -Path $targetBin) { Remove-Item -Path $targetBin -Force; Write-SteLog "[agy] Removed $targetBin." }
        if (Test-Path -Path $previousPath) { Remove-Item -Path $previousPath -Force }
        if ($Purge -and (Test-Path -Path $targetConfig)) {
            Remove-Item -Path $targetConfig -Force
            Write-SteLog "[agy] Removed $targetConfig."
        }
    }
}

if ($targets -contains "claude") {
    $targetDir = Join-Path $claudeDir "cc-statusline"
    $targetBin = Join-Path $targetDir "cc-statusline.exe"
    $targetConfig = Join-Path $targetDir "statusline_config.json"
    $previousPath = Join-Path $targetDir "previous_statusline.json"
    $settingsPath = Join-Path $claudeDir "settings.json"
    $commandString = ($targetBin -replace '\\', '/')

    if ($Mode -eq "DryRun") {
        Write-SteLog "[claude] DRY RUN: Restore or remove statusLine in $settingsPath."
        Write-SteLog "[claude] DRY RUN: Remove $targetBin."
        if ($Purge) { Write-SteLog "[claude] DRY RUN: Remove $targetDir." }
    } else {
        if (Test-Path -Path $settingsPath) {
            $settings = Read-JsonHashtable -Path $settingsPath
            if ($settings.Contains("statusLine") -and $settings["statusLine"] -is [System.Collections.IDictionary] -and $settings["statusLine"]["command"] -eq $commandString) {
                if (Test-Path -Path $previousPath) {
                    $settings["statusLine"] = Read-JsonHashtable -Path $previousPath
                    Write-SteLog "[claude] Restored previous statusLine configuration."
                } else {
                    $settings.Remove("statusLine")
                    Write-SteLog "[claude] Removed statusLine from $settingsPath."
                }
                Write-Utf8NoBom -Path $settingsPath -Content ($settings | ConvertTo-Json -Depth 10)
            }
        }
        if (Test-Path -Path $targetBin) { Remove-Item -Path $targetBin -Force; Write-SteLog "[claude] Removed $targetBin." }
        if (Test-Path -Path $previousPath) { Remove-Item -Path $previousPath -Force }
        if ($Purge) {
            if (Test-Path -Path $targetConfig) { Remove-Item -Path $targetConfig -Force }
            if (Test-Path -Path $targetDir) { Remove-Item -Path $targetDir -Recurse -Force -ErrorAction SilentlyContinue }
            Write-SteLog "[claude] Removed $targetDir."
        } else {
            Write-SteLog "[claude] Preserved config at $targetConfig (use -Purge to delete)."
        }
    }
}

Write-SteLog "Uninstallation complete."
