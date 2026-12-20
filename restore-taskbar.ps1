# Run with powershell.exe -NoProfile -File .\restore-taskbar.ps1
$ErrorActionPreference = 'Stop'
$env:TEMP = Join-Path $PSScriptRoot '.tools\temp'
$env:TMP = $env:TEMP
[void][IO.Directory]::CreateDirectory($env:TEMP)
$signal = $null
if ([Threading.EventWaitHandle]::TryOpenExisting('Local\Nexoryn.RestoreTaskbar.v1', [ref]$signal)) {
    try { [void]$signal.Set() } finally { $signal.Dispose() }
    Start-Sleep -Milliseconds 350
}
if (-not ('NexorynRestore' -as [type])) {
    Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class NexorynRestore {
    [DllImport("user32.dll", CharSet=CharSet.Unicode)]
    static extern IntPtr FindWindowEx(IntPtr parent,IntPtr after,string name,string title);
    [DllImport("user32.dll")] static extern bool ShowWindowAsync(IntPtr hwnd,int mode);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    public static int Show(bool restore) {
        int visible = 0;
        foreach(string name in new[]{"Shell_TrayWnd","Shell_SecondaryTrayWnd"}){
            IntPtr h=IntPtr.Zero;
            while((h=FindWindowEx(IntPtr.Zero,h,name,null))!=IntPtr.Zero){
                if(IsWindowVisible(h))visible++;
                else if(restore)ShowWindowAsync(h,8);
            }
        }
        return visible;
    }
}
"@
}
[void][NexorynRestore]::Show($true)
Start-Sleep -Milliseconds 250
$count = [NexorynRestore]::Show($false)
if ($count -eq 0) { throw 'No visible Windows taskbar found. Check Explorer.' }
Write-Output "Visible Windows taskbars: $count"
