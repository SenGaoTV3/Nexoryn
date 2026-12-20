param([string]$Name='release',[int]$Seconds=15,[int]$Warmup=0,[int]$Rounds=1,[int]$Pause=0,[int]$RootId=0)
. "$PSScriptRoot/dev-env.ps1"
$ErrorActionPreference='Stop'
$root=if($RootId){Get-Process -Id $RootId}else{Get-Process nexoryn | Where-Object {$_.Path -like "$PSScriptRoot\*"}|Select-Object -First 1}
if(!$root){throw 'Nexoryn chưa mở'}
function Get-TreeIds {
  $rows=Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe' OR Name='nexoryn-guard.exe'" -Property ProcessId,ParentProcessId,CommandLine,Name
  $ids=@($root.Id)
  do{
    $extra=@($rows|Where-Object {$_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids}|ForEach-Object {$_.ProcessId})
    $ids+=$extra
  }while($extra.Count)
  $script:renderers=@($rows|Where-Object {$_.ProcessId -in $ids -and $_.CommandLine -match '--type=renderer'}).Count
  $ids
}
Start-Sleep -Seconds $Warmup
for($round=0;$round -lt $Rounds;$round++){
  if($round){Start-Sleep -Seconds $Pause}
  if($root.HasExited){break}
  $ids=Get-TreeIds
  $before=@{}
  foreach($p in (Get-Process -Id $ids -ErrorAction SilentlyContinue)){$before[$p.Id]=$p.CPU}
  $clock=[Diagnostics.Stopwatch]::StartNew()
  Start-Sleep -Seconds $Seconds
  $ps=Get-Process -Id $ids -ErrorAction SilentlyContinue
  $elapsed=$clock.Elapsed.TotalSeconds
  $counters=Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter "Name LIKE 'nexoryn%' OR Name LIKE 'msedgewebview2%'" |Where-Object {$_.IDProcess -in $ids}
  $gpu=$null
  try{$gpu=(Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine -Property Name,UtilizationPercentage|Where-Object {$_.Name -match '^pid_(\d+)_' -and ([int]$Matches[1] -in $ids)}|Measure-Object UtilizationPercentage -Sum).Sum}catch{}
  $stable=(@(Compare-Object $ids (Get-TreeIds)).Count -eq 0)
  foreach($group in 'app','web','total'){
    $items=@($ps|Where-Object {$group -eq 'total' -or (($_.ProcessName -eq 'msedgewebview2') -eq ($group -eq 'web'))})
    $cpu=0;foreach($i in $items){if($before.ContainsKey($i.Id) -and $i.CPU -ge $before[$i.Id]){$cpu+=$i.CPU-$before[$i.Id]}else{$stable=$false}}
    $row=[pscustomobject]@{
      label=$Name;time=(Get-Date -Format s);run=$round;group=$group;stable=$stable;seconds=$Seconds
      privateWS=[math]::Round(($counters|Where-Object {$_.IDProcess -in $items.Id}|Measure-Object WorkingSetPrivate -Sum).Sum/1MB,2)
      commit=[math]::Round(($items|Measure-Object PrivateMemorySize64 -Sum).Sum/1MB,2)
      cpu=[math]::Round(100*$cpu/([Environment]::ProcessorCount*$elapsed),3)
      processes=$items.Count;renderers=$renderers;threads=$items.Threads.Count
      handles=($items|Measure-Object HandleCount -Sum).Sum;gpuSample=if($group -eq 'total'){$gpu}
    }
    for($retry=0;$retry -lt 10;$retry++){
       try{$row |Export-Csv -LiteralPath "$PSScriptRoot\.tools\obsidian-measure.csv" -Append -NoTypeInformation;break}
       catch [System.IO.IOException]{if($retry -eq 9){throw};Start-Sleep -Milliseconds 250}
    }
    if($group -eq 'total'){$row|ConvertTo-Json -Compress}
  }
}
