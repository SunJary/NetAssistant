param(
    [ValidateSet("all", "echo", "frame", "udp")]
    [string]$Mode = "all",
    [int]$EchoPort = 9101,
    [int]$FramePort = 9000,
    [int]$UdpPort = 9000,
    [int]$FrameCount = 21,
    [double]$StartTemp = 25.5
)

# 截图用的模拟服务，三种模式可单独起：
#   echo  —— TCP 回显，压测目标
#   frame —— TCP 长度前缀帧服务，每来一个连接就按条推送 JSON 帧（解码器 / 管道 / 图表数据源）
#   udp   —— UDP 广播应答，从 127.0.0.1/2/3 三个源各回一次（UDP 发现图用）
# 用法：pwsh -File scripts/na-mock-services.ps1 -Mode all
# 注意：必须常驻运行，用后台 shell 启动，不要开独立窗口（会挡住应用点击）。
$ErrorActionPreference = "Stop"

function Start-Echo([int]$port) {
    $listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, $port)
    $listener.Start()
    Write-Host "echo listening 127.0.0.1:$port"
    while ($true) {
        $client = $listener.AcceptTcpClient()
        $stream = $client.GetStream()
        $buffer = New-Object byte[] 4096
        try {
            while (($read = $stream.Read($buffer, 0, $buffer.Length)) -gt 0) {
                $stream.Write($buffer, 0, $read)
                $stream.Flush()
            }
        } catch { }
        $client.Close()
    }
}

function Start-Frame([int]$port, [int]$count, [double]$startTemp) {
    $listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, $port)
    $listener.Start()
    Write-Host "frame listening 127.0.0.1:$port"
    while ($true) {
        $client = $listener.AcceptTcpClient()
        try {
            $stream = $client.GetStream()
            $temp = $startTemp
            for ($i = 0; $i -lt $count; $i++) {
                $json = '{"dev":"SN-0001","t":' + $temp.ToString("F2", [System.Globalization.CultureInfo]::InvariantCulture) + ',"h":61}'
                $payload = [System.Text.Encoding]::UTF8.GetBytes($json)
                $len = $payload.Length
                $header = [byte[]]@([byte](($len -shr 8) -band 0xFF), [byte]($len -band 0xFF))
                $stream.Write($header, 0, 2)
                $stream.Write($payload, 0, $payload.Length)
                $stream.Flush()
                $temp += 0.25
                Start-Sleep -Milliseconds 250
            }
            # 推完保持连接，直到客户端断开（Read 返回 0），这样应用显示「已连接」
            $buf = New-Object byte[] 4096
            while ($stream.Read($buf, 0, $buf.Length) -gt 0) { }
        } catch {
        } finally {
            $client.Close()
        }
    }
}

function Start-Udp([int]$port) {
    $server = [System.Net.Sockets.UdpClient]::new($port)
    Write-Host "udp listening 0.0.0.0:$port (replies from .1 .2 .3)"
    $sources = @("127.0.0.1", "127.0.0.2", "127.0.0.3")
    $replies = @(
        '{"dev":"SN-0001","t":25.5}',
        '{"dev":"SN-0002","t":26.1}',
        '{"dev":"SN-0003","t":24.8}'
    )
    while ($true) {
        $remote = [System.Net.IPEndPoint]::new([System.Net.IPAddress]::Any, 0)
        $null = $server.Receive([ref]$remote)
        for ($i = 0; $i -lt $sources.Count; $i++) {
            $sender = [System.Net.Sockets.UdpClient]::new([System.Net.IPAddress]::Parse($sources[$i]), 0)
            $bytes = [System.Text.Encoding]::UTF8.GetBytes($replies[$i])
            $null = $sender.Send($bytes, $bytes.Length, $remote)
            $sender.Close()
            Start-Sleep -Milliseconds 80
        }
    }
}

$jobs = @()
if ($Mode -eq "all" -or $Mode -eq "echo") { $jobs += Start-ThreadJob -ScriptBlock ${function:Start-Echo} -ArgumentList $EchoPort }
if ($Mode -eq "frame" -or $Mode -eq "all") { $jobs += Start-ThreadJob -ScriptBlock ${function:Start-Frame} -ArgumentList $FramePort, $FrameCount, $StartTemp }
if ($Mode -eq "udp" -or $Mode -eq "all") { $jobs += Start-ThreadJob -ScriptBlock ${function:Start-Udp} -ArgumentList $UdpPort }

Write-Host "mock services started ($Mode). Ctrl+C 结束。"
try {
    while ($true) {
        $jobs | ForEach-Object { Receive-Job $_ -Keep }
        Start-Sleep -Seconds 2
    }
} finally {
    $jobs | Stop-Job -PassThru | Remove-Job
}
