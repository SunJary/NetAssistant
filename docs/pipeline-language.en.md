---
title: Pipeline Language Reference
description: Complete reference for pipeline functions, encryption modes, checksums, JSON paths, chart expressions and secrets, with version notes.
---

# Pipeline Language Reference

This document is the **capability contract of the pipeline language** and maps one-to-one to `src/pipeline/registry.rs`:
every function registered in the registry must appear in this document (guarded by the `doc_covers_all_functions` test),
and every function listed in this document must be implemented in the registry (otherwise validation on save reports an "unknown function").

New to pipelines? Start with the [Cookbook](/pipeline-cookbook) and build your first chart from a real message.

**Applies to**: v1.6.0 and later. Each function and received-frame accessor lists the version it was introduced in
`(since vX.Y.Z)`; when adding a function, add its entry here together with the release version
(see `skills/seo-docs/SKILL.md` for details).

**Online version**: <https://netassistant.trydo.top/pipeline-language> (in-app "Syntax help" shows this document;
it ships with the installer and works offline).

Where pipelines are used:

- The "Data view" of the message list (decrypt / parse / extract / format)
- The x-axis and y-axis expressions of the chart dialog

The original frame is always the single source of truth; pipeline output is only a derived view that can be discarded and recomputed at any time.
Logs, exports, search, favorites, and reply rules are all based on the raw bytes and are unaffected by pipelines.

## 1. Steps and syntax

One step per line; `steps` is an array of strings. Blank lines and lines starting with `#` or `//` are ignored.

```
let name = expr            bind a variable; main value stays unchanged
set("/a/b", expr)          write back to the main value (must be JSON; text is parsed first)
expr                       the result becomes the new main value
```

Expressions support:

- Literals: integers (including `0x1F`, `0b1010`), decimals, strings (single or double quotes, supporting `\n`, `\x41`), `true`, `false`, `null`
- Variables: `self` (current main value), names bound with `let`, `secret.name` (secrets), `rx.received_at`, `rx.len`, `rx.data`
- Function calls: positional and named arguments, e.g. `aes_decrypt(key: hex_decode(secret.device_key), mode: "cbc")`
- Indexing: `split(self, ",")[1]`, supported for JSON arrays/objects, text, and bytes
- Piping: `value |> func(args)`, where the left side automatically becomes the first argument; the first argument of `get` / `set` / `del` / `has`
  is a JSON path, and in pipe form the left side is the "target to query": `json_parse |> get("/a")`
- Operators: `+ - * / %`, comparisons, `&& || !`, ternary `? :`, parentheses; `+` concatenates **text**
  and joins **bytes** end to end (`hex_decode(secret.mk) + hex_decode(factor)` = `MK‖factor`)

Example (device report: Base64 wraps single-layer AES-CBC ciphertext containing JSON, then add a delay-to-storage column):

```
# A full line starting with # or // is a comment
base64_decode
aes_decrypt(key: hex_decode(secret.device_key), mode: "cbc", iv_hex: "000102030405060708090a0b0c0d0e0f", padding: "pkcs7")
json_parse
let t = get("/ts")
let delay = seconds_between(rx.received_at, parse_time(t, "%Y-%m-%d %H:%M:%S"))
set("/delay_s", delay)
```

## 2. Value types

The main value type changes from step to step and is not forced to be JSON:

| Type | Description | Typical source |
|---|---|---|
| `bytes` | Raw bytes | Pipeline start, decryption/decoding results |
| `secret` | Secret plaintext (sensitive) | `secret.name`, use `hex_decode` to convert to bytes |
| `text` | UTF-8 text | `base64_decode`, `decode_charset`, `time_format` |
| `json` | Structured JSON | `json_parse`, `get`, `set`, `jwt_decode` |
| `number` | Numeric (f64) | Binary extraction, arithmetic, time differences |

Conversion functions (both directions): `json_parse`, `json_stringify`, `text_of`, `bytes_of`, `json_wrap`, `typeof`.

## 3. Received-frame accessors

