# Run the opt-in WebView lifecycle test in its own D:\ profile. No shell registrations.
param([ValidateSet('cycles','services')][string]$Case='cycles',[switch]$Candidate)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/dev-env.ps1"
$exe=Join-Path $PSScriptRoot 'Nexoryn/target/release/nexoryn.exe'
if($Candidate){$exe=Join-Path $PSScriptRoot 'Nexoryn/target/obsidian/release/nexoryn-lab.exe'}
$log=Join-Path $PSScriptRoot "BenchData/$Case.txt"
$old=$env:NEXORYN_TEST
try{
    $env:NEXORYN_TEST="obsidian-$Case"
    $bench=Start-Process -FilePath $exe -PassThru -WindowStyle Hidden
}finally{
    $env:NEXORYN_TEST=$old
}
function Wait-NexorynRecord([string]$Record){
    $time=[Diagnostics.Stopwatch]::StartNew()
    do {
        if($bench.HasExited -or $time.Elapsed.TotalSeconds -gt 70){throw "Bench stopped or timed out at $Record"}
        Start-Sleep -Milliseconds 500
    }until((Test-Path $log) -and (Get-Content $log -Tail 1) -like "$Record *")
}
$measure=Join-Path $PSScriptRoot 'measure.ps1'
if($Case -eq 'services'){
    $i=0
    foreach($svc in 'youtube','discord','facebook','messenger'){
        $i++
        Wait-NexorynRecord "open $i"
        & $measure "test-$svc" 12 7 -RootId $bench.Id
        Wait-NexorynRecord "close $i"
        & $measure "after-$svc" 9 4 -RootId $bench.Id
    }
}else{
    & $measure cycles 3 2 90 1 -RootId $bench.Id
}
if(!$bench.WaitForExit(180000)){throw 'Bench did not finish within expected time'}
$lines=@(Get-Content -LiteralPath $log)
$first=[array]::LastIndexOf([string[]]$lines,"start $($bench.Id)")
if($first -lt 0){throw "No record for process $($bench.Id)"}
$session=$lines[$first..($lines.Length-1)]
$expect=if($Case -eq 'cycles'){120}else{4}
$passed=@($session | Where-Object {$_ -match 'opened=true ready=true closed=true$'}).Count
if($passed -ne $expect -or $session[-1] -ne 'done'){throw "$passed/$expect. Check $log"}
"$passed/$expect. Log $log"
