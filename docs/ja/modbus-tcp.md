---
title: "Modbus TCP デバッグ - フレームと CRC16"
description: "Modbus TCP フレームを構造化された HEX として組み立てて送信し、生の応答を確認、ログを出力、ツールボックスで CRC16-Modbus を計算します。ネイティブの Modbus パーサーはありません。"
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
            "description": "Modbus TCP フレームを HEX として組み立てて送信するネットワーク診断ツール。ツールボックスの CRC16-Modbus と自動返信に対応します。",
            "url": "https://netassistant.trydo.top/ja/modbus-tcp",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "NetAssistant は Modbus プロトコルのクライアントですか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "いいえ。TCP 接続と HEX 送受信を提供するもので、ファンクションコードやデータは自分で組み立てます。"
                }
              },
              {
                "@type": "Question",
                "name": "Modbus TCP に CRC は必要ですか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "いいえ。MBAP に長さフィールドがあり、TCP が完全性を保証します。CRC16-Modbus は RTU フレーム用です。"
                }
              },
              {
                "@type": "Question",
                "name": "リクエストはどう組み立てますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "トランザクション ID + 0000 + 長さ + ユニット ID + ファンクションコード + データを連結し、HEX モードで送信します。"
                }
              },
              {
                "@type": "Question",
                "name": "Modbus スレーブを模擬できますか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "バイトレベルでは可能です。TCP サーバーで 502 を待ち受け、返信ルールで固定の HEX を返します。レジスターモデルや例外コードには実機または専用シミュレーターが必要です。"
                }
              },
              {
                "@type": "Question",
                "name": "デバイスが応答しないのはなぜですか？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "ポートが 502 か、ユニット ID が正しいか、長さフィールドが実際のバイト数と一致するか、デバイスが RTU over TCP のフレーミングを期待していないかを確認してください。"
                }
              }
            ]
          }
        ]
      }
---

# Modbus TCP デバッグ: HEX フレームで会話する

まず境界を明確にします。**NetAssistant は Modbus プロトコルのクライアントではありません**。ファンクションコード、レジスタアドレス、データモデルを理解せず、ポイントテーブルも持ちません。提供するのは TCP 接続と HEX 送受信で、Modbus 仕様に沿ってバイトを組み立てれば、ツールはそのまま送信し、応答を表示します。すべてのバイトが重要な連携作業では、かえってそのほうが直接的です。

> [NetAssistant をダウンロード](/ja/download) · [TCP デバッグツール](/ja/tcp-debug-tool) · [すべての機能](/ja/features)

![HEX 送受信](../../assets/screenshots/en/screenshot_hex.png)

## 対象ユーザー

- **PLC やゲートウェイの連携**: ポート 502 が応答するか、フレームが正しく構成されているかを確認
- **プロトコル開発**: MBAP の長さやユニット ID を含め、リクエストとレスポンスをバイト単位で比較
- **障害の再現**: 1 つのフレームを再送して、問題がフレームかアプリケーションかを判断
- **ちょっとした確認**: 1 回のデバッグのために完全な Modbus マスターをインストールするのを回避

## Modbus TCP フレームの構造

Modbus TCP フレームは MBAP ヘッダーと PDU で構成されます:

| フィールド | 長さ | 意味 |
| ---- | ---- | ---- |
| トランザクション ID | 2 バイト | リクエストとレスポンスを対応付ける。カウンターで十分 |
| プロトコル ID | 2 バイト | Modbus では常に `00 00` |
| 長さ | 2 バイト | 後続バイト数（ユニット ID + PDU） |
| ユニット ID | 1 バイト | スレーブアドレス。ゲートウェイの背後でよく使われる |
| ファンクションコード | 1 バイト | 例: 03 保持レジスター読み取り、06 単一レジスター書き込み |
| データ | N バイト | 開始アドレス、数量、値 |

注意: **Modbus TCP に CRC はありません**。完全性は TCP と MBAP の長さフィールドで担保されます。`CRC16-Modbus` は Modbus RTU のチェックサムで、RTU フレームの末尾にのみ付きます。

## 例: 保持レジスターの読み取り

ユニット 1 からアドレス 0 を起点に 10 個の保持レジスターを読む場合:

```text
00 01 00 00 00 06 01 03 00 00 00 0A
```

- `00 01`: トランザクション ID
- `00 00`: プロトコル ID
- `00 06`: 長さ = ユニット ID（1）+ ファンクションコード（1）+ データ（4）
- `01`: ユニット ID
- `03`: 保持レジスター読み取り
- `00 00`: 開始アドレス
- `00 0A`: 数量、10 レジスター

正常なレスポンスは次のようになります:

```text
00 01 00 00 00 05 01 03 02 00 64
```

`00 64` は 10 進数で 100 です。ファンクションコードが `83` になった場合、スレーブが例外を返しています。不正アドレス、不正数量、権限の問題についてはデバイスのマニュアルを確認してください。

## NetAssistant での手順

1. TCP クライアントを作成し、デバイスのポート 502 へ接続します
2. 送信エリアを HEX モードに切り替え、完全なフレームを貼り付けます
3. 送信して応答を確認します。バイトレベルの比較のため HEX 表示をオンにしておきます
4. ポーリングする場合は定期送信を有効にし、間隔をサンプリング周期に合わせます
5. スレーブを模擬する場合は、TCP サーバーをポート 502 で作成し、返信ルールでリクエストのバイトが一致したときに固定の HEX を返します

![テキストと HEX の変換](../../assets/screenshots/en/screenshot_text_hex_convert.png)

## CRC16-Modbus の使いどころ

シリアル上の Modbus RTU フレームは末尾に 2 バイトの CRC が付き、下位バイトが先です。ツールボックスの Checksum グループには `CRC16-Modbus` があり、CRC を除いた HEX バイトを貼り付けると値が得られます。NetAssistant はシリアルに対応していないため、主に次の用途で役立ちます:

- トレースやマニュアルに記載された RTU フレームを検証する
- ゲートウェイやプロトコルコンバーター用の RTU バイトを用意する

Modbus TCP フレームはこのチェックサムを必要とせず、含みません。

## FAQ

### NetAssistant は Modbus プロトコルのクライアントですか？

いいえ。TCP 接続と HEX 送受信を提供するもので、ファンクションコードやデータは自分で組み立てます。

### Modbus TCP に CRC は必要ですか？

いいえ。MBAP に長さフィールドがあり、TCP が完全性を保証します。CRC16-Modbus は RTU フレーム用です。

### リクエストはどう組み立てますか？

トランザクション ID + 0000 + 長さ + ユニット ID + ファンクションコード + データを連結し、HEX モードで送信します。

### Modbus スレーブを模擬できますか？

バイトレベルでは可能です。TCP サーバーで 502 を待ち受け、返信ルールで固定の HEX を返します。レジスターモデルや例外コードには実機または専用シミュレーターが必要です。

### デバイスが応答しないのはなぜですか？

ポートが 502 か、ユニット ID が正しいか、長さフィールドが実際のバイト数と一致するか、デバイスが RTU over TCP のフレーミングを期待していないかを確認してください。

## 関連ページ

- [HEX 送信](/ja/hex-send)
- [TCP デバッグツール](/ja/tcp-debug-tool)
- [TCP スティッキーパケット](/ja/tcp-sticky-packet)
- [Windows ネットワーク診断ツール](/ja/windows-network-debug-tool)
- [すべての機能](/ja/features)
- [NetAssistant をダウンロード](/ja/download)
