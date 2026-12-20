param(
    [int]$CX = -1,
    [int]$CY = -1,
    [int]$MoveX = -99999,
    [int]$MoveY = -99999,
    [switch]$Double,
    [switch]$Right,
    [int]$Wheel = 0,
    [string]$Keys = "",
    [string]$Paste = "",
    [switch]$Send,
    [int]$SendX = 1244,
    [int]$SendY = 686,
    [int]$DelayMs = 250,
    [switch]$NoActivate,
    [string]$ProcessName = "netassistant"
)

# 截图期间的输入注入工具：坐标一律按 NetAssistant「客户区」计（左上角 = 0,0），运行时换算成屏幕坐标。
# 顺序固定：激活窗口 → 移动 → 点击 → 滚轮 → 快捷键 → 粘贴 → 点发送。
# 示例：
#   pwsh -File scripts/na-input.ps1 -CX 40 -CY 172
#   pwsh -File scripts/na-input.ps1 -CX 600 -CY 300 -Right
#   pwsh -File scripts/na-input.ps1 -CX 520 -CY 400 -Wheel -3
#   pwsh -File scripts/na-input.ps1 -CX 700 -CY 560 -Paste '{"dev":"SN-0001"}' -Send
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class NaInputWin32 {
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, uint d, IntPtr e);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr h);
}
"@

$proc = Get-Process -Name $ProcessName -ErrorAction SilentlyContinue |
    Where-Object { $_.MainWindowHandle -ne 0 } |
    Select-Object -First 1
if (-not $proc) { throw "找不到窗口：进程 $ProcessName 未运行或没有主窗口" }
$handle = $proc.MainWindowHandle

if (-not $NoActivate) {
    [NaInputWin32]::BringWindowToTop($handle) | Out-Null
    [NaInputWin32]::SetForegroundWindow($handle) | Out-Null
    Start-Sleep -Milliseconds 300
}

function Get-ScreenPoint([int]$cx, [int]$cy) {
    $origin = New-Object NaInputWin32+POINT
    [NaInputWin32]::ClientToScreen($handle, [ref]$origin) | Out-Null
    return @(($origin.X + $cx), ($origin.Y + $cy))
}

function Invoke-Click([int]$screenX, [int]$screenY) {
    [NaInputWin32]::SetCursorPos($screenX, $screenY) | Out-Null
    Start-Sleep -Milliseconds 150
    $down = 0x0002; $up = 0x0004
    if ($Right) { $down = 0x0008; $up = 0x0010 }
    [NaInputWin32]::mouse_event($down, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 50
    [NaInputWin32]::mouse_event($up, 0, 0, 0, [IntPtr]::Zero)
    if ($Double) {
        Start-Sleep -Milliseconds 60
        [NaInputWin32]::mouse_event($down, 0, 0, 0, [IntPtr]::Zero)
        Start-Sleep -Milliseconds 50
        [NaInputWin32]::mouse_event($up, 0, 0, 0, [IntPtr]::Zero)
    }
    Start-Sleep -Milliseconds $DelayMs
}

# 悬停：只移动光标，用于触发 tooltip
if ($MoveX -gt -99999) {
    $pt = Get-ScreenPoint $MoveX $MoveY
    [NaInputWin32]::SetCursorPos($pt[0], $pt[1]) | Out-Null
    Start-Sleep -Milliseconds 200
}

if ($CX -ge 0 -and $CY -ge 0) {
    $pt = Get-ScreenPoint $CX $CY
    Invoke-Click $pt[0] $pt[1]
}

# 滚轮：正数向上，负数向下，单位为一格（120）
if ($Wheel -ne 0) {
    # mouse_event 的 d 参数是 uint32，负数滚轮量要按补码传（-120 → 4294967176）
    $raw = if ($Wheel -gt 0) { 120 } else { -120 }
    $delta = if ($raw -lt 0) { [uint32](4294967296 + $raw) } else { [uint32]$raw }
    for ($i = 0; $i -lt [Math]::Abs($Wheel); $i++) {
        [NaInputWin32]::mouse_event(0x0800, 0, 0, $delta, [IntPtr]::Zero)
        Start-Sleep -Milliseconds 80
    }
    Start-Sleep -Milliseconds $DelayMs
}

if ($Keys -ne "") {
    [System.Windows.Forms.SendKeys]::SendWait($Keys)
    Start-Sleep -Milliseconds $DelayMs
}

# 粘贴：先 Ctrl+A 覆盖旧值，再走剪贴板（绕开 SendKeys 对 { } " 的转义与串位）
if ($Paste -ne "") {
    [System.Windows.Forms.SendKeys]::SendWait("^a")
    Start-Sleep -Milliseconds 120
    Set-Clipboard -Value $Paste
    Start-Sleep -Milliseconds 120
    [System.Windows.Forms.SendKeys]::SendWait("^v")
    Start-Sleep -Milliseconds 300
}

if ($Send) {
    $pt = Get-ScreenPoint $SendX $SendY
    Invoke-Click $pt[0] $pt[1]
    Start-Sleep -Milliseconds 700
}
