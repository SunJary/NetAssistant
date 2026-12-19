---
title: メッセージ処理の入門とレシピ
description: "NetAssistant の表示パイプラインを初めて書く人向けの入門です。Base64 から二重 SM4 エンベロープまで 9 つの実行可能な例と、エラー対処表をまとめました。"
---

# メッセージ処理の入門とレシピ

本文書は、パイプラインを初めて書く人向けのガイドです。1 つのフレームから始めて、少しずつグラフを作れるようにし、その後はシナリオ別に既成のレシピを参照できます。
各例の入力・ステップ・出力はすべて回帰テスト（`src/pipeline/tests_vectors.rs` の
`cookbook_cases` / `cookbook_errors`）で検証済みなので、そのままパイプラインエディタにコピーして再現できます。

完全な文法と関数表は[言語リファレンス](/ja/pipeline-language)をご覧ください。

## まず理解したいこと：主値 `self`

パイプラインは**1 本のデータ処理ライン**です。各ステップは前のステップの結果（「主値」と呼び、`self` と書きます）を受け取り、
処理してから次のステップに渡します。引数なしの関数呼び出しは、既定では `self` を処理しています：

```
base64_decode      ← 也就是 base64_decode(self)
```

そのため短いパイプラインは 1 行 1 ステップで、引数を書かずに済みます。中間結果を残したいときは `let` で名前を付けます。
エディタのプレビューにある trace は各ステップの主値の型と内容を表示するので、詰まったらまずそれを見てください。

## 5 分で入門：Base64 フレームから温度値を取得

**入力**（受信フレームの内容）：

```
eyJkZXZpY2VJZCI6IlNOLTAwMDEiLCJkYXRhIjp7InRlbXAiOjI1LjV9fQ==
```

**パイプライン**：

```
base64_decode
json_parse
get("/data/temp")
float(self)
```

**出力**：`25.5`

主値の変化：

| ステップ | 主値の型 | 内容 |
|---|---|---|
| 起点 | bytes | Base64 テキスト |
| `base64_decode` | bytes | `{"deviceId":"SN-0001","data":{"temp":25.5}}` |
| `json_parse` | json | 上と同じ JSON オブジェクト |
| `get("/data/temp")` | json | `25.5`（数値） |
| `float(self)` | number | `25.5` |

ここまでできれば、このステップを「グラフ」の縦軸に設定できます。

## JSON ペイロードのフィールドをグラフ化する

**入力**：`{"a":67}`（1 フレームに 1 つの数値。たとえばデバイスが報告する温度）

「グラフ」ダイアログで縦軸の「フィールド取得」→「JSON フィールド」→ `a` をクリックすると、2 つの欄は次のようになります：

| 欄 | 式 | 意味 |
|---|---|---|
| 横軸 | `rx.received_at` | 受信時刻（epoch 秒） |
| 縦軸 | `float(json_parse["a"])` | 主値を JSON として解析し、`a` を取り出して数値に変換 |

手書きでも同じです。`json_parse` を括弧なしで書くと「現在の主値を処理する」意味になり、`["a"]` は添字によるフィールド取得です。
入れ子のフィールドは階層ごとに書きます：`float(json_parse["data"]["temp"])`。

注意点が 2 つあります：

- グラフの x / y は**単一の式**で、`let` も複数行も書けません（エラーも列番号だけで、「第 N ステップ」はありません）。
- 言語にメンバーアクセスはなく、`self.a` は「未定義の識別子」エラーになります。

先に復号 / Base64 デコードが必要な場合は、「データビュー」でパイプラインを 1 つ選び、デコードと解析をパイプラインに任せます。
縦軸はやはり `float(json_parse["a"])` と書くだけで、このときの `self` はパイプラインの出力です。

書いたら「試算」の 1 行を確認してください。直近に受信したメッセージで 1 回計算し、ヒットした値・時刻・データの出所
（元のフレーム / パイプライン名）を表示し、失敗した場合は理由をそのまま示します。メッセージバブルを右クリック →
「グラフの縦軸に設定」で、このメッセージのフィールドから直接選ぶこともできます。

## レシピ

### 1. バイナリフレーム：長さを読んでからフィールドを切り出す

**入力**（16 進数）：`00 05 48 65 6C 6C 6F`

```
let frame = self
let len = int(u16be(frame, 0))
text_of(slice(frame, 2, 2 + len))
```

