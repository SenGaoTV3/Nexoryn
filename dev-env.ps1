# Dot-source from PowerShell. All settings apply only to this process and its children.
if ([IO.Path]::GetPathRoot($PSScriptRoot) -ne 'D:\') {
    throw 'Nexoryn requires a project directory on D:.'
}
$tools = Join-Path $PSScriptRoot '.tools'
$env:CARGO_HOME = Join-Path $tools 'cargo'
$env:RUSTUP_HOME = Join-Path $tools 'rust'
$env:npm_config_cache = Join-Path $tools 'npm'
$env:TEMP = Join-Path $tools 'temp'
$env:TMP = $env:TEMP
$env:TMPDIR = $env:TEMP
$env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot 'Nexoryn\target'
$env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $PSScriptRoot 'Data\WebView2'
foreach ($dir in @($env:CARGO_HOME, $env:RUSTUP_HOME, $env:npm_config_cache,
    $env:TEMP, $env:CARGO_TARGET_DIR, $env:WEBVIEW2_USER_DATA_FOLDER)) {
    [void][IO.Directory]::CreateDirectory($dir)
}
$bin = Join-Path $env:CARGO_HOME 'bin'
if (($env:Path -split ';')[0] -ne $bin) { $env:Path = "$bin;$env:Path" }

