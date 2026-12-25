<#
.SYNOPSIS
    Installs agy-statusline and/or cc-statusline from the agent-statusline workspace on Windows.

.DESCRIPTION
    Builds release binaries with Cargo (unless -SkipBuild is set), installs them with atomic
    replacement, preserves existing user configs, backs up any prior statusLine setting, and
    updates the agent's settings.json.

.EXAMPLE
    .\install.ps1
    .\install.ps1 -Agent claude -Mode Unattended -LocalBackend
    .\install.ps1 -Agent agy -Mode Unattended -Ascii
    .\install.ps1 -Agent all -Mode DryRun
#>
[CmdletBinding()]
param(
    [ValidateSet("auto", "agy", "claude", "all")]
    [string]$Agent = "auto",

    [ValidateSet("Interactive", "Unattended", "DryRun")]
    [string]$Mode = "Interactive",

    [int]$Refresh = 30,

    [switch]$Ascii,

    [switch]$LocalBackend,

    [switch]$ForceConfig,

    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"

function Write-SteLog {
    param([string]$Message)
    Write-Host "[STATUS] $Message"
}

function Resolve-TargetAgents {
    param([string]$Requested)

    $agyDir = Join-Path $env:USERPROFILE ".gemini\antigravity-cli"
    $claudeDir = if ($env:CLAUDE_CONFIG_DIR) { $env:CLAUDE_CONFIG_DIR } else { Join-Path $env:USERPROFILE ".claude" }

    switch ($Requested) {
        "agy"    { return @("agy") }
        "claude" { return @("claude") }
        "all"    { return @("agy", "claude") }
        "auto" {
            $detected = @()
            if (Test-Path -Path $agyDir) { $detected += "agy" }
            if (Test-Path -Path $claudeDir) { $detected += "claude" }
            if ($detected.Count -eq 0) {
                throw "No supported agent config directory found ($agyDir or $claudeDir). Pass -Agent agy, -Agent claude, or -Agent all."
            }
            return $detected
        }
    }
}

function Install-BinarySafely {
    param([string]$Source, [string]$Destination)

    $stagingFile = "$Destination.new"
    Copy-Item -Path $Source -Destination $stagingFile -Force

    if (-not (Test-Path -Path $Destination)) {
        Move-Item -Path $stagingFile -Destination $Destination -Force
        return
    }

    $backupFile = "$Destination.old"
    if (Test-Path -Path $backupFile) {
        Remove-Item -Path $backupFile -Force -ErrorAction SilentlyContinue
    }

    try {
        [System.IO.File]::Replace($stagingFile, $Destination, $backupFile, $true)
    } catch {
        Move-Item -Path $Destination -Destination $backupFile -Force -ErrorAction SilentlyContinue
        Move-Item -Path $stagingFile -Destination $Destination -Force -ErrorAction SilentlyContinue
        if (Test-Path -Path $stagingFile) {
            Remove-Item -Path $stagingFile -Force -ErrorAction SilentlyContinue
            throw "Cannot replace '$Destination' because the file is in use. Close the active CLI session and run this script again."
        }
    }

    Remove-Item -Path $backupFile -Force -ErrorAction SilentlyContinue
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
    if (-not (Test-Path -Path $Path)) {
        return [ordered]@{}
    }
    try {
        $raw = Get-Content -Path $Path -Raw -Encoding utf8
        if ([string]::IsNullOrWhiteSpace($raw)) {
            return [ordered]@{}
        }
        return ($raw | ConvertFrom-Json -AsHashtable)
    } catch {
        throw "Cannot parse JSON file '$Path': $($_.Exception.Message)"
    }
}

# Preflight checks
Write-SteLog "Start preflight checks."

if ($Refresh -lt 0) {
    throw "-Refresh must be 0 or greater."
}

$targets = Resolve-TargetAgents -Requested $Agent
Write-SteLog "Selected agents: $($targets -join ', ')"

if (-not $SkipBuild) {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "Cargo is not installed. Install Rust (https://rustup.rs) or run with -SkipBuild after building binaries."
    }
}

$repoRoot = $PSScriptRoot
$configFileName = if ($Ascii) { "ascii_statusline_config.json" } else { "statusline_config.json" }