| Name | Description |
|---|---|
| `rx.received_at` | Receive time (epoch seconds; usable for time differences and chart x-axes) (since v1.6.0) |
| `rx.len` | Raw frame length in bytes (since v1.6.0) |
| `rx.data` | Raw frame bytes (since v1.6.0) |
| `rx.u8(offset)` / `rx.i8(offset)` | 8-bit value at offset (since v1.6.0) |
| `rx.u16be(offset)` / `rx.u16le(offset)` | 16-bit value (big/little endian) (since v1.6.0) |
| `rx.i16be(offset)` / `rx.i16le(offset)` | Signed 16-bit value (since v1.6.0) |
| `rx.u32be(offset)` / `rx.u32le(offset)` | 32-bit value (since v1.6.0) |
| `rx.i32be(offset)` / `rx.i32le(offset)` | Signed 32-bit value (since v1.6.0) |
| `rx.u64be(offset)` / `rx.u64le(offset)` | 64-bit value (since v1.6.0) |
| `rx.i64be(offset)` / `rx.i64le(offset)` | Signed 64-bit value (since v1.6.0) |
| `rx.f32be(offset)` / `rx.f32le(offset)` | 32-bit float (since v1.6.0) |
| `rx.f64be(offset)` / `rx.f64le(offset)` | 64-bit float (since v1.6.0) |
| `rx.bit(index)` | One bit (0/1) (since v1.6.0) |
| `rx.bits(start, width)` | Bit field (since v1.6.0) |

Binary extraction always reads the raw bytes `rx`, never the hex display string (the display projection is derived).

## 4. Function table

### Type conversion

- `json_parse` — Parse text/bytes as JSON; the main value becomes JSON (since v1.6.0)
- `json_stringify` — Serialize the main value to JSON text (second argument `true` pretty-prints) (since v1.6.0)
- `text_of` — Get text: `text_of()` returns the main value as text, `text_of(path)` reads a JSON field as text (since v1.6.0)
- `bytes_of` — Convert the main value to bytes for encryption/checksum/hex output (since v1.6.0)
- `json_wrap` — Wrap any value in a JSON object: `json_wrap("data", self)` (since v1.6.0)
- `typeof` — Return the value's type name: bytes/text/json/number (since v1.6.0)

### Encoding and decoding

- `base64_encode` — Base64 encode (second argument standard/url/nopad) (since v1.6.0)
- `base64_decode` — Base64 decode (tolerates line breaks and missing padding) (since v1.6.0)
- `hex_encode` — Hex encode (second argument `false` outputs lowercase) (since v1.6.0)
- `hex_decode` — Hex decode, tolerating spaces/0x/colons/dashes as separators (since v1.6.0)
- `decode_charset` — Decode using a charset: `decode_charset(data, "gbk")` (since v1.6.0)
- `encode_charset` — Encode using a charset: `encode_charset(text, "gbk")` (since v1.6.0)
- `url_encode` — URL percent-encoding (since v1.6.0)
- `url_decode` — URL percent-decoding (since v1.6.0)
- `bcd_decode` — BCD decode (when the second argument is `high` / `high_first` / `ab`, high nibble comes first; otherwise low nibble first) (since v1.6.0)
- `bcd_encode` — BCD encode (second argument `true` means low nibble first; omitted or `false` means high nibble first) (since v1.6.0)
- `gzip_decode` — gzip decompress (since v1.6.0)
- `zlib_decode` — zlib decompress (since v1.6.0)
- `deflate_decode` — deflate decompress (since v1.6.0)
- `gzip_encode` — gzip compress (since v1.6.0)
- `unescape_c` — Restore C-style escapes (`\x41`, `\r\n`); `\xNN` is a raw byte,
  and if the result is not valid UTF-8 it stays `bytes` (you can continue with `decode_charset` / `hex_encode`) (since v1.6.0)
- `jwt_decode` — Decode a JWT into `{header, payload}` (decode only, no signature verification) (since v1.6.0)

### Symmetric encryption/decryption

### Secret references (`secret.name`)

Secrets are stored in the system keychain; `secret.name` in a pipeline yields the **original secret text**,
and how to interpret it is decided explicitly by the pipeline (no format guessing, no prefixes):

