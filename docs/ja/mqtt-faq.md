---
title: "MQTT FAQ - クライアント、ポート、TLS、サブスクリプションの疑問"
description: "MQTT クライアントの FAQ。クライアントの選び方、MQTT の既定ポート（1883 か 8883）、Client ID、TLS、retain、QoS、サブスクライブしてもメッセージが届かない理由を解説します。"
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
            "name": "最適な MQTT クライアントは？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "スクリプト、データ可視化、完全な 5.0 機能が必要なら MQTTX、broker 全体のトピックツリーと retain 値の管理が必要なら MQTT Explorer、商用ライセンスをすでに持っているなら MQTT.fx、無料の軽量クライアントで TCP/UDP と MQTT のデバッグを 1 つのアプリにまとめたいなら NetAssistant を選んでください。"
            }
          },
          {
            "@type": "Question",
            "name": "MQTT の既定ポートは？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "平文の MQTT は既定で 1883、TLS は 8883、WebSocket は一般に 8083/8084 を使用します。NetAssistant は mqtt://、mqtts://、ws://、wss:// で 4 つすべてに対応し、WebSocket パスを設定できます（既定は /mqtt）。"
            }
          },
          {
            "@type": "Question",
            "name": "Client ID は再利用できますか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Client ID は同じ broker 上で一意でなければなりません。再利用すると、新しい接続が以前のクライアントを切断します。NetAssistant で接続を複製すると、新しい Client ID が自動生成されます。"
            }
          },
          {
            "@type": "Question",
            "name": "MQTT 3.1.1 と 5.0 のどちらを使うべきですか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "古いデバイス、古い broker、基本的なパブリッシュ／サブスクライブには 3.1.1 を使用します。セッション有効期限、受信最大数、より具体的な失敗理由コードが必要な場合は 5.0 を使用してください。NetAssistant の既定は 5.0 です。"
            }
          },
          {
            "@type": "Question",
            "name": "MQTT の TLS はどう設定しますか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "mqtts://（8883）または wss://（8084）を選択し、パブリック CA ならシステムルート、プライベート CA ならカスタム CA、一時的な自己署名テストに限り検証スキップを選びます。相互 TLS が必要な場合はクライアント証明書と秘密鍵を追加してください。"
            }
          },
          {
            "@type": "Question",
            "name": "サブスクライブ後にメッセージが届かないのはなぜですか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "サブスクリプションのスイッチ、トピックがフィルターに一致するか、retain、QoS、パブリッシュ側の ACL、セッション設定を確認し、mosquitto_sub や別のクライアントで突き合わせてください。"
            }
          },
          {
            "@type": "Question",
            "name": "retain されたメッセージを消すには？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "retain を有効にして同じトピックへ空のペイロードをパブリッシュすると、broker が retain されたメッセージを削除します。"
            }
          },
          {
            "@type": "Question",
            "name": "QoS 1 のメッセージが重複するのはなぜですか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "QoS 1 は少なくとも 1 回の配信なので、再送や再接続で重複が発生することがあり、アプリケーション側で重複を排除する必要があります。ちょうど 1 回を保証するのは QoS 2 だけです。"
            }
          },
          {
            "@type": "Question",
            "name": "遺言メッセージはいつ送信されますか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "ネットワーク断、プロセスの強制終了、キープアライブのタイムアウトなど、異常な切断のときだけ送信されます。意図的な切断では送信されません。"
            }
          },
          {
            "@type": "Question",
            "name": "NetAssistant は MQTT の負荷テストに対応していますか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "まだ対応していません。NetAssistant の負荷テストエンジンは TCP/UDP のみを対象としています。MQTT の負荷テストには MQTTX Bench や `emqtt_bench` を使用してください。"
            }
          },
          {
            "@type": "Question",
            "name": "MQTT クライアントとは？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "MQTT クライアントは、broker に接続してトピックをサブスクライブし、メッセージをパブリッシュして通信を表示するツールです。デバイス統合時のデバイスのレポートやプラットフォームのコマンドを確認したり、プラットフォーム開発中の不具合を再現したりするのに使います。"
            }
          },
          {
            "@type": "Question",
            "name": "NetAssistant は無料ですか？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "はい。Apache-2.0 の無料オープンソースで、試用期間やライセンス管理はありません。"
            }
          },
          {
            "@type": "Question",
            "name": "対応プラットフォームは？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Windows 10/11、Ubuntu 22.04 以降、macOS 10.15 以降に対応し、x64 と ARM64 の両方をカバーしています。"
            }
          },
          {
            "@type": "Question",
            "name": "接続が拒否された場合は？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "まずポートに到達できるか、アドレス・接続方式・ポートが一致しているか、Client ID が一意か、アカウントに権限があるかを確認し、CONNACK のリターンコードまたは 5.0 の理由コードで原因を特定します。詳しくは [MQTT トラブルシューティング](/ja/mqtt-troubleshooting)をご覧ください。"
            }
          },
          {
            "@type": "Question",
            "name": "オフラインメッセージを受信するには？",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "固定の Client ID を使い、永続セッションを維持します。3.1.1 では Clean Session をオフに、5.0 では Clean Start をオフにしてセッション有効期限を 0 より大きく設定すると、broker がオフラインメッセージを保持します。"
            }
          }
        ]
      }
---

# MQTT FAQ: クライアントの選択、接続、サブスクリプション

このページでは、クライアントの選択、接続、サブスクライブやパブリッシュの際によく出る疑問を、短い回答と詳しい解説ページへのリンクとともにまとめています。手順の詳細は各トピックのページにあり、このページでは長いチュートリアルは繰り返しません。