# Validate existing settings files before making any changes
$agyDir = Join-Path $env:USERPROFILE ".gemini\antigravity-cli"
$claudeDir = if ($env:CLAUDE_CONFIG_DIR) { $env:CLAUDE_CONFIG_DIR } else { Join-Path $env:USERPROFILE ".claude" }

if ($targets -contains "agy") {
    $null = Read-JsonHashtable -Path (Join-Path $agyDir "settings.json")
}
if ($targets -contains "claude") {
    $null = Read-JsonHashtable -Path (Join-Path $claudeDir "settings.json")
}

Write-SteLog "Preflight checks passed."

if ($Mode -eq "Interactive") {
    $summary = "Install status line for [$($targets -join ', ')] (Mode: $Mode, Config: $configFileName"
    if ($LocalBackend -and ($targets -contains "claude")) { $summary += ", LocalBackend: enabled" }
    $summary += ")? (y/N)"
    $confirm = Read-Host $summary
    if ($confirm -ne "y" -and $confirm -ne "Y") {
        Write-SteLog "Operation stopped by user."
        return
    }
}

# Build requested binaries
$packages = @()
if ($targets -contains "agy") { $packages += "agy-statusline" }
if ($targets -contains "claude") { $packages += "cc-statusline" }

if ($Mode -eq "DryRun") {
    Write-SteLog "DRY RUN MODE: No files will change."
    if (-not $SkipBuild) {
        Write-SteLog "Action: cargo build --release $(($packages | ForEach-Object { "-p $_" }) -join ' ')"
    }
} elseif (-not $SkipBuild) {
    Write-SteLog "Build release binaries: $($packages -join ', ')."
    Push-Location $repoRoot
    try {
        $buildArgs = @("build", "--release", "--quiet")
        foreach ($pkg in $packages) {
            $buildArgs += "-p"
            $buildArgs += $pkg
        }
        & cargo @buildArgs
        if ($LASTEXITCODE -ne 0) {
            throw "Cargo build failed with exit code $LASTEXITCODE."
        }
    } finally {
        Pop-Location
    }
}

# Install Antigravity CLI statusline
if ($targets -contains "agy") {
    $localBin = Join-Path $repoRoot "target\release\agy-statusline.exe"
    $sourceConfig = Join-Path $repoRoot "crates\agy-statusline\$configFileName"
    $targetBin = Join-Path $agyDir "agy-statusline.exe"
    $targetConfig = Join-Path $agyDir "statusline_config.json"
    $previousPath = Join-Path $agyDir "previous_statusline.json"
    $settingsPath = Join-Path $agyDir "settings.json"

    $newStatusLine = [ordered]@{
        command = $targetBin
        enabled = $true
    }

    if ($Mode -eq "DryRun") {
        Write-SteLog "[agy] Action: Install binary $localBin -> $targetBin"
        if ($ForceConfig -or -not (Test-Path -Path $targetConfig)) {
            Write-SteLog "[agy] Action: Copy config $sourceConfig -> $targetConfig"
        } else {
            Write-SteLog "[agy] Action: Keep existing config at $targetConfig"
        }
        Write-SteLog "[agy] Action: Update statusLine in $settingsPath to:"
        Write-Host ($newStatusLine | ConvertTo-Json -Depth 5)
    } else {
        if (-not (Test-Path -Path $localBin)) {
            throw "Release binary not found at $localBin."
        }
        if (-not (Test-Path -Path $agyDir)) {
            New-Item -ItemType Directory -Path $agyDir -Force | Out-Null
        }

        Install-BinarySafely -Source $localBin -Destination $targetBin
        Write-SteLog "[agy] Installed binary to $targetBin."

        if ($ForceConfig -or -not (Test-Path -Path $targetConfig)) {
            Copy-Item -Path $sourceConfig -Destination $targetConfig -Force
            Write-SteLog "[agy] Installed config ($configFileName) to $targetConfig."
        } else {
            Write-SteLog "[agy] Preserved existing config at $targetConfig."
        }

        $settings = Read-JsonHashtable -Path $settingsPath
        if ($settings.Contains("statusLine") -and $settings["statusLine"] -is [System.Collections.IDictionary]) {
            if ($settings["statusLine"]["command"] -ne $targetBin) {
                Write-Utf8NoBom -Path $previousPath -Content ($settings["statusLine"] | ConvertTo-Json -Depth 10)
                Write-SteLog "[agy] Backed up previous statusLine to $previousPath."
            }
        }

        $settings["statusLine"] = $newStatusLine
        Write-Utf8NoBom -Path $settingsPath -Content ($settings | ConvertTo-Json -Depth 10)
        Write-SteLog "[agy] Updated $settingsPath."

        $smoke = "{}" | & $targetBin --print-title
        if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($smoke)) {
            throw "[agy] Smoke verification failed."
        }
        Write-SteLog "[agy] Smoke test passed: $smoke"
    }
}

