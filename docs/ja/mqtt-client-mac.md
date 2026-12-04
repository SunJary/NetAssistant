---
title: "Mac 向け MQTT クライアント - Apple Silicon インストール"
description: "NetAssistant の MQTT クライアントを Mac にインストール。Apple Silicon と Intel でネイティブに動作するユニバーサル DMG または zip で、MQTT 3.1.1/5.0、TLS、相互認証に対応します。"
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
            "name": "macOS に MQTT クライアントをインストールするには？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "ユニバーサル DMG をダウンロードして Applications にドラッグするか、zip を使って展開後に実行します。"
            }
          },
          {
            "@type": "Question",
            "name": "Apple Silicon に対応していますか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "はい。ユニバーサルビルドは Apple Silicon と Intel の両方でネイティブに動作し、Rosetta は不要です。"
            }
          },
          {
            "@type": "Question",
            "name": "macOS が開発元を確認できないと表示した場合は？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "右クリックして開くか、「プライバシーとセキュリティ」で「このまま開く」を選びます。公証されていないアプリでは通常のプロンプトです。"
            }
          },
          {
            "@type": "Question",
            "name": "Homebrew でインストールできますか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "現在は DMG と zip を提供しており、Homebrew Cask はまだありません。"
            }
          },
          {
            "@type": "Question",
            "name": "Mac 版は MQTT TLS に対応していますか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "はい。3 種の証明書検証モードと相互 TLS に対応しています。"
            }
          }
        ]
      }
---

# Mac 向け MQTT クライアント: Apple Silicon へのインストールとデバッグ

TCP/UDP と MQTT の両方のデバッグを扱えるネイティブ macOS ツールはまれです。従来のシリアル / ネットワーク診断アシスタントには Mac 版がなく、ほとんどの MQTT クライアントは Electron アプリです。NetAssistant は Rust + GPUI で作られ、ユニバーサルインストーラーを提供するため、Apple Silicon と Intel の両方でネイティブに動作し、メモリ使用量は約 20MB です。

## Mac で選ばれる理由

- **ラッパーではないネイティブ**: 起動が速く、メモリも少なく、起動したままでもファンの音が気になりません
- **ユニバーサルビルド**: 1 つの DMG が M1/M2/M3 と Intel に対応し、Rosetta は不要
- **完全なプロトコル群**: TCP/UDP クライアント＆サーバーに加え、MQTT 3.1.1 / 5.0
- **完全な TLS**: システムルート、カスタム CA、検証スキップ、mTLS 対応
- **便利なデバッグ**: サブスクリプション単位のスイッチ、QoS 0/1/2、retain、遺言メッセージ、自動返信、検索、エクスポート

## 動作環境

- macOS 10.15 以降
- Apple Silicon または Intel
- broker へのアクセス（ポート 1883（mqtt）、8883（mqtts）、8083（ws）、8084（wss））

## インストール

### 推奨: ユニバーサル DMG

1. [ダウンロードページ](/ja/download)から `netassistant-macos-universal.dmg` を入手します
2. DMG を開き、NetAssistant を Applications にドラッグします
3. 初回起動時に開発元を確認できないと表示された場合は、NetAssistant を右クリック →「開く」、または「システム設定 → プライバシーとセキュリティ」で「このまま開く」を選びます

これは公証されていないアプリでは通常の動作で、Gatekeeper を無効にする必要はありません。

### 代替手段: zip

`netassistant-macos-universal.zip` をダウンロードして展開し、アプリを直接実行します。実行権限は保持されます。

## 最初の MQTT 接続

1. NetAssistant を開き、`+ New` をクリックしてプロトコルに **MQTT** を選びます
2. broker のアドレス、ポート、Client ID、ユーザー名、パスワードを入力します
3. 暗号化が必要な場合は mqtts://（8883）または wss://（8084）を選び、証明書の入手元に合った検証モードを選択します
4. 接続後、`test/#` または業務トピックをサブスクライブします
5. 送信エリアでトピック、QoS、retain、ペイロードを入力し、パブリッシュします

完全な手順は [MQTT デバッグチュートリアル](/ja/guide/mqtt)をご覧ください。

## macOS での TLS 設定

- 証明書と秘密鍵は PEM ファイルのパスを使い、PKCS#8、PKCS#1、SEC1 に対応します
- プライベート CA の場合は「Custom CA」を選び、CA の PEM ファイルを指定します。パブリック CA は既定のシステムルートのままにします
- 相互 TLS ではクライアント証明書と秘密鍵をペアで入力する必要があります。設定に保存されるのはパスのみで、鍵の内容は保存されません
- 検証スキップは自己署名証明書でのローカルテストに便利ですが、本番では行わないでください

ハンドシェイクの失敗については [MQTT トラブルシューティング](/ja/mqtt-troubleshooting)をご覧ください。

## Mac 開発者に適したシナリオ

- ローカルの Docker で EMQX / Mosquitto を動かし、Mac から `127.0.0.1` へ直接接続
- テスト、ステージング、本番の接続を同時に開き、タブで切り替え
- 独自の TCP/UDP プロトコルと並行してデバッグし、2 つのアプリ間でデータをコピーする必要がない
- 移動中や現場でノート PC からデバッグ。低メモリなので他のツールも快適に動きます

macOS での TCP/UDP デバッグを重視する場合は、[Mac ネットワーク診断ツール](/ja/mac-network-debug-tool)をご覧ください。

## FAQ

### macOS に MQTT クライアントをインストールするには？

ユニバーサル DMG をダウンロードして Applications にドラッグするか、zip を使って展開後に実行します。

### Apple Silicon に対応していますか？

はい。ユニバーサルビルドは Apple Silicon と Intel の両方でネイティブに動作し、Rosetta は不要です。

### macOS が開発元を確認できないと表示した場合は？

右クリックして開くか、「プライバシーとセキュリティ」で「このまま開く」を選びます。公証されていないアプリでは通常のプロンプトです。

### Homebrew でインストールできますか？

現在は DMG と zip を提供しており、Homebrew Cask はまだありません。

### Mac 版は MQTT TLS に対応していますか？

はい。3 種の証明書検証モードと相互 TLS に対応しています。

## 関連ページ

- 機能とパラメーター: [MQTT クライアント](/ja/mqtt-client)
- 接続とサブスクライブのチュートリアル: [MQTT デバッグチュートリアル](/ja/guide/mqtt)
- 接続失敗の診断: [MQTT トラブルシューティング](/ja/mqtt-troubleshooting)
- 他のプラットフォーム: [Windows クライアント](/ja/mqtt-client-windows)、[Linux クライアント](/ja/mqtt-client-linux)
- FAQ: [MQTT FAQ](/ja/mqtt-faq)
- [macOS 版をダウンロード](/ja/download)
