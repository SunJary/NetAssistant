---
title: "MQTT クライアント比較: MQTTX、Explorer、MQTT.fx"
description: "4 つの MQTT クライアントを比較。スクリプトと完全な 5.0 なら MQTTX、broker 全体のトピックツリーなら MQTT Explorer、商用の MQTT.fx、そして TCP/UDP も備えた無料の軽量クライアント NetAssistant を紹介します。"
---

# MQTT クライアント比較: 最適な MQTT クライアントの選び方

MQTT クライアントの選択に唯一の答えはありません。違いは 4 つのポイントに集約されます。無料かどうか、どれだけリソースを使うか、スクリプトや完全な 5.0 が必要か、そして broker を閲覧するのか、トラブルシューティングのためにメッセージを観察するのか、です。まず結論を、続いてシナリオを示します。

## 結論

| ツール | ライセンス | スタック | プロトコル範囲 | UI モデル | 向いている用途 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| MQTTX | 無料・オープンソース | Electron | MQTT（TCP / TLS / WebSocket） | チャット形式の送受信 + スクリプト | フル機能のデバッグ、スクリプト、自動化 |
| MQTT Explorer | 無料・オープンソース | Electron | MQTT | トピックツリー + 数値チャート | broker 構造の閲覧、retain されたメッセージの整理 |
| MQTT.fx | 商用、試用版あり | Java | MQTT | トピックブラウザー + メッセージエディター | 既存ライセンス、完全な 5.0 ツール |
| NetAssistant | 無料・オープンソース（Apache-2.0） | Rust ネイティブ | TCP/UDP + MQTT（TCP / TLS / WebSocket） | メッセージストリーム + セッションのトピックツリー | 軽量な現場作業、TCP/UDP を併用したデバッグ |

## シナリオ別の選択

- **スクリプト、データ可視化、完全な 5.0 プロパティが必要**: [MQTTX](/ja/comparison-mqttx)を選択
- **broker 上のトピックを把握し、retain されたメッセージを一括整理したい**: [MQTT Explorer](/ja/compare/mqtt-explorer)を選択
- **会社がすでにライセンスを保有し、チームのワークフローが固まっている**: [MQTT.fx](/ja/compare/mqtt-fx)を使い続ける
- **無料で低メモリ、TCP/UDP と MQTT を 1 か所にまとめたい**: [NetAssistant](/ja/mqtt-client)を選択
- **接続、サブスクリプション、メッセージを素早く確認するだけでよい**: NetAssistant で十分です。[ダウンロードページ](/ja/download)からインストールしてください

## 主な違い

### リソース使用量

Electron クライアントはより多くの機能を詰め込みますが、通常は常駐メモリが大きくなります。Rust ネイティブの NetAssistant は約 20MB で、低スペックの現場マシン、リモートデスクトップ、常時起動に適しています。実際の使用量はシステムやメッセージ量に依存するため、ご自身の環境で測定してください。

### トランスポートとプロトコル

MQTTX は WebSocket に対応しており、クラウドプラットフォームへのアクセスに適しています。NetAssistant も `mqtt://` と `mqtts://` に加えて `ws://` と `wss://` による MQTT over WebSocket（パスは既定で `/mqtt`）に対応し、TCP/UDP のクライアントとサーバーを MQTT と同じアプリにまとめています。MQTT Explorer と MQTT.fx は主に MQTT 自体に焦点を当てています。

### UI モデル

broker 全体のトピックツリーは、retain された値を含む名前空間全体の閲覧に適しています。メッセージストリームとセッションのトピックツリーは、送受信の順序を観察し、デバッグ対象のトピックまで絞り込むのに適しています。構造の把握に Explorer、メッセージの観察に NetAssistant や MQTTX と、両方をインストールする人も多くいます。

### MQTT 5.0 の対応範囲

MQTTX と MQTT.fx はより充実した 5.0 対応を備えています。NetAssistant は Clean Start、セッション有効期限、受信最大数、一般的な理由コードを提供しますが、ユーザープロパティ、Will Delay、共有サブスクリプションなどの高度な機能は提供しません。完全な 5.0 が必要な場合は前者 2 つを選んでください。

### 負荷テスト

NetAssistant の負荷テストは TCP/UDP のみを対象としており、MQTT にはまだ対応していません。MQTT の同時接続数やスループットのテストには MQTTX Bench や emqtt_bench を使用してください。

## 詳細な比較

- [NetAssistant と MQTTX](/ja/comparison-mqttx)
- [NetAssistant と MQTT Explorer](/ja/compare/mqtt-explorer)
- [NetAssistant と MQTT.fx](/ja/compare/mqtt-fx)
- [NetAssistant と NetAssist](/ja/compare/netassist)

## 次のステップ

- NetAssistant の MQTT モードでできることを知る: [MQTT クライアント](/ja/mqtt-client)
- ゼロから broker に接続する: [MQTT チュートリアル](/ja/guide/mqtt)
- よくある疑問への手早い回答: [MQTT FAQ](/ja/mqtt-faq)
- [NetAssistant をダウンロード](/ja/download)
