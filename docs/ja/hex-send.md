---
title: "HEX 送信 - HEX ペイロードと ASCII 変換"
description: "HEX モードで生バイトを送信し、テキストと HEX をバイト単位で変換、印字できないバイトをエスケープし、ファイルからペイロードを読み込みます。無料のクロスプラットフォーム。"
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
            "description": "HEX 送受信、バイト単位のテキスト / HEX 変換、印字できないバイトのエスケープ、ファイルペイロードを備えたネットワーク診断ツール。",
            "url": "https://netassistant.trydo.top/ja/hex-send",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "テキスト送信と HEX 送信の違いは何ですか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "テキストは入力を UTF-8 としてエンコードし、HEX は 16 進数のバイトとして解釈してそのまま送信します。"
                }
              },
              {
                "@type": "Question",
                "name": "テキストと HEX をどう変換しますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "モードを切り替えるとペイロード全体が変換されます。メッセージメニューとツールボックスでは、バイト単位の単発変換もできます。"
                }
              },
              {
                "@type": "Question",
                "name": "印字できないバイトはどう表示されますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "\\xNN としてエスケープされます。たとえば 0x00 は \\x00 になります。"
                }
              },
              {
                "@type": "Question",
                "name": "ファイルの内容を送信できますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "はい。ファイルソースは UTF-8 / GBK / ANSI に対応し、上限は 1 MiB です。"
                }
              },
              {
                "@type": "Question",
                "name": "シリアル経由の HEX 送信に対応していますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "いいえ。HEX 送受信は TCP/UDP/MQTT 上で動作します。NetAssistant はシリアルに対応していません。"
                }
              }
            ]
          }
        ]
      }
---

# HEX 送信: 送信するすべてのバイトを制御する

テキストモードは JSON、AT コマンド、ログには十分ですが、バイナリプロトコルは文字列を理解しません。`AA 55` のようなフレームヘッダー、`0x00 0x0A` のようなレジスタアドレス、`0D 0A` のような終端は、バイトとして送る必要があります。NetAssistant の **HEX モード**は生バイトを送信します。「AA 55」という文字をテキストとして送るのではありません。

> [NetAssistant をダウンロード](/ja/download) · [TCP デバッグツール](/ja/tcp-debug-tool) · [すべての機能](/ja/features)

![HEX 送受信](../../assets/screenshots/en/screenshot_hex.png)

## 対象ユーザー

- **バイナリプロトコルの連携**: 独自のヘッダー、長さ、コマンドバイト、チェックサム
- **デバイスコマンド**: `0x00` や印字できないデータを含むフレーム
- **プロトコルの再送**: キャプチャやマニュアルのフレームを貼り付け、変更せずに再送
- **チェックサムの確認**: 送信前に CRC を計算し、応答と比較

## テキストモードと HEX モード

| モード | `41 42` が送る内容 | 適する用途 |
| ---- | ---- | ---- |
| テキスト | `4`、`1`、スペース、`4`、`2` の UTF-8 バイト | JSON、AT コマンド、読めるログ |
| HEX | `0x41` `0x42` の 2 バイト | バイナリフレーム、固定長プロトコル、チェックサム |

最もよくある誤りは、フレームを HEX で書いたのにモードを切り替え忘れ、対向側が ASCII 文字列を受信してしまうことです。送信前にモードを確認し、受信エリアの表示形式も確認してください。

## 変換とエスケープ

- 送信エリアをテキストと HEX で切り替えると、ペイロードが UTF-8 として変換されます
- メッセージのコンテキストメニューに **Convert to Hex / Convert to Text** があり、コピー可能なウィンドウで結果を表示します
- ツールボックスの Convert グループには、テキスト → HEX と HEX → テキストの個別ブロックがあります
- 印字できないバイトは `\xNN` としてエスケープされ、往復変換はバイト単位で一致します
- 選択範囲またはメッセージ全体に 6 種のチェックサムを適用できます: XOR / Sum8 / LRC / CRC16-Modbus / CRC16-CCITT-FALSE / CRC32

![テキストと HEX の変換](../../assets/screenshots/en/screenshot_text_hex_convert.png)

## 完全な送信ワークフロー

独自フレーム `AA 55 | length | command | data | CRC16` を例にします:

1. チェックサムを除いてバイトを組み立てます（例: `AA 55 04 01 00 02 03 04`）
2. ツールボックスの Checksum グループに貼り付け、CRC16 の結果を読み取ります
3. プロトコルが要求するバイトオーダーでチェックサムを付加します
4. HEX モードに切り替え、完全なフレームを貼り付けて送信します
5. 受信エリアを HEX 表示のままにし、応答をバイト単位で比較します

繰り返しのコマンドには定期送信を有効にするか、リクエストのバイトが一致したときに固定フレームを返す返信ルールを使います。

## ファイルソース

ファームウェアやパケットキャプチャから出力した長いフレームは、手作業のコピー & ペーストを避けられます。ファイルソースはローカルファイルを送信エリアに読み込み、UTF-8 / GBK / ANSI のデコードとプレビューに対応し、読みやすいファイルサイズを表示し、1 ファイルあたり最大 **1 MiB** まで受け付けます。

## FAQ

### テキスト送信と HEX 送信の違いは何ですか？

テキストは入力を UTF-8 としてエンコードし、HEX は 16 進数のバイトとして解釈してそのまま送信します。

### テキストと HEX をどう変換しますか？

モードを切り替えるとペイロード全体が変換されます。メッセージメニューとツールボックスでは、バイト単位の単発変換もできます。

### 印字できないバイトはどう表示されますか？

`\xNN` としてエスケープされます。たとえば `0x00` は `\x00` になります。

### ファイルの内容を送信できますか？

はい。ファイルソースは UTF-8 / GBK / ANSI に対応し、上限は 1 MiB です。

### シリアル経由の HEX 送信に対応していますか？

いいえ。HEX 送受信は TCP/UDP/MQTT 上で動作します。NetAssistant はシリアルに対応していません。

## 関連ページ

- [Modbus TCP デバッグ](/ja/modbus-tcp)
- [TCP デバッグツール](/ja/tcp-debug-tool)
- [TCP スティッキーパケット](/ja/tcp-sticky-packet)
- [Windows ネットワーク診断ツール](/ja/windows-network-debug-tool)
- [すべての機能](/ja/features)
- [NetAssistant をダウンロード](/ja/download)
