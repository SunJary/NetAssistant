---
title: "Windows 向け MQTT クライアント - winget インストールガイド"
description: "NetAssistant の MQTT クライアントを winget、セットアッププログラム、ポータブル zip で Windows 10/11 にインストール。MQTT 3.1.1/5.0、TLS、約 20MB のメモリで動作します。"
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
            "name": "Windows に MQTT クライアントをインストールするには？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "winget install SunJary.NetAssistant を実行するか、ダウンロードページからセットアッププログラム / ポータブル zip を入手します。"
            }
          },
          {
            "@type": "Question",
            "name": "対応している Windows のバージョンは？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Windows 10 1709 以降と Windows 11 に対応し、x64 と ARM64 のビルドを用意しています。"
            }
          },
          {
            "@type": "Question",
            "name": "winget がパッケージを見つけられない場合は？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "App Installer と winget のソースを更新してから再試行してください。それでも見つからない場合は、セットアッププログラムまたは zip を使ってください。"
            }
          },
          {
            "@type": "Question",
            "name": "ファイアウォールのポートを開ける必要はありますか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "broker への接続は送信側の通信のため、通常は何も許可する必要はありません。企業ネットワークで送信ポートが制限されている場合は、1883 / 8883 を許可してください。"
            }
          },
          {
            "@type": "Question",
            "name": "Windows のネットワーク診断アシスタントと同じアプリですか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "はい。MQTT と TCP/UDP のデバッグはどちらも NetAssistant に含まれています。"
            }
          }
        ]
      }
---

# Windows 向け MQTT クライアント: インストール、接続、現場でのデバッグ

Windows には MQTT クライアントが数多くありますが、その多くは専用の Electron ツールです。数件のメッセージを確認するためだけに数百 MB のメモリを常駐させるのは、ほとんど割に合いません。NetAssistant は Rust ネイティブのネットワーク診断ツールで、MQTT 3.1.1 / 5.0 と TCP/UDP デバッグを同じアプリにまとめ、メモリ使用量は約 20MB です。リモートデスクトップや低スペックの現場端末を長時間使うマシンに適しています。

## Windows で選ばれる理由

- **ネイティブデスクトップアプリ**: Electron のラッパーではないため、起動が速くメモリも軽いまま
- **完全なプロトコル群**: TCP/UDP クライアント＆サーバーに加え、MQTT 3.1.1 / 5.0
- **柔軟なインストール**: winget、セットアッププログラム、ポータブル zip
- **充実したデバッグツール**: サブスクリプション単位のスイッチ、QoS 0/1/2、retain、遺言メッセージ、自動返信、検索、エクスポート
- **TLS 対応**: 3 種の証明書検証モードと、相互 TLS 用のクライアント証明書 / 秘密鍵

## 動作環境

- Windows 10 1709 以降、または Windows 11
- x64 または ARM64
- broker への外向きアクセス（ポート 1883（mqtt）、8883（mqtts）、8083（ws）、8084（wss））

## インストール

### 推奨: winget

```powershell
winget install SunJary.NetAssistant
```

アップグレードするには:

```powershell
winget upgrade SunJary.NetAssistant
```

### セットアッププログラムまたはポータブル zip

[ダウンロードページ](/ja/download)から Windows のセットアッププログラムを入手するか、zip をダウンロードして展開後にアプリを直接実行します。ポータブル版は管理者権限のないマシンや、USB ドライブでツールを持ち運ぶ必要がある場合に適しています。

初回起動時に SmartScreen が不明な発行元について警告することがあります。提供元を信頼できる場合は「詳細情報 → 実行」を選んでください。ポリシーで制限された企業デバイスでは、IT 部門の要件に従ってください。

## 最初の MQTT 接続

1. NetAssistant を開き、`+ New` をクリックしてプロトコルに **MQTT** を選びます
2. broker のアドレス、ポート（1883、8883、8083、8084）、Client ID、ユーザー名、パスワードを入力します
3. 暗号化が必要な場合は mqtts://（8883）または wss://（8084）を選び、証明書検証モードを選択します
4. 接続後、左パネルで `test/#` または実際の業務トピックをサブスクライブします
5. 送信エリアでトピック、QoS、retain、ペイロードを入力し、パブリッシュします

スクリーンショット付きの完全な手順は [MQTT デバッグチュートリアル](/ja/guide/mqtt)をご覧ください。

## Windows の現場作業に適したシナリオ

- **リモートデスクトップ / ジャンプホスト**: メモリ使用量が少ないため、一日中起動していてもマシンが遅くなりません
- **環境の切り替え**: テスト、ステージング、本番の接続に名前を付け、タブで並行して開けます
- **TCP/UDP と MQTT の併用**: ゲートウェイ、独自プロトコル、MQTT を 1 つのツールで切り分けられます
- **オフラインインストール**: zip 版はオンラインインストーラーに依存しないため、イントラネットのマシンに適しています
- **設定の保存**: 接続は自動で保存され、次回起動時に再接続します

Windows での TCP/UDP デバッグを重視する場合は、[Windows ネットワーク診断ツール](/ja/windows-network-debug-tool)をご覧ください。

## FAQ

### Windows に MQTT クライアントをインストールするには？

`winget install SunJary.NetAssistant` を実行するか、ダウンロードページからセットアッププログラム / ポータブル zip を入手します。

### 対応している Windows のバージョンは？

Windows 10 1709 以降と Windows 11 に対応し、x64 と ARM64 のビルドを用意しています。

### winget がパッケージを見つけられない場合は？

App Installer と winget のソースを更新してから再試行してください。それでも見つからない場合は、セットアッププログラムまたは zip を使ってください。

### ファイアウォールのポートを開ける必要はありますか？

broker への接続は送信側の通信のため、通常は何も許可する必要はありません。企業ネットワークで送信ポートが制限されている場合は、1883 / 8883 を許可してください。

### Windows のネットワーク診断アシスタントと同じアプリですか？

はい。MQTT と TCP/UDP のデバッグはどちらも NetAssistant に含まれています。

## 関連ページ

- 機能とパラメーター: [MQTT クライアント](/ja/mqtt-client)
- 接続とサブスクライブのチュートリアル: [MQTT デバッグチュートリアル](/ja/guide/mqtt)
- 接続失敗の診断: [MQTT トラブルシューティング](/ja/mqtt-troubleshooting)
- 他のプラットフォーム: [macOS クライアント](/ja/mqtt-client-mac)、[Linux クライアント](/ja/mqtt-client-linux)
- FAQ: [MQTT FAQ](/ja/mqtt-faq)
- [Windows 版をダウンロード](/ja/download)
