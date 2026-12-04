---
title: "TCP/UDP 負荷テスト - QPS と p99 レイテンシー"
description: "Ping-Pong とスループットモード、短 / 長接続、ペイロードテンプレート、リアルタイム QPS、p50/p95/p99 レイテンシー、CSV 出力に対応した TCP/UDP 負荷テスト。"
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
            "operatingSystem": "Windows 10+, macOS 10.15+, Linux",
            "description": "TCP/UDP 負荷エンジンを内蔵したネットワーク診断ツール。Ping-Pong とスループットモード、リアルタイム QPS、p50/p95/p99 レイテンシー、CSV 出力に対応します。",
            "url": "https://netassistant.trydo.top/ja/tcp-stress-test",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "TCP サーバーの負荷テストはどう行いますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "負荷テストページを開き、対象、並列数、送信レート、ペイロードを入力し、モードと接続タイプを選んで開始します。"
                }
              },
              {
                "@type": "Question",
                "name": "QPS と p99 レイテンシーのどちらを見るべきですか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "両方です。QPS はスループットを、p99 はテールレイテンシーを示します。片方だけを見ると誤った結論につながることがあります。"
                }
              },
              {
                "@type": "Question",
                "name": "UDP の負荷テストに対応していますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "はい。TCP と UDP の両方が Ping-Pong とスループットモードに対応しています。"
                }
              },
              {
                "@type": "Question",
                "name": "短接続に対応していますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "はい。短接続はリクエストごとに新しい接続を作成し、長接続は接続を再利用します。"
                }
              },
              {
                "@type": "Question",
                "name": "レポートを出力できますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "はい。QPS、レイテンシーパーセンタイル、失敗理由を含む CSV を出力できます。"
                }
              },
              {
                "@type": "Question",
                "name": "JMeter や wrk との違いは何ですか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "JMeter と wrk はスクリプト、分散テスト、CI に適しています。NetAssistant は GUI ベースの生の TCP/UDP 検証に適しています。"
                }
              }
            ]
          }
        ]
      }
---

# TCP/UDP 負荷テスト: QPS、p99 レイテンシー、失敗の内訳

サーバーが並列処理をさばけるかは、勘では判断できません。NetAssistant には TCP/UDP 負荷エンジンが内蔵されています。対象、並列数、ペイロードを入力すれば、JMeter や wrk をインストールしたりスクリプトを書いたりせずに、QPS、p50/p95/p99 レイテンシー、失敗理由を確認できます。

エンジンは独立して動作し、トークンバケットで送信レートを制御し、短接続または長接続での Ping-Pong モードとスループットモードに対応します。

> [NetAssistant をダウンロード](/ja/download) · [負荷テストガイド](/ja/guide/stress) · [すべての機能](/ja/features)

![負荷テストの設定](../../assets/screenshots/en/screenshot_udp_stress_dark.png)

## 使いどころ

- **自前の TCP/UDP サーバー**: 並列時のスループットとレイテンシーを検証
- **デバイスの並列性**: 多数のクライアントが接続し、ハートビートを送り、再接続する様子を模擬
- **ソークテスト**: 長時間通信を流し、失敗、切断、リソース使用量を監視
- **前後比較**: 同じ設定で QPS と p99 を比較

## 2 つのモード

| モード | 動作 | 指標 | 適する用途 |
| ---- | ---- | ---- | ---- |
| Ping-Pong | 送信して応答を待つ | RTT、p50/p95/p99、平均 / 最大レイテンシー | リクエスト / レスポンス型プロトコルと API のパフォーマンス |
| スループット | 待たずに送信 | QPS、成功率、トラフィック | 最大スループットと一方向プッシュ |

接続は**短命**（リクエストごとに新しい接続）または**長命**（接続を再利用）から選べます。短接続は接続確立のコストを、長接続は持続的なスループットの評価に適しています。

## 設定手順

1. **Stress** タブを開きます
2. 対象のアドレス、ポート、同時クライアント数、送信レート、ペイロードを入力します
3. ペイロードテンプレートを使い、リクエストがすべて同一にならないようにします
4. 任意で行末文字（inherit / none / LF / CRLF）を設定します
5. 負荷モードと接続モードを選びます
6. テストを開始します。設定は保存され、次回復元されます

