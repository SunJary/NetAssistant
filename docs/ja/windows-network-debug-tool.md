---
title: "Windows ネットワーク診断ツール - TCP/UDP"
description: "無料のオープンソース Windows ネットワーク診断ツール。TCP/UDP クライアント＆サーバー、スティッキーパケットのデコーダー、MQTT 3.1.1 / 5.0 デバッグ、内蔵の TCP/UDP 負荷テストを備えています。"
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@graph": [
          {
            "@type": "SoftwareApplication",
            "name": "NetAssistant",
            "applicationCategory": "DeveloperApplication",
            "operatingSystem": "Windows 10, Windows 11",
            "description": "無料のオープンソース Windows ネットワーク診断ツール。TCP/UDP クライアント＆サーバー、TCP スティッキーパケットのデコーダー、MQTT デバッグ、TCP/UDP 負荷テストを備えています。",
            "url": "https://netassistant.trydo.top/ja/windows-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Windows に NetAssistant をインストールするには？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "PowerShell またはターミナルで winget install SunJary.NetAssistant を実行するか、ダウンロードページからインストーラー / ポータブル zip を入手します。"
                }
              },
              {
                "@type": "Question",
                "name": "NetAssistant は Windows 7 に対応していますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "いいえ。NetAssistant は Windows 10 バージョン 1709（Build 16299）以降が必要で、Windows Server 2016 以前には対応していません。"
                }
              },
              {
                "@type": "Question",
                "name": "Windows ARM64 版はありますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "はい。ARM64 デバイス向けに netassistant-windows-aarch64.zip をダウンロードできます。"
                }
              },
              {
                "@type": "Question",
                "name": "NetAssistant と NetAssist はどう違いますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "NetAssist は Windows 専用でクローズドソースです。NetAssistant は無料のオープンソースでクロスプラットフォーム、4 種の TCP デコーダーと内蔵の負荷テストを備えています。詳しくは比較をご覧ください。"
                }
              },
              {
                "@type": "Question",
                "name": "無料ですか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "はい。NetAssistant は Apache-2.0 ライセンスで公開されており、すべての機能を無料で利用できます。"
                }
              },
              {
                "@type": "Question",
                "name": "IPv6 に対応していますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "はい。::1 や fe80::xxxx などの IPv4 および IPv6 アドレスを、クライアント・サーバーの両モードで使用できます。"
                }
              }
            ]
          }
        ]
      }
---

# Windows ネットワーク診断ツール: TCP/UDP デバッグ、負荷テスト、MQTT

Windows で TCP/UDP をデバッグしているなら、**NetAssist**（网络调试助手）を使ったことがあるでしょう。小さくて直接的ですが、Windows 専用でクローズドソース、TCP スティッキーパケットのサポートも限定的で、内蔵の負荷テストもありません。

NetAssistant は Windows 10/11 向けの無料のオープンソース Windows ネットワーク診断ツールです。TCP/UDP のクライアントとサーバー、4 種の TCP デコーダー、MQTT 3.1.1 / 5.0 デバッグ、HEX 送受信、メッセージ管理、TCP/UDP 専用の高並列負荷テストを 1 つのネイティブデスクトップアプリにまとめています。

> [Windows 版をダウンロード](/ja/download) · [すべての機能](/ja/features) · [はじめに](/ja/guide/)

![NetAssistant のクライアント画面](../../assets/screenshots/en/screenshot_client.png)

## Windows ユーザーが NetAssistant を選ぶ理由

- **無料のオープンソース**: Apache-2.0 ライセンスですべての機能を利用でき、ソースは GitHub にあります
- **スティッキーパケットのデコーダー**: 生データ、行区切り、長さプレフィックス、JSON の TCP デコーダー
- **内蔵の負荷テスト**: 別のツールをインストールせずに QPS と p50/p95/p99 レイテンシーを測定
- **1 つのアプリに複数プロトコル**: TCP/UDP クライアントとサーバー、MQTT 3.1.1 / 5.0 クライアント、IPv4/IPv6 デュアルスタック
- **ネイティブなパフォーマンス**: Rust + Tokio、高速な起動、低メモリ使用量、GPUI 描画のインターフェース

## Windows へのインストール

### 方法 1: winget（推奨）

```bash
winget install SunJary.NetAssistant
```

後からアップグレードするには:

```bash
winget upgrade SunJary.NetAssistant
```

### 方法 2: インストーラー

[ダウンロードページ](/ja/download)から `netassistant-windows-x86_64-setup.exe` をダウンロードし、ウィザードに従います。スタートメニューとデスクトップのショートカットが自動で作成されます。

### 方法 3: ポータブル zip

`netassistant-windows-x86_64.zip` をダウンロードして展開し、`netassistant.exe` を実行します。

### ARM64 デバイス

Surface Pro X、Snapdragon 搭載ノート PC などの ARM64 デバイスでは、`netassistant-windows-aarch64.zip` をダウンロードしてください。winget とインストーラーは現在 x64 ビルドのみを提供しており、ARM64 ビルドは実機での十分なテストが行われていない自動生成アーティファクトです。