```
sm4_decrypt(c1, key: hex_decode(secret.device_kp), mode: "cbc", iv_hex: "0000…", padding: "pkcs7")
let kout = slice(hex_decode(sm3(hex_decode(secret.mk) + hex_decode(f))), 0, 16)
```

For a text passphrase, pass it directly: `sm4_decrypt(…, key: secret.passphrase, …)` (text is used as UTF-8 bytes).

- The keychain only stores strings: whatever you entered in the input box is what `secret.name` returns
- Secret values are for computation only: intermediate previews show `***`, and a secret **cannot be the final output of a pipeline** (this raises an error);
  once used in computation (`hex_decode`, `bytes_of`, concatenation, etc.) it is treated as an ordinary value, which is an explicit dereference
- `len(secret.x)` is the **character count**; for byte count write `len(hex_decode(secret.x))`
- Secrets that are referenced but not entered are pinned in the "Secrets" tab hint on the right side of the editor, and at runtime you get
  `Secret 'x' is not set`

Encryption and decryption functions all accept named arguments:

- `key`: secret (bytes, or text as UTF-8; for hex write `hex_decode(...)`)
- `mode`: `ecb` / `cbc` / `ctr` / `cfb` / `ofb` / `gcm`
- `padding`: `pkcs7` / `zero` / `none` (ECB/CBC default to pkcs7, others default to none;
  `ctr` / `cfb` / `ofb` / `gcm` reject any padding other than `none` and report an error)
- `iv` / `iv_hex` / `nonce` / `nonce_hex`: IV for CBC/CTR/CFB/OFB, nonce for GCM
- `aad` / `aad_hex`: GCM additional authenticated data
- `tag` / `tag_len`: GCM authentication tag (default 16 bytes, at the end of the ciphertext; `tag` is always interpreted as hex
  and its length must match `tag_len`)
- `data`: the first positional argument (defaults to the main value)

| Function | Description |
|---|---|
| `sm4_encrypt` | SM4 encrypt (16-byte key) (since v1.6.0) |
| `sm4_decrypt` | SM4 decrypt (since v1.6.0) |
| `aes_encrypt` | AES encrypt (16/24/32-byte key) (since v1.6.0) |
| `aes_decrypt` | AES decrypt (since v1.6.0) |
| `des3_encrypt` | 3DES encrypt (ECB/CBC) (since v1.6.0) |
| `des3_decrypt` | 3DES decrypt (since v1.6.0) |
| `chacha20_encrypt` | ChaCha20 encrypt (12-byte nonce) (since v1.6.0) |
| `chacha20_decrypt` | ChaCha20 decrypt (since v1.6.0) |
| `chacha20_poly1305_encrypt` | ChaCha20-Poly1305 authenticated encryption (16-byte tag appended to ciphertext) (since v1.6.0) |
| `chacha20_poly1305_decrypt` | ChaCha20-Poly1305 authenticated decryption (since v1.6.0) |
| `derive_key` | Key derivation: `derive_key("sha256", passphrase, 16)` (since v1.6.0) |

### Digests and checksums

- `md5` — MD5 digest (lowercase hex) (since v1.6.0)
- `sha1` — SHA1 digest (lowercase hex) (since v1.6.0)
- `sha256` — SHA256 digest (lowercase hex) (since v1.6.0)
- `sha512` — SHA512 digest (lowercase hex) (since v1.6.0)
- `sm3` — SM3 digest (lowercase hex) (since v1.6.0)
- `hmac_sha256` — HMAC-SHA256(key, data) (since v1.6.0)
- `hmac_sha1` — HMAC-SHA1(key, data) (since v1.6.0)
- `hmac_sm3` — HMAC-SM3(key, data) (since v1.6.0)
- `crc32` — CRC32/ISO-HDLC (lowercase hex) (since v1.6.0)
- `crc16_modbus` — CRC16/MODBUS (lowercase hex) (since v1.6.0)
- `crc16_ccitt` — CRC16/CCITT-FALSE (lowercase hex) (since v1.6.0)
- `xor_sum` — XOR checksum (BCC, lowercase hex) (since v1.6.0)
- `sum8` — Sum checksum (lowercase hex) (since v1.6.0)
- `lrc` — Modbus LRC (lowercase hex) (since v1.6.0)