**出力**：`Hello`

要点：`u16be(frame, 0)` はオフセット 0 からビッグエンディアンの 16 ビットを読みます。`slice(データ, 開始, 終了)` は半開区間（開始を含み終了を含まない）です。
まず `let frame = self` で元のフレームを保存してください。そうしないと、主値が上書きされた後に元のバイトを取り出せません。

### 2. CRC16/MODBUS チェックサム

**入力**（16 進数）：`31 32 33 34 35 36 37 38 39`（ASCII の `123456789`）

```
crc16_modbus
```

**出力**：`4b37`

これは CRC16/MODBUS の標準チェック値 `0x4B37` です。`crc16_modbus` が返すのは 16 進数テキストなので、
フレーム内のチェックサムフィールドと比較するときは、同じデータ区間をそれぞれ切り出して計算し、`==` でテキストを比較します。

### 3. AES-128-CBC の復号

**入力**（Base64 暗号文）：`DYWqPAMQHEk7O2nSn7yGTQ==`

```
base64_decode
aes_decrypt(key: hex_decode("000102030405060708090a0b0c0d0e0f"), mode: "cbc", iv_hex: "101112131415161718191a1b1c1d1e1f", padding: "pkcs7")
```

**出力**：`hello pipeline!`

要点：`iv_hex` は 16 進数テキストを受け取ります。`key:` はバイトを受け取るので、鍵は先に `hex_decode` でデコードします。
実際に使うときは `hex_decode("…")` を `hex_decode(secret.名字)` に置き換えれば、鍵をパイプラインに書かずに済みます。

### 4. ミリ秒タイムスタンプを秒に正規化

**入力**：

```json
{"timestamp":1797504000000}
```

```
json_parse
get("/timestamp")
self / 1000
```

**出力**：`1797504000`

グラフの横軸に必要なのは epoch 秒です。この種のミリ秒タイムスタンプは、先に 1000 で割ってからグラフに入れます。

### 5. 正規表現でログのフィールドを抽出

**入力**（テキスト）：`temp=25.5 hum=61.2`

```
regex_capture(self, "temp=([0-9.]+)")
float(self)
```

**出力**：`25.5`

`regex_capture(テキスト, 正規表現, グループ番号?)` は既定で 1 番目のキャプチャグループを取得します。正規表現が誤っている場合は、
黙って空を返すのではなく「正则未匹配」というエラーになります。

### 6. フィールドがない場合のフォールバック

**入力**：

```json
{"a":1}
```

```
json_parse
if(has("/b"), get("/b"), 0)
```

**出力**：`0`

`has` は 0/1 を返し、`if` はヒットした分岐だけを評価するため、`get("/b")` がフィールド不在でエラーになることはありません。
なお `coalesce(get("/b"), 0)` はこの用途に**使えません**。`0` は空値とみなされるため、最終的に
「coalesce 没有任何可用值」というエラーになります。

### 7. JSON を新しいフィールドに組み替える

**入力**：

```json
{"temp":25.5}
```

```
json_parse
set("/value", get("/temp"))
json_stringify
```

**出力**：`{"temp":25.5,"value":25.5}`

`set` が書き込めるのは既存の親ノードだけです。トップレベルの新しいフィールドを作るときは `json_wrap` で 1 層包んでください。

### 8. 二重エンベロープ：SM3 で Kout を導出し、SM4-CBC を 2 層復号する

**入力**（受信フレーム内のエンベロープ JSON）：

```json
{"cipher":"k6a9QWMeD+vaUy2gVD+3ejZaBxo2nA8gT5bPzsElyMHifQJLJjlBlVxmO+SwGWHmTv2n881gZBEbMCwdvzoky7leR9wSbIMk+g36SX5YIDuT+tJR/edD0Ec55zpb4fsL6IlxFeZbmlD+mckTj/MrecwfUt2GOffH3j4/uX3BvwEdaSESJ2/Irn0UVZ3XRSabpXSBDgFiYlseBaEVtbrdH0UrR3b1/adU1Z8IyHsbqv9PMt2LcImtKTq8LiTS4Wt0o/HYhdZWHi6Q3S3AW9KSyqJ0GthYldZwTJQDenYk4TbKbbM6QsGMtjlzAgDF/rRDTzNx09Ihk6J33u8/N0eZ/FhaJokmKPlC85l1eKDOHvSe4ywDCe+cFyLvpnfvJdLXVeRWSvGqDwQS7lbH3gwIaQ==","factor":"b5b442d744a2a2ce8262637b0389b244"}
```

