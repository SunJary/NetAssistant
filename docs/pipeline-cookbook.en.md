---
title: Pipeline Cookbook
description: "Hands-on guide to message pipelines: five-minute tutorial, JSON charts, binary parsing, CRC and AES recipes, secret usage and common errors."
---

# Pipeline Cookbook: Getting Started & Recipes

This document is for first-time pipeline writers: start from a single message, build a chart step by step, then look up ready-made recipes by scenario.
Every example's input, steps, and output are covered by regression tests (`cookbook_cases` / `cookbook_errors` in
`src/pipeline/tests_vectors.rs`), so you can copy them into the pipeline editor and reproduce them directly.

See the [Language reference](/pipeline-language) for the complete syntax and function table.

## First, understand one thing: the main value `self`

A pipeline is a **data pipeline**: each step receives the previous step's result (called the "main value", written `self`),
processes it, and passes it to the next step. Any function call without arguments processes `self` by default:

```
base64_decode      ← that is, base64_decode(self)
```

So short pipelines can use one step per line without arguments; use `let` to name an intermediate result when you need to keep it.
The trace in the editor preview shows the main value's type and content at each step; look there first when you get stuck.

## Five-minute start: extract a temperature from a Base64 message

**Input** (received frame content):

```
eyJkZXZpY2VJZCI6IlNOLTAwMDEiLCJkYXRhIjp7InRlbXAiOjI1LjV9fQ==
```

**Pipeline**:

```
base64_decode
json_parse
get("/data/temp")
float(self)
```

**Output**: `25.5`

Main value transitions:

| Step | Main value type | Content |
|---|---|---|
| Start | bytes | Base64 text |
| `base64_decode` | bytes | `{"deviceId":"SN-0001","data":{"temp":25.5}}` |
| `json_parse` | json | JSON object as above |
| `get("/data/temp")` | json | `25.5` (number) |
| `float(self)` | number | `25.5` |

At this point you can set this step as the y-axis in "Chart".

## Plot a curve from a JSON message field

**Input**: `{"a":67}` (one number per frame, e.g. a device-reported temperature)

In the "Chart" dialog, click "Pick field" → "JSON field" → `a` on the y-axis, and both fields become:

| Field | Expression | Meaning |
|---|---|---|
| X-axis | `rx.received_at` | Receive time (epoch seconds) |
| Y-axis | `float(json_parse["a"])` | Parse the main value as JSON, get `a`, and convert to a number |

Writing it by hand is the same: `json_parse` without parentheses means "process the current main value", and `["a"]` indexes into a field.
For nested fields, add one `[]` per level: `float(json_parse["data"]["temp"])`.

Two things to note:

- Chart x / y are **single expressions**: no `let`, no multiple lines (errors report only a column number, with no "step N").
- The language has no member access; `self.a` reports "undefined identifier".

When you need to decrypt / Base64-decode first, choose a pipeline in "Data view" so the pipeline handles decoding and parsing,
and keep the y-axis as `float(json_parse["a"])` — `self` is then the pipeline's output.

After writing, check the "Try it" line: it evaluates once against the most recent received message and shows the matched value, time, and data source
(raw frame / pipeline name), or the failure reason directly. You can also right-click a message bubble → "Set as chart y-axis" and pick from that message's fields.

## Recipes

### 1. Binary frame: read length, then slice the field

**Input** (hex): `00 05 48 65 6C 6C 6F`

```
let frame = self
let len = int(u16be(frame, 0))
text_of(slice(frame, 2, 2 + len))
```

**Output**: `Hello`

Key points: `u16be(frame, 0)` reads a big-endian 16-bit value at offset 0; `slice(data, start, end)` uses a half-open range.
Save the raw frame with `let frame = self` first; otherwise the original bytes are gone once the main value is overwritten.

### 2. CRC16/MODBUS checksum

**Input** (hex): `31 32 33 34 35 36 37 38 39` (ASCII `123456789`)

```
crc16_modbus
```

**Output**: `4b37`

This is the standard CRC16/MODBUS check value `0x4B37`. `crc16_modbus` returns hex text;
to compare with the checksum field in a frame, slice the same data segment, compute it, and compare the text with `==`.

### 3. AES-128-CBC decryption

**Input** (Base64 ciphertext): `DYWqPAMQHEk7O2nSn7yGTQ==`

```
base64_decode
aes_decrypt(key: hex_decode("000102030405060708090a0b0c0d0e0f"), mode: "cbc", iv_hex: "101112131415161718191a1b1c1d1e1f", padding: "pkcs7")
```

**Output**: `hello pipeline!`