### Strings

- `trim` — Remove leading and trailing whitespace (since v1.6.0)
- `ltrim` — Remove leading whitespace (since v1.6.0)
- `rtrim` — Remove trailing whitespace (since v1.6.0)
- `upper` — Convert to uppercase (since v1.6.0)
- `lower` — Convert to lowercase (since v1.6.0)
- `split` — Split by separator into a JSON array: `split(self, ",")` (since v1.6.0)
- `join` — Join a JSON array into text: `join(arr, ",")` (since v1.6.0)
- `substr` — `substr(s, start, len?)` (since v1.6.0)
- `replace` — `replace(s, original, replacement)` (since v1.6.0)
- `contains` — Containment test (returns 0/1) (since v1.6.0)
- `starts_with` — Prefix test (returns 0/1) (since v1.6.0)
- `ends_with` — Suffix test (returns 0/1) (since v1.6.0)
- `regex_match` — Whether a regex matches (returns 0/1) (since v1.6.0)
- `regex_capture` — Extract the Nth regex capture group (default 1) (since v1.6.0)
- `regex_replace` — Regex replacement (since v1.6.0)
- `format` — Format with `{}` placeholders: `format("t={}", x)` (since v1.6.0)
- `pad` — `pad(s, width, pad_char)` (since v1.6.0)

### Numbers

- `int` — Convert to integer: `int(v)` or `int(v, 16)` (since v1.6.0)
- `float` — Convert to number (since v1.6.0)
- `to_hex` — Convert a number to hex text (uppercase) (since v1.6.0)
- `round` — Round to nearest (since v1.6.0)
- `floor` — Round down (since v1.6.0)
- `ceil` — Round up (since v1.6.0)
- `abs` — Absolute value (since v1.6.0)
- `min` — Smaller value (since v1.6.0)
- `max` — Larger value (since v1.6.0)
- `clamp` — `clamp(x, lower, upper)` (since v1.6.0)
- `scale` — Linear conversion: `scale(x, k, b) = x*k + b` (since v1.6.0)

### Binary

- `len` — Byte count / character count / array length (since v1.6.0)
- `at` — Get byte at index i: `at(i)` or `at(data, i)` (since v1.6.0)
- `slice` — Slice bytes: `slice(start, end)` or `slice(data, start, end)` (since v1.6.0)
- `u8` — Unsigned 8-bit at offset (since v1.6.0)
- `i8` — Signed 8-bit at offset (since v1.6.0)
- `u16be` — Big-endian unsigned 16-bit (since v1.6.0)
- `u16le` — Little-endian unsigned 16-bit (since v1.6.0)
- `i16be` — Big-endian signed 16-bit (since v1.6.0)
- `i16le` — Little-endian signed 16-bit (since v1.6.0)
- `u32be` — Big-endian unsigned 32-bit (since v1.6.0)
- `u32le` — Little-endian unsigned 32-bit (since v1.6.0)
- `i32be` — Big-endian signed 32-bit (since v1.6.0)
- `i32le` — Little-endian signed 32-bit (since v1.6.0)
- `u64be` — Big-endian unsigned 64-bit (since v1.6.0)
- `u64le` — Little-endian unsigned 64-bit (since v1.6.0)
- `i64be` — Big-endian signed 64-bit (since v1.6.0)
- `i64le` — Little-endian signed 64-bit (since v1.6.0)
- `f32be` — Big-endian 32-bit float (since v1.6.0)
- `f32le` — Little-endian 32-bit float (since v1.6.0)
- `f64be` — Big-endian 64-bit float (since v1.6.0)
- `f64le` — Little-endian 64-bit float (since v1.6.0)
- `bit` — Get one bit (`bit(3)` or `bit(data, 3)`) (since v1.6.0)
- `bits` — Get a bit field (`bits(value, start, width)`) (since v1.6.0)

### JSON