```
json_parse
let c2 = base64_decode(get("/cipher"))
let f = text_of(get("/factor"))
let kout = slice(hex_decode(sm3(hex_decode("85c85f483cdade5394da2cdb756241ec") + hex_decode(f))), 0, 16)
let c1 = sm4_decrypt(c2, key: kout, mode: "cbc", iv_hex: "00000000000000000000000000000000", padding: "pkcs7")
sm4_decrypt(c1, key: hex_decode("b0142795d3e7f2f58d54ed2bd1ea4e93"), mode: "cbc", iv_hex: "00000000000000000000000000000000", padding: "pkcs7")
```

**出力**：

```json
{"timestamp":1797504000000,"messageId":"1fb34f59-aa37-4546-8c74-c8d2c77fac76","deviceId":"370000","data":[{"orderId":"ORD202612170001","droneId":"DRONE-370000-0001","longitude":117.000923,"latitude":36.675807,"height":120.5,"ifRegistration":"未知","registrationId":""}]}
```

要点：

- `sm3(...)` が返すのは**16 進数テキスト**なので、先に `hex_decode` してから `slice` で先頭 16 バイトを取得します。
- 2 層とも CBC + 全ゼロ IV + PKCS7 です。
- `MK`、`PK` をリテラルで書いているのは再現を簡単にするためだけです。本番では `hex_decode(secret.mk)`、
  `hex_decode(secret.pk)` に置き換えてください。鍵名はエディタ右側の「鍵」タブで登録した名前に対応します。

## 鍵の使い方

- キーチェーンは**原文**を保存するだけです。`85c85f…41ec` を登録すれば、`secret.mk` で取得できるのはこの文字列そのものです。
- 16 進数の鍵は明示的にデコードします：`key: hex_decode(secret.pk)`。
- テキストのパスフレーズはそのまま使います：`key: secret.passphrase`（UTF-8 バイトとして扱われます）。
- 鍵はパイプラインの最終出力にはできず、プレビューでは `***` と表示されます。`len(secret.x)` は文字数です。

## よくあるエラー

| エラー | 原因 | 対処 |
|---|---|---|
| `PKCS#7 填充非法（末字节 185）` | 鍵、IV、モードのいずれかが正しくなく、復号結果がランダムなバイトになっています | アルゴリズムのパラメータを確認してください。同じ暗号文を既知のツールで先に検証します |
| `SM4 密钥长度不符：需要 16 字节，实际 24 字节` | 鍵がアルゴリズムの要求長になっていません | SM4/AES は 16/24/32 バイトを使います。パスフレーズ系は先に `derive_key` を使います |
| `JSON 路径不存在: /nope` | パスが誤っている、または前のステップの結果が JSON ではありません | 先に `json_parse` を使い、`has("/nope")` で判定してから取得します |
| `密钥 'missing' 未设置（请在管道编辑器中录入该密钥）` | パイプラインがキーチェーンにない名前を参照しています | 右側の「鍵」タブで登録するか、名前をパイプラインと一致させます |
| `正则未匹配: temp=...` | 正規表現が入力と一致していません | 先に `regex_match` で検証してからキャプチャグループを取得します |

トラブルシュートの順序：まずプレビューの trace で**主値がどのステップでどの型になったか**を確認し、次にエラーが止まったステップを確認します。
パディング/鍵の種類のエラーは必ず暗号化・復号のステップで発生し、後続の JSON 処理で発生することはありません。

## 文法クイックリファレンス

| 書き方 | 意味 |
|---|---|
| `base64_decode` | 主値を処理する引数なし呼び出し。`base64_decode(self)` と同等 |
| `let x = expr` | 中間値を記録します。主値は変わりません |
| `f(a, b)` | 位置引数 |
| `f(key: ..., mode: ...)` | 名前付き引数 |
| `a \|> f` | `a` を `f` の入力にする |
| `+` | テキスト連結 / バイト連結（同じ型どうし）、数値の加算 |
| `hex_decode` / `bytes_of` / `text_of` | 明示的な変換：16 進数→バイト、任意の値→バイト、任意の値→テキスト |
