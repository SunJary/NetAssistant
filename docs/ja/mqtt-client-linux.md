---
title: "Linux 向け MQTT クライアント - deb と AppImage のインストール"
description: "NetAssistant の Linux 向け MQTT クライアントを deb、AppImage、tar.gz でインストール。Ubuntu 22.04 以降の x86_64 または ARM64 に対応し、Vulkan と TLS の注意点も解説します。"
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@type": "FAQPage",
        "mainEntity": [
          {
            "@type": "Question",
            "name": "Linux に MQTT クライアントをインストールするには？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ubuntu/Debian では deb パッケージを使います。他のディストリビューションでは AppImage または tar.gz に実行権限を付けて実行します。"
            }
          },
          {
            "@type": "Question",
            "name": "起動時に Vulkan エラーが表示されたらどうすればよいですか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "mesa-vulkan-drivers をインストールし、仮想マシンやリモート環境では 3D アクセラレーションを有効にしてください。Vulkan がないと GUI を起動できません。"
            }
          },
          {
            "@type": "Question",
            "name": "Raspberry Pi などの ARM64 デバイスに対応していますか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "はい。aarch64 の deb、AppImage、tar.gz ビルドを用意していますが、自動生成のアーティファクトのため、まず検証してください。"
            }
          },
          {
            "@type": "Question",
            "name": "AppImage が起動しない場合は？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "まず chmod +x を実行して FUSE を確認します。それでも失敗する場合は tar.gz に切り替えてください。"
            }
          },
          {
            "@type": "Question",
            "name": "Linux 版は MQTT over WebSocket に対応していますか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "はい。他のプラットフォームと同様に、Linux 版は mqtt://（1883）と mqtts://（8883）に加え、ws://（8083）と wss://（8084）による MQTT over WebSocket に対応しています。ws/wss は WebSocket パスを使用し、既定は /mqtt です。"
            }
          }
        ]
      }
---

# Linux 向け MQTT クライアント: インストール、接続、デバッグ

Linux の MQTT デバッグツールは、通常はコマンドラインユーティリティか Electron ベースの GUI クライアントのどちらかです。NetAssistant は Rust と GPUI で作られたネイティブアプリで、deb、AppImage、tar.gz として提供され、MQTT 3.1.1 / 5.0 と TCP/UDP デバッグを同じウィンドウにまとめています。

## Linux で選ばれる理由

- **ネイティブアプリ**: Electron のラッパーではないため、起動が速くメモリ使用量は約 20MB
- **あらゆるインストール形式**: deb は依存関係を自動解決し、AppImage はインストール不要、tar.gz は最小構成の環境に適しています
- **x86_64 と ARM64**: 一般的なサーバー、開発マシン、Raspberry Pi 5 をカバー
- **完全なプロトコル群**: TCP/UDP クライアント＆サーバーに加え、MQTT 3.1.1 / 5.0
- **完全な TLS**: システムルート、カスタム CA、検証スキップ、相互 TLS に対応

## 動作環境

| 項目 | 要件 |
| ---- | ---- |
| ディストリビューション | Ubuntu 22.04 以降とその派生。他のディストリビューションは AppImage を使用 |
| アーキテクチャ | x86_64 または ARM64（aarch64） |
| グラフィックス | Vulkan 対応の GPU とドライバー |
| ネットワーク | broker へのアクセス（ポート 1883（mqtt）、8883（mqtts）、8083（ws）、8084（wss）） |

NetAssistant はインターフェースの描画に Vulkan を必要とします。Ubuntu では `mesa-vulkan-drivers` をインストールでき、仮想マシン、WSL、リモートデスクトップ環境では 3D アクセラレーションを有効にしてください。そうでないと GUI を起動できません。

## インストール

### 推奨: deb パッケージ

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

インストール後、アプリケーションメニューから起動するか、ターミナルで `netassistant` を実行します。deb は依存関係を自動で解決します。

### AppImage（インストール不要）

```bash
chmod +x netassistant-linux-x86_64.AppImage
./netassistant-linux-x86_64.AppImage
```

Fedora や Arch など Debian 系以外のディストリビューションに適しています。システムに FUSE がない場合は tar.gz を使ってください。