## 主な機能

### TCP/UDP クライアントとサーバー

TCP クライアント、TCP サーバー、UDP クライアント、UDP サーバーの接続を 1 つのインターフェースで作成でき、マルチタブのデバッグ、設定の保存、ローカルアドレス / ポートのバインドに対応します。

### TCP スティッキーパケットと 4 つのデコーダー

TCP はバイトストリームのため、スティッキーパケットと分割パケットは避けられません。NetAssistant は生データ、行区切り、長さプレフィックス、JSON のデコーダーを提供し、受信側が手作業でバイト数を数える代わりにプロトコルの境界でメッセージを分割できるようにします。

![TCP デコーダー設定](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### 内蔵の負荷テスト

Ping-Pong モードまたはスループットモードで TCP/UDP の高並列テストを実行します。QPS、成功率、アクティブ接続、p50/p95/p99 レイテンシー、失敗の内訳をリアルタイムに確認し、CSV レポートを出力できます。詳しくは[負荷テストガイド](/ja/guide/stress)をご覧ください。

### MQTT 3.1.1 / 5.0 デバッグ

broker のアドレス、Client ID、認証情報、KeepAlive、遺言メッセージ設定を指定して MQTT 接続を作成します。実行中にサブスクリプションを追加 / 削除し、トピック、QoS、retain を指定してパブリッシュできます。

### 内蔵ツールボックス

Convert、チェックサム、ハッシュ、時刻、JSON、エンコード、ランダムのツールが常設タブにあります。HEX / テキスト変換、CRC16/CRC32、MD5/SHA、タイムスタンプ変換、Base64/URL エンコード、UUID / SM2 / SM4 鍵生成に対応します。

## NetAssistant と NetAssist の比較

| 観点 | NetAssistant | NetAssist |
| ---- | ---- | ---- |
| プラットフォーム | Windows / macOS / Linux（x64 + ARM64） | Windows のみ |
| オープンソース | Apache-2.0 | クローズドソース |
| TCP スティッキーパケットのデコーダー | 生データ / 行 / 長さプレフィックス / JSON | 限定的 |
| 内蔵の負荷テスト | QPS + p50/p95/p99 | なし |
| IPv6 | 完全対応 | 一部 |
| メッセージのエクスポート | TXT / JSON / CSV | 限定的 |
| 自動返信 / 定期送信 | あり | あり |

詳しくは[ツール比較](/ja/comparison)、または [NetAssist 代替ガイド](/ja/compare/netassist)をご覧ください。

## 典型的なユースケース

- **組み込み・ハードウェアのデバッグ**: デバイスやサーバーを模擬し、プロトコル形式とエラー処理を検証
- **産業・IoT**: UDP ブロードキャスト探索、HEX 送受信、想定外のアドレスからの返信のハイライト
- **バックエンドの検証**: TCP/UDP クライアントまたはサーバーとして動作し、通信ロジックを検証
- **教育・実験**: 無料でインストールも簡単なため、ネットワークプログラミングの授業に適しています

## 動作環境

| 項目 | 要件 |
| ---- | ---- |
| OS | Windows 10 バージョン 1709（Build 16299）以降（Windows 11 を含む）。Windows Server 2016 以前は非対応 |
| アーキテクチャ | x64 または ARM64 |
| インストール | winget、インストーラー、ポータブル zip |
| ライセンス | Apache-2.0、無料で利用可能 |

## FAQ

### Windows に NetAssistant をインストールするには？

PowerShell またはターミナルで `winget install SunJary.NetAssistant` を実行するか、[ダウンロードページ](/ja/download)からインストーラー / ポータブル zip を入手します。

### NetAssistant は Windows 7 に対応していますか？

いいえ。NetAssistant は Windows 10 バージョン 1709（Build 16299）以降が必要で、Windows Server 2016 以前には対応していません。

### Windows ARM64 版はありますか？

はい。ARM64 デバイス向けに `netassistant-windows-aarch64.zip` をダウンロードできます。

### NetAssistant と NetAssist はどう違いますか？

NetAssist は Windows 専用でクローズドソースです。NetAssistant は無料のオープンソースでクロスプラットフォーム、4 種の TCP デコーダーと内蔵の負荷テストを備えています。詳しくは[比較](/ja/comparison)をご覧ください。

### 無料ですか？

はい。NetAssistant は Apache-2.0 ライセンスで公開されており、すべての機能を無料で利用できます。

### IPv6 に対応していますか？

はい。`::1` や `fe80::xxxx` などの IPv4 および IPv6 アドレスを、クライアント・サーバーの両モードで使用できます。

## 関連ページ

- [Mac ネットワーク診断ツール](/ja/mac-network-debug-tool)
- [Linux ネットワーク診断ツール](/ja/linux-network-debug-tool)
- [TCP/UDP デバッグガイド](/ja/guide/tcp-udp)
- [NetAssistant をダウンロード](/ja/download)