Key points: `iv_hex` takes hex text; `key:` takes bytes, so the key is decoded with `hex_decode` first.
In real use, replace `hex_decode("…")` with `hex_decode(secret.name)` so the key is not written in the pipeline.

### 4. Normalize a millisecond timestamp to seconds

**Input**:

```json
{"timestamp":1797504000000}
```

```
json_parse
get("/timestamp")
self / 1000
```

**Output**: `1797504000`

Chart x-axes expect epoch seconds, so divide millisecond timestamps by 1000 before plotting.

### 5. Extract log fields with a regex

**Input** (text): `temp=25.5 hum=61.2`

```
regex_capture(self, "temp=([0-9.]+)")
float(self)
```

**Output**: `25.5`

`regex_capture(text, regex, group?)` takes capture group 1 by default; an invalid or non-matching regex reports
"Regex did not match" instead of silently returning empty.

### 6. Fallback when a field is missing

**Input**:

```json
{"a":1}
```

```
json_parse
if(has("/b"), get("/b"), 0)
```

**Output**: `0`

`has` returns 0/1, and `if` only evaluates the taken branch, so `get("/b")` does not fail for a missing field.
Note that `coalesce(get("/b"), 0)` **cannot** be used for this: `0` is considered empty, and it ends with
"coalesce has no usable value".

### 7. Rearrange JSON into a new field

**Input**:

```json
{"temp":25.5}
```

```
json_parse
set("/value", get("/temp"))
json_stringify
```

**Output**: `{"temp":25.5,"value":25.5}`

`set` can only write to an existing parent node; to create a new top-level field, wrap it with `json_wrap`.

### 8. Double envelope: derive Kout with SM3, then decrypt two SM4-CBC layers

**Input** (envelope JSON in the received frame):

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

**Output**:

```json
{"timestamp":1797504000000,"messageId":"1fb34f59-aa37-4546-8c74-c8d2c77fac76","deviceId":"370000","data":[{"orderId":"ORD202612170001","droneId":"DRONE-370000-0001","longitude":117.000923,"latitude":36.675807,"height":120.5,"ifRegistration":"未知","registrationId":""}]}
```

Key points:

- `sm3(...)` returns **hex text**; use `hex_decode` first, then `slice` the first 16 bytes;
- Both layers use CBC + all-zero IV + PKCS7;
- `MK` and `PK` are literals only for easy reproduction; in production replace them with `hex_decode(secret.mk)` and
  `hex_decode(secret.pk)`, with secret names matching those entered in the "Secrets" tab on the right side of the editor.

## How to use secrets

- The keychain stores the **original text**: if you enter `85c85f…41ec`, `secret.mk` returns that string;
- Hex secrets must be decoded explicitly: `key: hex_decode(secret.pk)`;
- Text passphrases can be passed directly: `key: secret.passphrase` (UTF-8 bytes);
- A secret cannot be the pipeline's final output and shows `***` in previews; `len(secret.x)` is the character count.

## Common errors

| Error | Cause | Fix |
|---|---|---|
| `Invalid PKCS#7 padding (last byte 185)` | Wrong key, IV, or mode, producing random bytes | Verify the algorithm parameters; validate the same ciphertext with a known tool first |
| `SM4 key length mismatch: expected 16 bytes, got 24 bytes` | Key is not the length required by the algorithm | SM4/AES use 16/24/32 bytes; derive from passphrases with `derive_key` first |
| `JSON path not found: /nope` | Wrong path, or the previous step is not JSON | Run `json_parse` first; check `has("/nope")` before reading |
| `Key 'missing' is not set (enter it in the pipeline editor)` | The pipeline references a name missing from the keychain | Enter it in the "Secrets" tab on the right, or rename it to match the pipeline |
| `Regex did not match: temp=...` | The regex does not match the input | Verify with `regex_match` first, then extract the capture group |

Debugging order: first check in the preview trace **what type the main value became at which step**, then see which step the error is at —
padding/key errors always occur at the encryption/decryption step, not in later JSON processing.

## Syntax quick reference

| Syntax | Meaning |
|---|---|
| `base64_decode` | Zero-argument call on the main value, equivalent to `base64_decode(self)` |
| `let x = expr` | Save an intermediate value; main value unchanged |
| `f(a, b)` | Positional arguments |
| `f(key: ..., mode: ...)` | Named arguments |
| `a \|> f` | Pass `a` as the input to `f` |
| `+` | Text concatenation / byte concatenation (same type), or numeric addition |
| `hex_decode` / `bytes_of` / `text_of` | Explicit conversion: hex→bytes, any→bytes, any→text |