# Install Claude Code statusline
if ($targets -contains "claude") {
    $localBin = Join-Path $repoRoot "target\release\cc-statusline.exe"
    $sourceConfig = Join-Path $repoRoot "crates\cc-statusline\$configFileName"
    $targetDir = Join-Path $claudeDir "cc-statusline"
    $targetBin = Join-Path $targetDir "cc-statusline.exe"
    $targetConfig = Join-Path $targetDir "statusline_config.json"
    $previousPath = Join-Path $targetDir "previous_statusline.json"
    $settingsPath = Join-Path $claudeDir "settings.json"
    $commandString = ($targetBin -replace '\\', '/')

    $newStatusLine = [ordered]@{
        type    = "command"
        command = $commandString
        padding = 0
    }
    if ($Refresh -gt 0) {
        $newStatusLine["refreshInterval"] = $Refresh
    }

    if ($Mode -eq "DryRun") {
        Write-SteLog "[claude] Action: Install binary $localBin -> $targetBin"
        if ($ForceConfig -or -not (Test-Path -Path $targetConfig)) {
            Write-SteLog "[claude] Action: Copy config $sourceConfig -> $targetConfig"
        } else {
            Write-SteLog "[claude] Action: Keep existing config at $targetConfig"
        }
        if ($LocalBackend) {
            Write-SteLog "[claude] Action: Set backend_metrics=true and hide_cost=true in $targetConfig"
        }
        Write-SteLog "[claude] Action: Update statusLine in $settingsPath to:"
        Write-Host ($newStatusLine | ConvertTo-Json -Depth 5)
    } else {
        if (-not (Test-Path -Path $localBin)) {
            throw "Release binary not found at $localBin."
        }
        if (-not (Test-Path -Path $targetDir)) {
            New-Item -ItemType Directory -Path $targetDir -Force | Out-Null
        }

        Install-BinarySafely -Source $localBin -Destination $targetBin
        Write-SteLog "[claude] Installed binary to $targetBin."

        if ($ForceConfig -or -not (Test-Path -Path $targetConfig)) {
            Copy-Item -Path $sourceConfig -Destination $targetConfig -Force
            Write-SteLog "[claude] Installed config ($configFileName) to $targetConfig."
        } else {
            Write-SteLog "[claude] Preserved existing config at $targetConfig."
        }

        if ($LocalBackend) {
            $ccCfg = Read-JsonHashtable -Path $targetConfig
            $ccCfg["backend_metrics"] = $true
            $ccCfg["hide_cost"] = $true
            Write-Utf8NoBom -Path $targetConfig -Content ($ccCfg | ConvertTo-Json -Depth 10)
            Write-SteLog "[claude] Enabled backend_metrics and hide_cost in $targetConfig."
        }

        $settings = Read-JsonHashtable -Path $settingsPath
        if ($settings.Contains("statusLine") -and $settings["statusLine"] -is [System.Collections.IDictionary]) {
            if ($settings["statusLine"]["command"] -ne $commandString) {
                Write-Utf8NoBom -Path $previousPath -Content ($settings["statusLine"] | ConvertTo-Json -Depth 10)
                Write-SteLog "[claude] Backed up previous statusLine to $previousPath."
            }
        }

        $settings["statusLine"] = $newStatusLine
        Write-Utf8NoBom -Path $settingsPath -Content ($settings | ConvertTo-Json -Depth 10)
        Write-SteLog "[claude] Updated $settingsPath."

        $smoke = "{}" | & $targetBin
        if ($LASTEXITCODE -ne 0) {
            throw "[claude] Smoke verification failed."
        }
        Write-SteLog "[claude] Smoke test passed."
    }
}

Write-SteLog "Installation complete."
