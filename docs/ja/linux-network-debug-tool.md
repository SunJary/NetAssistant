---
title: "Linux ネットワーク診断ツール - TCP/UDP"
description: "無料のオープンソース Linux ネットワーク診断ツール。x86_64 と ARM64 向けの deb、AppImage、tar.gz、TCP/UDP クライアント＆サーバー、デコーダー、TCP/UDP 負荷テストを提供します。"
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
            "operatingSystem": "Linux x86_64, Linux ARM64",
            "description": "無料のオープンソース Linux ネットワーク診断ツール。x86_64 と ARM64 向けの deb、AppImage、tar.gz、TCP/UDP クライアント＆サーバー、デコーダー、TCP/UDP 負荷テストを提供します。",
            "url": "https://netassistant.trydo.top/ja/linux-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Linux に NetAssistant をインストールするには？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Debian または Ubuntu では deb パッケージをダウンロードし、sudo apt install ./netassistant-linux-x86_64.deb を実行します。他のディストリビューションでは AppImage または tar.gz を使えます。ダウンロードページをご覧ください。"
                }
              },
              {
                "@type": "Question",
                "name": "AppImage の FUSE エラーはどう直しますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "sudo apt install libfuse2 で libfuse2 をインストールし、AppImage を再度実行します。"
                }
              },
              {
                "@type": "Question",
                "name": "libgtk-3.so.0 が見つからない場合は？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "sudo apt install libgtk-3-0 で GTK3 をインストールします。ベアバイナリと tar.gz パッケージで必要です。"
                }
              },
              {
                "@type": "Question",
                "name": "Linux ビルドは ARM64 と Raspberry Pi に対応していますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "はい。aarch64 の deb、AppImage、tar.gz パッケージを用意しています。"
                }
              },
              {
                "@type": "Question",
                "name": "NetAssistant に CLI はありますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "いいえ、GUI アプリケーションです。スクリプトによるテストには nc、socat、iperf を使い、NetAssistant は GUI デバッグ、スティッキーパケットのデコード、ライブ指標に使います。"
                }
              }
            ]
          }
        ]
      }
---

# Linux ネットワーク診断ツール: TCP/UDP デバッグと負荷テスト

Linux にはネットワークツールが豊富ですが、その多くは `nc`、`socat`、`tcpdump` といったコマンドラインのユーティリティです。柔軟ですが、パケットのやり取りを明確に確認できず、TCP スティッキーパケットを手作業で扱う必要があり、内蔵の負荷テストもありません。

NetAssistant は GUI の Linux ネットワーク診断ツールで、無料のオープンソースです。x86_64 と ARM64（Raspberry Pi を含む）向けに **deb、AppImage、tar.gz** として提供され、TCP/UDP のクライアントとサーバー、4 種のスティッキーパケットデコーダー、MQTT 3.1.1 / 5.0 デバッグ、TCP/UDP 専用の高並列負荷テストを 1 つのアプリにまとめています。

> [Linux 版をダウンロード](/ja/download) · [すべての機能](/ja/features) · [はじめに](/ja/guide/)

![NetAssistant のサーバー画面](../../assets/screenshots/en/screenshot_server.png)

## Linux ユーザーが NetAssistant を選ぶ理由

- **GUI での送受信デバッグ**: `nc` の引数を組み立てる代わりに、パケットのやり取りをチャットのように確認できます
- **受信側デコーダー**: 生データ、行区切り、長さプレフィックス、JSON のデコーダーがプロトコルの境界でメッセージを分割します
- **内蔵の負荷テスト**: 別の負荷生成ツールを配備せずに QPS と p50/p95/p99 レイテンシーを測定
- **プラットフォーム間で一貫**: Windows、macOS、Linux で同じワークフローと設定の保存
- **ARM64 対応**: Raspberry Pi 5、ARM サーバーなどのためのネイティブ aarch64 ビルド

## Linux へのインストール

### 推奨: deb パッケージ（Debian / Ubuntu 系）

1. [ダウンロードページ](/ja/download)から `netassistant-linux-x86_64.deb` をダウンロードします
2. インストールし、apt に依存関係を解決させます:

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

3. アプリケーションメニューから起動するか、ターミナルで `netassistant` を実行します

### AppImage（ポータブル、Fedora / Arch など向け）

```bash
chmod +x netassistant-linux-x86_64.AppImage
./netassistant-linux-x86_64.AppImage
```

初回実行時に FUSE エラーが報告された場合:

```bash
sudo apt install libfuse2
```

### tar.gz（軽量）

```bash
tar -xzf netassistant-linux-x86_64.tar.gz
chmod +x netassistant
./netassistant
```

ベアバイナリは GTK3 を必要とします。`libgtk-3.so.0` が見つからないと報告された場合:

```bash
sudo apt install libgtk-3-0
```

### ARM64 / Raspberry Pi

ファイル名の `x86_64` を `aarch64` に置き換えます（例: `netassistant-linux-aarch64.deb`、`netassistant-linux-aarch64.AppImage`、`netassistant-linux-aarch64.tar.gz`）。ARM64 ビルドは実機での十分なテストが行われていない自動生成アーティファクトです。

