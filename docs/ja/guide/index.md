---
title: "はじめに - インストールと最初のパケット"
description: "NetAssistant を Windows（winget）、Linux（AppImage）、macOS にインストールし、3 ステップで最初の TCP/UDP セッションを実行します。x64 と ARM64 のビルドに対応。"
---

# はじめに

## 動作環境

- **Windows**: Windows 10 バージョン 1709（Build 16299）以降（Windows 11 を含む）。Windows Server 2019 以降に対応し、Windows Server 2016 以前は非対応。x64 または ARM64
- **Linux**: GTK3 ライブラリが必要（例: Ubuntu 22.04 以降）。x86_64 または ARM64
- **macOS**: 10.15 以降

## インストール

### Windows

**推奨: winget でインストール**

```bash
winget install SunJary.NetAssistant
```

後からアップグレードするには、次のコマンドを実行します:

```bash
winget upgrade SunJary.NetAssistant
```

**代替手段**: [GitHub Release](https://github.com/sunjary/netassistant/releases) ページから最新版をダウンロードします。ARM64 デバイス（Surface Pro X、Snapdragon 搭載ノート PC など）では winget もインストーラーも利用できないため、代わりに `netassistant-windows-aarch64.zip` をダウンロードしてください。

### Linux

1. [GitHub Release](https://github.com/sunjary/netassistant/releases) ページから最新の deb パッケージをダウンロードします（Debian/Ubuntu 系、Ubuntu 22.04 以降で推奨）
2. インストールします（依存関係は自動で解決されます）:

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

3. アプリケーションメニューから起動するか、ターミナルで `netassistant` を実行します

その他のディストリビューションでは、AppImage（ポータブル。初回実行時に `sudo apt install libfuse2` が必要）を使うか、tar.gz を展開してバイナリを直接実行してください。

ARM64 デバイス（Raspberry Pi 5、ARM サーバーなど）では、上記のファイル名の `x86_64` を `aarch64` に置き換えてください。

### macOS

1. [GitHub Release](https://github.com/sunjary/netassistant/releases) ページから最新の macOS アーカイブをダウンロードします
2. アーカイブを展開し、NetAssistant を Applications フォルダにドラッグします
3. アプリを右クリックして「開く」を選び、起動します（初回起動時に必要です）

詳しくは[ダウンロードページ](/ja/download)をご覧ください。

## 最初のデバッグセッション: 3 ステップ

1. **接続を作成**: 左パネルの `[+ New]` ボタンをクリックし、接続タイプ（クライアント / サーバー）とプロトコル（TCP/UDP）を選択して、アドレスとポートを入力します。作成後、接続詳細ページで TCP デコーダーの種類を設定できます。
2. **接続を開始**: クライアント接続では `[Connect]`、サーバー接続では `[Start]` をクリックします。
3. **メッセージを送信**: 下部の入力ボックスの上で送信モード（テキストまたは HEX）を選び、内容を入力して `[Send]` をクリックするか Enter を押します。

![新規接続のスクリーンショット](../../../assets/screenshots/en/screenshot_new_client.png)

次のステップ:

- TCP のデバッグ中にスティッキーパケットの問題に遭遇した場合 → [TCP/UDP デバッグ](/ja/guide/tcp-udp)、またはより詳しい [TCP スティッキーパケット](/ja/tcp-sticky-packet)ガイドをお読みください
- 対向側の応答の模擬、定期送信、負荷テストが必要な場合 → [負荷テスト](/ja/guide/stress)をお読みください
