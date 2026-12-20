param(
    [Parameter(Mandatory = $true)][string]$Out,
    [int]$Width = 1280,
    [int]$Height = 720,
    [string]$ProcessName = "netassistant",
    [int]$DelayMs = 700,
    [int]$Pad = 32,
    [int]$Radius = 10,
    [switch]$NoMove
)

# 把 NetAssistant 窗口调到 1280×720 客户区并截整窗，再按实测的 DWM 外观（圆角 10px + 1px 边框 #AEAEAE + 柔和阴影）
# 合成到透明画布上，成品尺寸 (Width+2*Pad) × (Height+2*Pad)。
# 只截客户区内容、不裁剪画面；四周的 Pad 只放边框与阴影，避免把桌面像素带进来。
# 用法：
#   pwsh -File scripts/capture-screenshot.ps1 -Out assets/screenshots/zh/screenshot_client.png

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class NaWin32 {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
}
"@
$naRefs = @(
    (Join-Path $PSHOME "System.Drawing.Common.dll"),
    (Join-Path $PSHOME "System.Drawing.Primitives.dll"),
    (Join-Path $PSHOME "System.Private.Windows.GdiPlus.dll"),
    (Join-Path $PSHOME "System.Private.Windows.Core.dll")
) | Where-Object { Test-Path $_ }
Add-Type -ReferencedAssemblies $naRefs @"
using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class NaWindowFrame {
    static GraphicsPath RoundedRect(RectangleF r, float radius) {
        var p = new GraphicsPath();
        float d = radius * 2f;
        p.AddArc(r.X, r.Y, d, d, 180f, 90f);
        p.AddArc(r.Right - d, r.Y, d, d, 270f, 90f);
        p.AddArc(r.Right - d, r.Bottom - d, d, d, 0f, 90f);
        p.AddArc(r.X, r.Bottom - d, d, d, 90f, 90f);
        p.CloseFigure();
        return p;
    }

    // 三次盒式模糊只作用于 alpha 通道（阴影 RGB 恒为 0）
    static void BoxBlurAlpha(Bitmap bmp, int radius) {
        int w = bmp.Width, h = bmp.Height;
        var rect = new Rectangle(0, 0, w, h);
        var data = bmp.LockBits(rect, ImageLockMode.ReadWrite, PixelFormat.Format32bppArgb);
        int stride = data.Stride;
        byte[] buf = new byte[stride * h];
        Marshal.Copy(data.Scan0, buf, 0, buf.Length);
        byte[] tmp = new byte[buf.Length];
        int win = radius * 2 + 1;
        for (int pass = 0; pass < 3; pass++) {
            for (int y = 0; y < h; y++) {
                int row = y * stride;
                int sum = 0;
                for (int x = -radius; x <= radius; x++) {
                    int xx = x < 0 ? 0 : (x >= w ? w - 1 : x);
                    sum += buf[row + xx * 4 + 3];
                }
                for (int x = 0; x < w; x++) {
                    tmp[row + x * 4 + 3] = (byte)(sum / win);
                    int xr = x + radius + 1; if (xr > w - 1) xr = w - 1;
                    int xl = x - radius; if (xl < 0) xl = 0;
                    sum += buf[row + xr * 4 + 3] - buf[row + xl * 4 + 3];
                }
            }
            for (int x = 0; x < w; x++) {
                int sum = 0;
                for (int y = -radius; y <= radius; y++) {
                    int yy = y < 0 ? 0 : (y >= h ? h - 1 : y);
                    sum += tmp[yy * stride + x * 4 + 3];
                }
                for (int y = 0; y < h; y++) {
                    buf[y * stride + x * 4 + 3] = (byte)(sum / win);
                    int yd = y + radius + 1; if (yd > h - 1) yd = h - 1;
                    int yu = y - radius; if (yu < 0) yu = 0;
                    sum += tmp[yd * stride + x * 4 + 3] - tmp[yu * stride + x * 4 + 3];
                }
            }
        }
        Marshal.Copy(buf, 0, data.Scan0, buf.Length);
        bmp.UnlockBits(data);
    }

    public static void Compose(string inputPath, string outputPath, int pad, int radius) {
        using (var src = new Bitmap(inputPath)) {
            int w = src.Width, h = src.Height;
            int W = w + pad * 2, H = h + pad * 2;
            using (var canvas = new Bitmap(W, H, PixelFormat.Format32bppArgb)) {
                using (var g = Graphics.FromImage(canvas)) {
                    g.Clear(Color.Transparent);
                    g.SmoothingMode = SmoothingMode.AntiAlias;
                    g.PixelOffsetMode = PixelOffsetMode.Half;
                    var content = new RectangleF(pad, pad, w, h);
                    // 阴影：整体下移 4px，模糊后绘制到透明画布
                    using (var shadow = new Bitmap(W, H, PixelFormat.Format32bppArgb)) {
                        using (var sg = Graphics.FromImage(shadow)) {
                            sg.Clear(Color.Transparent);
                            sg.SmoothingMode = SmoothingMode.AntiAlias;
                            using (var path = RoundedRect(new RectangleF(pad, pad + 4, w, h), radius)) {
                                using (var b = new SolidBrush(Color.FromArgb(110, 0, 0, 0))) {
                                    sg.FillPath(b, path);
                                }
                            }
                        }
                        BoxBlurAlpha(shadow, 10);
                        g.DrawImage(shadow, 0, 0);
                    }
                    // 内容按圆角裁切，再描 1px 边框（颜色取自实际 DWM 边框 #AEAEAE）
                    using (var path = RoundedRect(content, radius)) {
                        g.SetClip(path);
                        g.DrawImage(src, new Rectangle(pad, pad, w, h));
                        g.ResetClip();
                        using (var pen = new Pen(Color.FromArgb(174, 174, 174), 1f)) {
                            pen.Alignment = PenAlignment.Inset;
                            g.DrawPath(pen, path);
                        }
                    }
                }
                canvas.Save(outputPath, ImageFormat.Png);
            }
        }
    }
}
"@