- `get` — Get a value by RFC 6901 path: `get("/data/temp")` (since v1.6.0)
- `set` — Write back to JSON: `set("/data/x", 1)` (the parent node must already exist) (since v1.6.0)
- `del` — Delete a JSON field (since v1.6.0)
- `has` — Whether a path exists (returns 0/1) (since v1.6.0)
- `keys` — Array of object keys (since v1.6.0)
- `merge` — Shallow-merge two JSON objects (since v1.6.0)

RFC 6901 escaping: `~1` means `/`, `~0` means `~`.

### Time

- `now` — Current time (epoch seconds) (since v1.6.0)
- `parse_time` — Parse time with a format: `parse_time(text, "%Y-%m-%d %H:%M:%S")` (since v1.6.0)
- `time_format` — Format local time as text (since v1.6.0)
- `minutes_between` — Time difference (minutes, a - b) (since v1.6.0)
- `seconds_between` — Time difference (seconds, a - b) (since v1.6.0)
- `epoch_ms` — Convert to epoch milliseconds (since v1.6.0)
- `fmt_delta` — Human-readable time difference (e.g. 1m 5s) (since v1.6.0)
- `today_at` — Today's local time at h:m (epoch seconds) (since v1.6.0)

Time values can be epoch seconds (numbers) or recognizable time text (RFC3339, `%Y-%m-%d %H:%M:%S`, etc.).

### Logic

- `if` — `if(condition, then, else)` (since v1.6.0)
- `coalesce` — Return the first value that can be evaluated and is non-null (since v1.6.0)

### Tag index

The function panel filters functions by tags; multiple selected tags are combined as a **union**, then intersected with the search query;
only the first few tags are shown by default (selected ones first), and the arrow at the end of the row expands all:

`Decrypt`, `Encrypt`, `Compress`, `Checksum`, `JSON`, `Regex`, `Time`, `Bytes`.

| Tag | Functions covered |
|---|---|
| `Decrypt` | `sm4_decrypt`, `aes_decrypt`, `des3_decrypt`, `chacha20_decrypt`, `chacha20_poly1305_decrypt` |
| `Encrypt` | `sm4_encrypt`, `aes_encrypt`, `des3_encrypt`, `chacha20_encrypt`, `chacha20_poly1305_encrypt` |
| `Compress` | `gzip_decode`, `zlib_decode`, `deflate_decode`, `gzip_encode` |
| `Checksum` | `crc32`, `crc16_modbus`, `crc16_ccitt`, `xor_sum`, `sum8`, `lrc` |
| `JSON` | `json_parse`, `json_stringify`, `json_wrap`, `jwt_decode`, `get`, `set`, `del`, `has`, `keys`, `merge` |
| `Regex` | `regex_match`, `regex_capture`, `regex_replace` |
| `Time` | `now`, `parse_time`, `time_format`, `minutes_between`, `seconds_between`, `epoch_ms`, `fmt_delta`, `today_at` |
| `Bytes` | `len`, `at`, `slice`, `u8`…`f64le` all fixed-width extractors, `bit`, `bits` |

Tags only affect "how you find a function" and do not change evaluation semantics; double-clicking a function name inserts its call template at the cursor,
and encryption functions also pre-fill `key: hex_decode(secret.)` and place the cursor after the dot.

## 5. Algorithm capability table

The algorithm × mode × padding combinations are constrained by the static table in `src/pipeline/codec/algo.rs` and validated on save.

| Algorithm | Mode | Padding | Key length | Tier |
|---|---|---|---|---|
| SM4 | ecb / cbc / ctr / cfb / ofb / gcm | pkcs7 / zero / none | 16 | P0 |
| AES | ecb / cbc / ctr / cfb / ofb / gcm | pkcs7 / zero / none | 16 / 24 / 32 | P0 |
| 3DES | ecb / cbc | pkcs7 / zero / none | 24 | P1 |
| ChaCha20 | Stream cipher (12-byte nonce) | — | 32 | P1 |
| ChaCha20-Poly1305 | AEAD (12-byte nonce) | — | 32 | P1 |

GCM does not accept block padding; the tag defaults to 16 bytes, and on decryption it can be at the end of the ciphertext or given separately via `tag`.