## ペイロードテンプレート

| テンプレート | 意味 |
| ---- | ---- |
| `${seq}` | グローバルなシーケンス番号 |
| `${worker_id}` | ワーカー ID |
| `${counter}` | ローカルカウンター |
| `${timestamp}` | タイムスタンプ |
| `${uuid}` | ランダム UUID |
| `${random:min:max}` | ランダムな整数 |

テンプレートは、サーバー側の重複排除、キャッシュ、結合によって結果が偏るのを避けるのに役立ちます。

## リアルタイム指標

- **QPS**: 現在値とピーク
- **送信統計**: 合計 / 成功 / 失敗
- **接続統計**: アクティブ（現在 / ピーク）、切断 / 再接続
- **トラフィック**: 送受信バイト数
- **レイテンシーパーセンタイル**: p50 / p95 / p99 / 平均 / 最大（Ping-Pong のみ）
- **失敗の内訳**: 接続失敗 / 送信失敗 / 受信タイムアウト / 対向側による切断 / チェックサム失敗

![負荷テスト結果](../../assets/screenshots/en/screenshot_stress.png)

失敗の内訳は単一の失敗回数より有用です。接続失敗はポート、ファイアウォール、backlog の問題を示すことが多く、受信タイムアウトはサーバーの遅さを、対向側による切断はサーバー側の切断を示します。

## CSV レポート

テスト後に QPS、レイテンシーパーセンタイル、成功 / 失敗回数、失敗理由を含む CSV レポートを出力できます。実行中のテストはいつでも停止できます。

## NetAssistant と JMeter / wrk の比較

| 観点 | NetAssistant | JMeter / wrk |
| ---- | ---- | ---- |
| 形態 | GUI ですぐに使える | スクリプト / 設定駆動 |
| プロトコル | 生の TCP/UDP | 主に HTTP。TCP はプラグインやスクリプト経由 |
| 学習コスト | 低い。パラメーターを入力するだけ | 高め。シナリオとスクリプトが必要 |
| 分散テスト | なし | あり |
| CI 連携 | 不向き | 適している |
| 適するフェーズ | 開発中の素早い検証 | 本格的な負荷テストプログラムとリグレッション |

NetAssistant は**開発中の素早い負荷テスト**向けで、JMeter や wrk の代替ではありません。分散、スクリプト化、長期的なリグレッションテストには専用の負荷テスト基盤をお使いください。

## 実践的なヒント

- 並列数を上げる前に、低負荷でウォームアップする
- 可能なら負荷生成側と対象を同じネットワークセグメントに置く
- テスト中はサーバーの CPU、メモリ、接続数、エラーログを監視する
- スループットには長接続、接続確立コストの評価には短接続を使う
- テストする権限のないサービスには決して負荷テストを行わない

## FAQ

### TCP サーバーの負荷テストはどう行いますか？

負荷テストページを開き、対象、並列数、送信レート、ペイロードを入力し、モードと接続タイプを選んで開始します。

### QPS と p99 レイテンシーのどちらを見るべきですか？

両方です。QPS はスループットを、p99 はテールレイテンシーを示します。片方だけを見ると誤った結論につながることがあります。

### UDP の負荷テストに対応していますか？

はい。TCP と UDP の両方が Ping-Pong とスループットモードに対応しています。

### 短接続に対応していますか？

はい。短接続はリクエストごとに新しい接続を作成し、長接続は接続を再利用します。

### レポートを出力できますか？

はい。QPS、レイテンシーパーセンタイル、失敗理由を含む CSV を出力できます。

### JMeter や wrk との違いは何ですか？

JMeter と wrk はスクリプト、分散テスト、CI に適しています。NetAssistant は GUI ベースの生の TCP/UDP 検証に適しています。

## 関連ページ

- [負荷テストガイド](/ja/guide/stress)
- [TCP デバッグツール](/ja/tcp-debug-tool)
- [TCP スティッキーパケット](/ja/tcp-sticky-packet)
- [すべての機能](/ja/features)
- [NetAssistant をダウンロード](/ja/download)
