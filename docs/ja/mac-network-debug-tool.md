---
title: "Mac ネットワーク診断ツール - TCP/UDP と MQTT"
description: "Apple Silicon と Intel に対応した macOS の TCP/UDP デバッグツール。クライアント / サーバーモード、スティッキーパケットのデコーダー、MQTT、TCP/UDP 負荷テストを備えています。無料のオープンソース。"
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
            "operatingSystem": "macOS 10.15+, Apple Silicon, Intel",
            "description": "Apple Silicon と Intel に対応したネイティブ macOS ネットワーク診断ツール。TCP/UDP クライアント＆サーバー、スティッキーパケットのデコーダー、MQTT、TCP/UDP 専用の負荷テストを備えています。",
            "url": "https://netassistant.trydo.top/ja/mac-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "NetAssist の Mac 版はありますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "NetAssist は Windows 専用です。NetAssistant はネイティブ macOS のネットワーク診断ツールで、TCP/UDP デバッグの代替になります。"
                }
              },
              {
                "@type": "Question",
                "name": "NetAssistant は Apple Silicon に対応していますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "はい。ユニバーサル DMG は macOS 10.15 以降の Apple Silicon と Intel の Mac で動作します。"
                }
              },
              {
                "@type": "Question",
                "name": "macOS が検証できないアプリはどう開きますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "NetAssistant を右クリックして「開く」を選ぶか、システム設定 > プライバシーとセキュリティで許可します。公証されていないアプリでは通常の動作です。"
                }
              },
              {
                "@type": "Question",
                "name": "NetAssistant と Packet Sender はどう違いますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Packet Sender は SSL/DTLS、HTTP、CLI 自動化など、より多くのプロトコルをカバーします。NetAssistant はスティッキーパケットのデコーダーと負荷テストを備えた TCP/UDP デバッグに焦点を当てています。比較または NetAssist 代替ガイドをご覧ください。"
                }
              },
              {
                "@type": "Question",
                "name": "MQTT に対応していますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "はい。TLS、サブスクリプション、QoS 0/1/2、retain、遺言メッセージを備えた MQTT 3.1.1 / 5.0 に対応します。MQTT over WebSocket は ws:// と wss:// で対応しますが、高度な 5.0 機能は提供していません。"
                }
              }
            ]
          }
        ]
      }
---

# Mac ネットワーク診断ツール: macOS での TCP/UDP デバッグ

Windows から Mac に移った開発者は、よく同じ問題に直面します。**NetAssist は Windows 専用**で、TCP/UDP のクライアント、サーバー、スティッキーパケット処理、負荷テストを 1 か所にまとめた Mac 向けツールは多くありません。

NetAssistant は Apple Silicon と Intel 向けのネイティブ macOS ネットワーク診断ツールです。無料のオープンソースで、TCP/UDP のクライアントとサーバー、4 種の TCP デコーダー、MQTT 3.1.1 / 5.0 デバッグ、HEX 送受信、TCP/UDP 専用の高並列負荷テストを 1 つのアプリにまとめています。

> [macOS 版をダウンロード](/ja/download) · [すべての機能](/ja/features) · [はじめに](/ja/guide/)

![macOS 上の NetAssistant のクライアント画面](../../assets/screenshots/en/screenshot_client.png)

## Mac ユーザーが NetAssistant を選ぶ理由

- **NetAssist には Mac 版がない**: macOS で慣れたデバッグワークフローを続けられます
- **ネイティブビルド**: Electron のラッパーではなく Rust + GPUI。高速な起動と低メモリ使用量
- **Apple Silicon 対応**: ユニバーサル DMG が M1/M2/M3 と Intel Mac で動作します
- **充実した機能**: TCP/UDP クライアントとサーバー、デコーダー、MQTT、ツールボックス、TCP/UDP 負荷テスト
- **一貫した体験**: ダークモードはシステムに追従し、マルチタブ接続と設定の保存に対応します

## macOS へのインストール

### 推奨: ユニバーサル DMG

1. [ダウンロードページ](/ja/download)から `netassistant-macos-universal.dmg` をダウンロードします
2. DMG を開き、NetAssistant を Applications にドラッグします
3. macOS が開発元を確認できないと表示した場合は、NetAssistant を右クリックして「開く」を選ぶか、システム設定 > プライバシーとセキュリティで許可します

これは公証されていないアプリでは通常のプロンプトです。アプリが破損しているわけではなく、Gatekeeper を無効にする必要もありません。

### 代替手段: zip

`netassistant-macos-universal.zip` をダウンロードして展開します。実行権限は保持されます。

## 主な機能

### TCP/UDP クライアントとサーバー