$proc = Get-Process -Name $ProcessName -ErrorAction SilentlyContinue |
    Where-Object { $_.MainWindowHandle -ne 0 } |
    Select-Object -First 1
if (-not $proc) { throw "找不到窗口：进程 $ProcessName 未运行或没有主窗口" }

$handle = $proc.MainWindowHandle

# 按「客户区 = 目标尺寸」反推外框尺寸，把窗口定位到固定位置
# -NoMove：弹窗是独立 OS 窗口，捕获前把主窗抬到最前会盖住它，因此拍弹窗时必须跳过这一步
$outer = New-Object NaWin32+RECT
$client = New-Object NaWin32+RECT
[NaWin32]::GetWindowRect($handle, [ref]$outer) | Out-Null
[NaWin32]::GetClientRect($handle, [ref]$client) | Out-Null
$frameW = ($outer.Right - $outer.Left) - $client.Right
$frameH = ($outer.Bottom - $outer.Top) - $client.Bottom
if (-not $NoMove) {
    [NaWin32]::SetWindowPos($handle, [IntPtr]::Zero, 40, 40, $Width + $frameW, $Height + $frameH, 0x0040) | Out-Null
    [NaWin32]::SetForegroundWindow($handle) | Out-Null
    Start-Sleep -Milliseconds $DelayMs
}

$origin = New-Object NaWin32+POINT
[NaWin32]::ClientToScreen($handle, [ref]$origin) | Out-Null
[NaWin32]::GetClientRect($handle, [ref]$client) | Out-Null
$left = $origin.X
$top = $origin.Y
$w = $client.Right
$h = $client.Bottom

$bitmap = New-Object System.Drawing.Bitmap($w, $h)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$graphics.CopyFromScreen($left, $top, 0, 0, $bitmap.Size)
$graphics.Dispose()

$full = if ([System.IO.Path]::IsPathRooted($Out)) { $Out } else { [System.IO.Path]::GetFullPath((Join-Path (Get-Location) $Out)) }
$dir = Split-Path -Parent $full
if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }

$raw = Join-Path ([System.IO.Path]::GetTempPath()) ("na-raw-" + [guid]::NewGuid().ToString("N") + ".png")
$bitmap.Save($raw, [System.Drawing.Imaging.ImageFormat]::Png)
$bitmap.Dispose()
[NaWindowFrame]::Compose($raw, $full, $Pad, $Radius)
Remove-Item $raw -Force

Write-Host ("已保存 {0} ({1}x{2}，应用内容 {3}x{4}，四周 {5}px 放边框与阴影)" -f $Out, ($w + 2 * $Pad), ($h + 2 * $Pad), $w, $h, $Pad)