## 6. Secrets

- The config file (`netassistant_config.json`) stores only **secret names** (`key_names`), never secret material.
- Secrets are **global**: they are not bound to a connection, and the same secret can be referenced by `secret.name` in any connection's pipeline;
  deleting a connection does not delete secrets.
- Secrets are stored in the system keychain: Windows Credential Manager / macOS Keychain, with entry name `NetAssistant/{secret name}`.
- Environments without a keychain fall back to plaintext `secrets.json` in the config directory, with clear warnings in the UI and logs.
- Secret content is stored as-is: if it is hex, decode with `hex_decode(secret.name)`; if it is a passphrase, pass it directly;
  there is no `hex:` / `text:` prefix
- Use only letters, digits, and underscores in secret names: `secret.name` must be a valid identifier,
  and names with spaces or non-ASCII characters cannot be referenced in pipelines.
- The "Secrets" tab on the right side of the pipeline editor lets you add / overwrite / delete secrets and pins names that are
  "referenced by steps but not yet entered" at the top; one click fills them in.
- Referencing an unset secret does not block saving; it fails when evaluation reaches that step.
- The list of secret names is only used for UI display; exported configs naturally contain no secret material.

## 7. Three states and chart semantics

- States are counted over the **current retention window**, and only for the **receive direction**: succeeded / failed (step N) / unprocessed.
- "Unprocessed" includes: pipeline disabled, flood protection when a batch exceeds 1000 messages, and the send direction.
- Chart series use an independent ring buffer and are not evicted with the message retention window (`keep_last`); capacity is determined by the chart's "Max points".
- Chart `x` / `y` are also expressions: `self` is the pipeline main value and `rx` is the raw bytes; a JSON path is just syntactic sugar for `get()`.
- Switching pipelines / changing secrets / editing steps recomputes both the message window and chart series (old points are dropped by fingerprint).

### 7.1 Chart expressions and pipelines

Charts and pipelines share the **same language**: the same parser, the same function table, the same `self` / `rx.*` / indexing / `|>`.
There are only two differences:

| Difference | Pipeline | Chart x / y |
|---|---|---|
| Structure | Multiple steps, allows `let` / `set` | **Single expression**, no `let`, no multiple lines |
| Error location | `step N column M: …` | `x axis / y axis column M: …` (no step number) |

So to "parse first and then get a field" in a chart, use a **pipeline expression** rather than multiple steps:

```
float(json_parse["a"])            # main value is the text {"a":67}
float(json_parse["data"]["temp"]) # nested fields use [] at each level
float(get("/data/temp"))          # equivalent when the main value is already JSON
```

Member access like `self.a` **does not exist** and reports "undefined identifier (member access is not supported)".

### 7.2 Zero-input configuration

Everything can be configured in the chart dialog without typing:

- **Pick field**: the x-axis and y-axis each have a "Pick field" menu that groups time and index, main value, raw-byte offsets,
  and JSON fields of the **most recent received message**; clicking inserts the expression at the cursor (for byte accessors the cursor stops on the offset).
- **Templates**: single-value message / JSON field / binary 16-bit / message length; one click fills both fields.
- **Try it**: evaluates immediately against the most recent received message and shows the matched value, time, and data source, or the failure reason.
- **Syntax help**: shares the same document as the pipeline editor (this document, embedded offline).
- **Right-click**: right-click a message bubble → "Set as chart y-axis" to pick directly from that message's fields.

## 8. P2 reserved (v1.1, unavailable)

The following functions are registered only and not implemented; using them in a pipeline reports "P2 reserved capability" on save:

`sm2_decrypt`, `sm2_sign`, `zuc_encrypt`, `rc4`, `rsa_decrypt`, `hkdf`, `pbkdf2`,
`base32_decode`, `base58_decode`, `cbor_decode`, `msgpack_decode`, `der_fields`,
`to_tz`, `map`, `filter`, `pluck`, `sort`.

Explicitly not supported: SM1 (no public algorithm), SM9 (identity-based cryptography, no pure Rust implementation), Protobuf (requires an external schema).
