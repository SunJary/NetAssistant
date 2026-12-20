param(
    [string]$Root = "assets/screenshots",
    [int]$ContentWidth = 1280,
    [int]$ContentHeight = 720,
    [int]$Pad = 32
)

# 校验官网截图：zh / en 各 17 张、文件名一致。
# 成品尺寸 = 应用内容 1280×720 + 四周 32px 边框/阴影留白 = 1344×784。
# 用法：pwsh -File scripts/check-screenshots.ps1
Add-Type -AssemblyName System.Drawing

$expected = @(
    "screenshot_client",
    "screenshot_tcp_decoder", "screenshot_search", "screenshot_hex", "screenshot_reply_rule",
    "screenshot_pipeline_editor", "screenshot_view_menu", "screenshot_chart_dialog",
    "screenshot_new_client", "screenshot_server",
    "screenshot_udp_broadcast", "screenshot_udp_add_client",
    "screenshot_mqtt_client", "screenshot_mqtt_advanced",
    "screenshot_stress", "screenshot_toolbox"
)

$Width = $ContentWidth + 2 * $Pad
$Height = $ContentHeight + 2 * $Pad
$problems = 0
foreach ($lang in @("zh", "en")) {
    $dir = Join-Path $Root $lang
    if (-not (Test-Path $dir)) {
        Write-Host "[缺失] 目录 $dir 不存在" -ForegroundColor Red
        $problems++
        continue
    }
    $files = Get-ChildItem $dir -Filter *.png -File
    Write-Host "== ${lang}: $($files.Count) 张 =="
    foreach ($name in $expected) {
        $path = Join-Path $dir "$name.png"
        if (-not (Test-Path $path)) {
            Write-Host "  [缺失] $name.png" -ForegroundColor Red
            $problems++
            continue
        }
        $img = [System.Drawing.Image]::FromFile((Resolve-Path $path))
        if ($img.Width -ne $Width -or $img.Height -ne $Height) {
            Write-Host ("  [尺寸] {0}.png = {1}x{2}" -f $name, $img.Width, $img.Height) -ForegroundColor Yellow
            $problems++
        }
        $img.Dispose()
    }
    $extra = $files | Where-Object { $expected -notcontains $_.BaseName }
    foreach ($f in $extra) {
        Write-Host "  [多余] $($f.Name)" -ForegroundColor Yellow
        $problems++
    }
}

if ($problems -eq 0) {
    Write-Host "全部通过：zh/en 各 $($expected.Count) 张，均为 ${Width}x${Height}" -ForegroundColor Green
    exit 0
}
Write-Host "共 $problems 个问题" -ForegroundColor Red
exit 1