macOS で TCP クライアント、TCP サーバー、UDP クライアント、UDP サーバーの接続を作成でき、IPv4/IPv6、マルチタブのデバッグ、ローカルアドレス / ポートのバインドに対応します。

### TCP スティッキーパケットと 4 つのデコーダー

受信側は生データ、行区切り、長さプレフィックス、JSON のデコーダーに対応し、プロトコルの境界でメッセージを分割します。送受信の両方がテキストと HEX モードに対応します。

![TCP デコーダー設定](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### 内蔵の負荷テスト

別のツールをインストールせずに自前のサーバーをテストできます。リアルタイム QPS、p50/p95/p99 レイテンシー、失敗の内訳、CSV 出力に対応します。詳しくは[負荷テストガイド](/ja/guide/stress)をご覧ください。

### MQTT デバッグ

サブスクリプション管理、QoS 0/1/2、retain、遺言メッセージ、自動返信を備えた MQTT 3.1.1 / 5.0 クライアントです。

![MQTT クライアント](../../assets/screenshots/en/screenshot_mqtt_client.png)

### 内蔵ツールボックス

Convert、チェックサム、ハッシュ、時刻、JSON、エンコード、ランダムのツールが常設タブにあり、デバッグ中にブラウザーとエディターを行き来する必要がありません。

## NetAssistant と他の Mac ツールの比較

| 観点 | NetAssistant | Packet Sender | Wireshark |
| ---- | ---- | ---- | ---- |
| 焦点 | TCP/UDP の送受信デバッグ | マルチプロトコルの送受信 | パケットのキャプチャと解析 |
| クライアント / サーバー | TCP と UDP | あり | 対話的な送受信には不向き |
| 受信側デコーダー | 生データ / 行 / 長さプレフィックス / JSON | なし | 一部のストリーム再構成 |
| 内蔵の負荷テスト | QPS + レイテンシーパーセンタイル | 基本のみ | なし |
| スクリプト / CLI | なし | あり | tshark |
| ライセンス | Apache-2.0 | オープンソース | GPL |

Packet Sender は SSL/DTLS、HTTP、CLI 自動化など、より多くのプロトコルをカバーします。Wireshark はパケットキャプチャのツールです。NetAssistant は **Mac での素早い TCP/UDP 送受信、スティッキーパケット処理、負荷テスト**のために作られています。

## 典型的なユースケース

- **組み込み・IoT**: UDP ブロードキャスト探索、HEX 送受信、想定外のアドレスからの返信のハイライト
- **バックエンドの検証**: TCP/UDP クライアントまたはサーバーとして動作し、通信ロジックを検証
- **学習・教育**: Windows の仮想マシンなしで Mac 上で TCP/UDP の実験ができます
- **クロスプラットフォームの作業**: Windows、Linux、macOS で同じワークフローを維持

## 動作環境

| 項目 | 要件 |
| ---- | ---- |
| OS | macOS 10.15 以降 |
| アーキテクチャ | Apple Silicon と Intel（ユニバーサル） |
| インストール | ユニバーサル DMG または zip |
| ライセンス | Apache-2.0、無料で利用可能 |

## FAQ

### NetAssist の Mac 版はありますか？

NetAssist は Windows 専用です。NetAssistant はネイティブ macOS のネットワーク診断ツールで、TCP/UDP デバッグの代替になります。

### NetAssistant は Apple Silicon に対応していますか？

はい。ユニバーサル DMG は macOS 10.15 以降の Apple Silicon と Intel の Mac で動作します。

### macOS が検証できないアプリはどう開きますか？

NetAssistant を右クリックして「開く」を選ぶか、システム設定 > プライバシーとセキュリティで許可します。公証されていないアプリでは通常の動作です。

### NetAssistant と Packet Sender はどう違いますか？

Packet Sender は SSL/DTLS、HTTP、CLI 自動化など、より多くのプロトコルをカバーします。NetAssistant はスティッキーパケットのデコーダーと負荷テストを備えた TCP/UDP デバッグに焦点を当てています。[比較](/ja/comparison)または [NetAssist 代替ガイド](/ja/compare/netassist)をご覧ください。

### MQTT に対応していますか？

はい。TLS、サブスクリプション、QoS 0/1/2、retain、遺言メッセージを備えた MQTT 3.1.1 / 5.0 に対応します。MQTT over WebSocket は ws:// と wss:// で対応しますが、高度な 5.0 機能は提供していません。

## 関連ページ

- [Windows ネットワーク診断ツール](/ja/windows-network-debug-tool)
- [Linux ネットワーク診断ツール](/ja/linux-network-debug-tool)
- [TCP/UDP デバッグガイド](/ja/guide/tcp-udp)
- [NetAssistant をダウンロード](/ja/download)
