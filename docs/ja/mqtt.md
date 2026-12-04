---
title: "MQTT デバッグガイド: チュートリアル、TLS、5.0、トラブルシューティング"
description: "NetAssistant の MQTT デバッグガイド。broker への接続、サブスクライブとパブリッシュ、TLS の設定、MQTT 5.0 セッションと QoS／retain／遺言メッセージの検証、障害時のトラブルシューティングをタスク別にまとめています。"
---

# MQTT デバッグガイド: 接続からトラブルシューティングまで

このページでは、MQTT に関する内容をタスク別に整理しています。初めての方はクイックスタートから始めてください。接続はできるもののメッセージや証明書で困っている場合は、トラブルシューティングと TLS に直接進んでください。ツールの選定中であれば、比較の概要をご覧ください。

## クイックスタート

1. [NetAssistant をダウンロードしてインストール](/ja/download)（Windows、macOS、Linux に対応）
2. [MQTT チュートリアル](/ja/guide/mqtt)に沿って接続を作成し、サブスクライブして最初のメッセージをパブリッシュ
3. 接続できない、またはメッセージを受信できない場合は [MQTT トラブルシューティング](/ja/mqtt-troubleshooting)を確認
4. 暗号化接続では、[MQTT TLS の設定](/ja/mqtt-tls)で証明書の検証モードを選択

## タスク別にページを探す

| やりたいこと | 参照先 |
| ---- | ---- |
| クライアントが対応している機能を知りたい | [MQTT クライアント](/ja/mqtt-client) |
| 初めて broker に接続し、サブスクライブとパブリッシュを行う | [MQTT チュートリアル](/ja/guide/mqtt) |
| TLS、自己署名証明書、相互認証を設定する | [MQTT TLS](/ja/mqtt-tls) |
| セッション有効期限、受信最大数、理由コードを使う | [MQTT 5.0](/ja/mqtt-5) |
| QoS、retain、遺言メッセージ、ワイルドカードを検証する | [MQTT テストのシナリオ](/ja/mqtt-testing) |
| 接続拒否、サブスクリプション失敗、メッセージが届かない | [MQTT トラブルシューティング](/ja/mqtt-troubleshooting) |
| Windows / macOS / Linux にインストールする | [Windows](/ja/mqtt-client-windows)、[macOS](/ja/mqtt-client-mac)、[Linux](/ja/mqtt-client-linux) |
| MQTTX、Explorer、MQTT.fx と比較する | [MQTT クライアント比較](/ja/compare/) |
| ポート、Client ID、QoS などの疑問をすばやく確認する | [MQTT FAQ](/ja/mqtt-faq) |

## 対応機能の概要

- プロトコルバージョン: MQTT 3.1.1 と 5.0。同じ接続設定内で切り替え可能
- トランスポート: `mqtt://`（1883）、`mqtts://`（8883）、`ws://`（8083）、`wss://`（8084）。MQTT over WebSocket はパスを設定可能（既定 `/mqtt`）。TLS は `mqtts://` と `wss://` の両方で、システムルート、カスタム CA、検証スキップ、相互 TLS に対応
- 送受信: QoS 0/1/2、retain、遺言メッセージ、ワイルドカードサブスクリプション、サブスクリプション単位のスイッチ
- 5.0: Clean Start、セッション有効期限、受信最大数、connect／subscribe／publish の理由コード
- デバッグ: メッセージ検索、トピックまたはプレフィックスで絞り込むセッションのトピックツリー、お気に入り、TXT / JSON / CSV エクスポート、自動返信、定期送信
- 制限: 独立した WebSocket プロトコルクライアント、スクリプト、共有サブスクリプション、MQTT の負荷テストには対応していません

すべての設定については [MQTT クライアント](/ja/mqtt-client)をご覧ください。

## プラットフォーム別インストール

| プラットフォーム | インストール方法 |
| ---- | ---- |
| Windows | winget、インストーラー、ポータブル zip。[Windows 版](/ja/mqtt-client-windows)をご覧ください |
| macOS | ユニバーサル DMG または zip。[macOS 版](/ja/mqtt-client-mac)をご覧ください |
| Linux | deb、AppImage、tar.gz。[Linux 版](/ja/mqtt-client-linux)をご覧ください |

## 選定と比較

- [MQTT クライアント比較の概要](/ja/compare/): MQTTX、MQTT Explorer、MQTT.fx、NetAssistant の比較と、それぞれの向き不向き
- [MQTTX との比較](/ja/comparison-mqttx): スクリプト、完全な 5.0、データ可視化の違い
- [MQTT Explorer との比較](/ja/compare/mqtt-explorer): セッションのトピックツリーか broker 全体のトピックツリーか
- [MQTT.fx との比較](/ja/compare/mqtt-fx): 商用ライセンスか、無料のオープンソースか

## おすすめの読み進め方

- 初めての方: チュートリアル → クライアント → トラブルシューティング
- プラットフォーム／バックエンド: 5.0 → テストのシナリオ → トラブルシューティング
- 現場／ハードウェア: Windows または Linux のインストールページ → チュートリアル → TLS
- ツールの選定: 比較の概要 → 該当する競合製品との比較 → クライアント

## 関連ページ

- [MQTT クライアント](/ja/mqtt-client)
- [MQTT チュートリアル](/ja/guide/mqtt)
- [MQTT FAQ](/ja/mqtt-faq)
- [NetAssistant をダウンロード](/ja/download)