### tar.gz（最小構成の環境）

```bash
tar -xzf netassistant-linux-x86_64.tar.gz
chmod +x netassistant
./netassistant
```

### ARM64

Raspberry Pi 5、ARM サーバーなどのハードウェアでは、`linux-aarch64` の deb、AppImage、tar.gz をダウンロードします。使い方は同じです。ARM64 ビルドは実機での十分なテストが行われていない自動生成アーティファクトのため、まず対象デバイスで検証してください。

## 最初の MQTT 接続

1. NetAssistant を開き、`+ New` をクリックしてプロトコルに **MQTT** を選びます
2. トランスポート（`mqtt://`、`mqtts://`、`ws://`、`wss://`）を選び、broker のアドレス、ポート、Client ID、ユーザー名、パスワードを入力します
3. 暗号化が必要な場合は mqtts://（8883）または wss://（8084）を選び、証明書の入手元に応じて検証モードを選択します
4. 接続後、`test/#` または実際の業務トピックをサブスクライブします
5. 送信エリアでトピック、QoS、retain、ペイロードを入力し、パブリッシュします

完全な手順は [MQTT デバッグチュートリアル](/ja/guide/mqtt)をご覧ください。

## Linux での TLS 設定

- 証明書と秘密鍵は PEM ファイルのパスで、PKCS#8、PKCS#1、SEC1 に対応します
- プライベート CA の場合は「Custom CA」を選び、CA の PEM を指定します。パブリック CA は既定のシステムルートを使います
- 相互 TLS ではクライアント証明書と秘密鍵をペアで入力する必要があります。保存されるのはパスのみです
- 自己署名証明書でのローカルテストでは一時的に検証をスキップできますが、本番では行わないでください

ハンドシェイクの失敗については [MQTT トラブルシューティング](/ja/mqtt-troubleshooting)をご覧ください。

## Linux に適したシナリオ

- 開発マシンの Docker で EMQX / Mosquitto を動かし、`127.0.0.1` へ直接接続
- サーバーのデスクトップでシステムを遅くせずにデバイスのレポートを診断
- Raspberry Pi にシリアルデバイスを接続し、同じマシンで MQTT と TCP/UDP をキャプチャ
- 何もインストールせずに、USB ドライブや共有ディレクトリから AppImage を実行

Linux での TCP/UDP デバッグを重視する場合は、[Linux ネットワーク診断ツール](/ja/linux-network-debug-tool)をご覧ください。

## FAQ

### Linux に MQTT クライアントをインストールするには？

Ubuntu/Debian では deb パッケージを使います。他のディストリビューションでは AppImage または tar.gz に実行権限を付けて実行します。

### 起動時に Vulkan エラーが表示されたらどうすればよいですか？

`mesa-vulkan-drivers` をインストールし、仮想マシンやリモート環境では 3D アクセラレーションを有効にしてください。Vulkan がないと GUI を起動できません。

### Raspberry Pi などの ARM64 デバイスに対応していますか？

はい。aarch64 の deb、AppImage、tar.gz ビルドを用意していますが、自動生成のアーティファクトのため、まず検証してください。

### AppImage が起動しない場合は？

まず `chmod +x` を実行して FUSE を確認します。それでも失敗する場合は tar.gz に切り替えてください。

### Linux 版は MQTT over WebSocket に対応していますか？

はい。他のプラットフォームと同様に、Linux 版は mqtt://（1883）と mqtts://（8883）に加え、ws://（8083）と wss://（8084）による MQTT over WebSocket に対応しています。ws/wss は WebSocket パスを使用し、既定は /mqtt です。

## 関連ページ

- 機能とパラメーター: [MQTT クライアント](/ja/mqtt-client)
- 接続とサブスクライブのチュートリアル: [MQTT デバッグチュートリアル](/ja/guide/mqtt)
- 接続失敗の診断: [MQTT トラブルシューティング](/ja/mqtt-troubleshooting)
- 他のプラットフォーム: [Windows クライアント](/ja/mqtt-client-windows)、[macOS クライアント](/ja/mqtt-client-mac)
- [Linux 版をダウンロード](/ja/download)