## クライアントの選択

### MQTT クライアントとは？

MQTT クライアントは、broker に接続してトピックをサブスクライブし、メッセージをパブリッシュして通信を表示するツールです。デバイス統合時のデバイスのレポートやプラットフォームのコマンドを確認したり、プラットフォーム開発中の不具合を再現したりするのに使います。

### 最適な MQTT クライアントは？

| 要件 | おすすめ |
| ---- | ---- |
| スクリプト、データ可視化、完全な 5.0 | MQTTX |
| broker 全体のトピックツリー、retain の整理、数値チャート | MQTT Explorer |
| 購入済みの商用ライセンス、完全な 5.0 ツールチェーン | MQTT.fx |
| 無料のオープンソース、軽量、メッセージストリーム＋セッションのトピックツリー、TCP/UDP と MQTT を 1 つのアプリで | NetAssistant |

すべてのシナリオを 1 つのツールでカバーすることはできません。日常的なパブリッシュとサブスクライブには軽量クライアントがリソースを節約します。NetAssistant のトピックビューは正確なトピックまたはプレフィックスでストリームを絞り込めますが、broker の retain 構造を把握するのは MQTT Explorer の方が今でも直接的です。

### NetAssistant は無料ですか？

はい。Apache-2.0 の無料オープンソースで、試用期間やライセンス管理はありません。

### 対応プラットフォームは？

Windows 10/11、Ubuntu 22.04 以降、macOS 10.15 以降に対応し、x64 と ARM64 の両方をカバーしています。

## 接続に関する疑問

### MQTT の既定ポートは？

平文の MQTT は既定で 1883、TLS は 8883、WebSocket は一般に 8083/8084 を使用します。NetAssistant は mqtt://、mqtts://、ws://、wss:// で 4 つすべてに対応し、WebSocket パスを設定できます（既定は /mqtt）。

### Client ID は再利用できますか？

いいえ。Client ID は同じ broker 上で一意でなければなりません。再利用すると、新しい接続が以前のクライアントを切断します。接続を複製すると新しい ID が自動生成されます。

### MQTT 3.1.1 と 5.0 のどちらを使うべきですか？

古いデバイス、古い broker、基本的なパブリッシュ／サブスクライブには 3.1.1 を使用します。セッション有効期限、受信最大数、より具体的な理由コードが必要な場合は 5.0 を使用してください。NetAssistant の既定は 5.0 です。

### MQTT の TLS はどう設定しますか？

mqtts://（8883）または wss://（8084）を選択し、パブリック CA ならシステムルート、プライベート CA ならカスタム CA、一時的な自己署名テストに限り検証スキップを選びます。相互 TLS が必要な場合はクライアント証明書と秘密鍵を追加してください。

### 接続が拒否された場合は？

まずポートに到達できるか、アドレス・接続方式・ポートが一致しているか、Client ID が一意か、アカウントに権限があるかを確認し、CONNACK のリターンコードまたは 5.0 の理由コードで原因を特定します。詳しくは [MQTT トラブルシューティング](/ja/mqtt-troubleshooting)をご覧ください。

## サブスクライブとパブリッシュ

### サブスクライブ後にメッセージが届かないのはなぜですか？

MQTT のサブスクライブは成功しても何も配信されないことがあります。順に、サブスクリプションのスイッチ、パブリッシュトピックがフィルターに一致するか、retain、QoS、パブリッシュ側の ACL、セッション設定を確認し、最後に `mosquitto_sub` や別のクライアントで突き合わせてください。

### retain されたメッセージを消すには？

retain を有効にして同じトピックへ空のペイロードをパブリッシュすると、broker が retain されたメッセージを削除します。

### QoS 1 のメッセージが重複するのはなぜですか？

QoS 1 は少なくとも 1 回の配信なので、再送や再接続で重複が発生することがあり、アプリケーション側で重複を排除する必要があります。ちょうど 1 回を保証するのは QoS 2 だけです。

### 遺言メッセージはいつ送信されますか？

ネットワーク断、プロセスの強制終了、キープアライブのタイムアウトなど、異常な切断のときだけ送信されます。意図的な切断では送信されません。

### オフラインメッセージを受信するには？

固定の Client ID を使い、永続セッションを維持します。3.1.1 では Clean Session をオフに、5.0 では Clean Start をオフにしてセッション有効期限を 0 より大きく設定すると、broker がオフラインメッセージを保持します。

### NetAssistant は MQTT の負荷テストに対応していますか？

まだ対応していません。NetAssistant の負荷テストエンジンは TCP/UDP のみを対象としています。MQTT の負荷テストには MQTTX Bench や `emqtt_bench` を使用してください。

## 次のステップ

- ゼロから broker に接続する: [MQTT チュートリアル](/ja/guide/mqtt)
- 機能と設定の全体像: [MQTT クライアント](/ja/mqtt-client)
- TLS と相互認証: [MQTT TLS](/ja/mqtt-tls)
- 5.0 のセッションと理由コード: [MQTT 5.0](/ja/mqtt-5)
- テストのシナリオ: [QoS、retain、遺言メッセージの確認](/ja/mqtt-testing)
- プラットフォーム別インストール: [Windows](/ja/mqtt-client-windows)、[macOS](/ja/mqtt-client-mac)、[Linux](/ja/mqtt-client-linux)
- MQTT.fx との違い: [MQTT.fx との比較](/ja/compare/mqtt-fx)
- すべての選択肢: [MQTT クライアント比較の概要](/ja/compare/)
- [NetAssistant をダウンロード](/ja/download)
