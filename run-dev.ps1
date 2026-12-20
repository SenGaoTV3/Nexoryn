[CmdletBinding()]
param([switch]$Check, [switch]$Build)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\dev-env.ps1"

function Invoke-ProjectTool([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed with code $LASTEXITCODE" }
}

Push-Location (Join-Path $PSScriptRoot 'Nexoryn')
try {
    $cargo = Join-Path $env:CARGO_HOME 'bin\cargo.exe'
    if (!(Test-Path -LiteralPath $cargo)) {
        $installer = Join-Path $tools 'rustup-init.exe'
        if (!(Test-Path -LiteralPath $installer)) {
            throw 'Place the official x86_64 Windows rustup-init.exe in .tools first.'
        }
        Invoke-ProjectTool $installer @('-y','--no-modify-path','--profile','minimal')
    }
    if (!(Test-Path 'node_modules\.bin\esbuild.cmd') -or !(Test-Path 'node_modules\.bin\tsc.cmd')) {
        Invoke-ProjectTool 'npm.cmd' @('ci','--no-fund','--no-audit')
    }
    Invoke-ProjectTool 'npm.cmd' @('run','build')
    $mode = if ($Check) {'check'} elseif ($Build) {'build'} else {'run'}
    if ($mode -eq 'run') {
        Invoke-ProjectTool $cargo @('build','--bin','nexoryn-guard','--locked','--manifest-path','src-tauri\Cargo.toml')
    }
    Invoke-ProjectTool $cargo @($mode,'--locked','--manifest-path','src-tauri\Cargo.toml')
} finally {
    Pop-Location
}