## 主な機能

### TCP/UDP クライアントとサーバー

IPv4/IPv6、マルチタブのデバッグ、ローカルアドレス / ポートのバインドに対応した TCP クライアント、TCP サーバー、UDP クライアント、UDP サーバーの接続を作成します。

### TCP スティッキーパケットと 4 つのデコーダー

TCP スティッキーパケットは Linux サーバーのデバッグで最もよくある問題の 1 つです。NetAssistant は受信側に生データ、行区切り、長さプレフィックス、JSON のデコーダーを提供します。

![TCP デコーダー設定](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### 内蔵の負荷テスト

並列性、レイテンシー分布、安定性を評価します。Ping-Pong とスループットモード、リアルタイム QPS、p50/p95/p99、失敗の内訳、CSV 出力に対応します。詳しくは[負荷テストガイド](/ja/guide/stress)をご覧ください。

### MQTT デバッグ

サブスクリプション管理、QoS 0/1/2、retain、遺言メッセージ、自動返信を備えた MQTT 3.1.1 / 5.0 クライアントです。

### 内蔵ツールボックス

Convert、チェックサム、ハッシュ、時刻、JSON、エンコード、ランダムのツールが常設タブにあり、HEX / テキスト変換、CRC16/CRC32、MD5/SHA、タイムスタンプ変換、Base64/URL エンコード、UUID / SM2 / SM4 鍵生成に対応します。

## NetAssistant とコマンドラインツールの比較

| 観点 | NetAssistant | nc / socat | Wireshark / tshark |
| ---- | ---- | ---- | ---- |
| 形態 | GUI アプリ | コマンドライン | パケットのキャプチャと解析 |
| パケットのやり取り表示 | 検索・お気に入り・エクスポート付きのチャット形式ログ | 手作業で出力を処理 | パケット単位の表示 |
| TCP スティッキーパケットのデコーダー | 生データ / 行 / 長さプレフィックス / JSON | 独自のパースが必要 | 一部のストリーム再構成 |
| 内蔵の負荷テスト | QPS + p50/p95/p99 | なし | なし |
| スクリプト | なし | 強力 | 強力（tshark） |
| 適する用途 | GUI デバッグとプロトコル検証 | スクリプト、パイプ、サーバー | キャプチャベースのトラブルシューティング |

`nc` と `socat` はスクリプトやヘッドレス環境に、Wireshark はパケットキャプチャに適しています。NetAssistant は **GUI での送受信、スティッキーパケットのデコード、ライブな負荷指標**の隙間を埋めます。

## 典型的なユースケース

- **組み込み Linux / Raspberry Pi**: デバイス上で直接 TCP/UDP をデバッグし、センサーや制御コマンドを検証
- **サーバーのデバッグ**: クライアントまたはサーバーとして動作し、プロトコル形式とエラー処理を検証
- **IoT デバイスの探索**: UDP ブロードキャストの探索コマンドを送り、想定外のアドレスからの返信をハイライト
- **教育・実験**: Windows の VM なしで Linux デスクトップ上でネットワークプログラミングの実験ができます

## 動作環境

| 項目 | 要件 |
| ---- | ---- |
| OS | Ubuntu 22.04 以降、または他の主要なディストリビューション |
| アーキテクチャ | x86_64 または ARM64（aarch64） |
| グラフィックス | GTK3 が必要。Vulkan 対応 GPU を推奨 |
| インストール | deb、AppImage、tar.gz |
| ライセンス | Apache-2.0、無料で利用可能 |

## FAQ

### Linux に NetAssistant をインストールするには？

Debian または Ubuntu では deb パッケージをダウンロードし、`sudo apt install ./netassistant-linux-x86_64.deb` を実行します。他のディストリビューションでは AppImage または tar.gz を使えます。[ダウンロードページ](/ja/download)をご覧ください。

### AppImage の FUSE エラーはどう直しますか？

`sudo apt install libfuse2` で `libfuse2` をインストールし、AppImage を再度実行します。

### libgtk-3.so.0 が見つからない場合は？

`sudo apt install libgtk-3-0` で GTK3 をインストールします。ベアバイナリと tar.gz パッケージで必要です。

### Linux ビルドは ARM64 と Raspberry Pi に対応していますか？

はい。aarch64 の deb、AppImage、tar.gz パッケージを用意しています。

### NetAssistant に CLI はありますか？

いいえ、GUI アプリケーションです。スクリプトによるテストには `nc`、`socat`、`iperf` を使い、NetAssistant は GUI デバッグ、スティッキーパケットのデコード、ライブ指標に使います。

## 関連ページ

- [Windows ネットワーク診断ツール](/ja/windows-network-debug-tool)
- [Mac ネットワーク診断ツール](/ja/mac-network-debug-tool)
- [TCP/UDP デバッグガイド](/ja/guide/tcp-udp)
- [NetAssistant をダウンロード](/ja/download)
