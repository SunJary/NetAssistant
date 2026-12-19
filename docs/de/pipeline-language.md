---
title: Referenz zur Pipeline-Sprache der Nachrichtenanzeige
description: Funktionen, Algorithmen, Kategorie-Tags und Schlüsselhinweise für Anzeige-Pipelines und Diagrammausdrücke, fortlaufend mit der Version aktualisiert.
---

# Referenz zur Pipeline-Sprache der Nachrichtenanzeige

Dieses Dokument ist der **Fähigkeitsvertrag der Pipeline-Sprache** und entspricht eins zu eins `src/pipeline/registry.rs`:
Jede in der Registry eingetragene Funktion muss in diesem Dokument vorkommen (gesichert durch den Test `doc_covers_all_functions`),
und jede hier aufgeführte Funktion muss in der Registry implementiert sein (andernfalls meldet die Prüfung beim Speichern „未知函数“).

Zum ersten Mal dabei? Lesen Sie zuerst [Erste Schritte und Rezepte](/de/pipeline-cookbook) und erzeugen Sie aus einem echten Frame das erste Diagramm.

**Gültige Versionen**: ab v1.6.0. Bei jeder Funktion und jedem Zugriff auf den Empfangs-Frame ist die Startversion
`(ab vX.Y.Z)` angegeben; sie zeigt, ab welcher Version die Fähigkeit verfügbar ist. Beim Hinzufügen neuer Funktionen
muss der Eintrag synchron ergänzt und die zugehörige Release-Version genannt werden (siehe `skills/seo-docs/SKILL.md`).

**Online-Version**: <https://netassistant.trydo.top/de/pipeline-language> (die Hilfe „语法“ in der Anwendung
zeigt genau dieses Dokument; es wird mit dem Installationspaket ausgeliefert und ist offline verfügbar).

Einsatzorte:

- „数据视图“ der Nachrichtenliste, also die Datenansicht (Entschlüsseln / Parsen / Werte lesen / Formatieren)
- X- und Y-Achsen-Ausdrücke im Diagrammdialog

Der Rohframe ist immer die einzige Quelle der Wahrheit; die Pipeline-Ausgabe ist nur eine abgeleitete Ansicht, die jederzeit
verworfen und neu berechnet werden kann. Protokoll, Export, Suche, Favoriten und Antwortregeln basieren vollständig auf den
Rohbytes und werden von der Pipeline nicht beeinflusst.

## 1. Schritte und Syntax

Ein Schritt pro Zeile, `steps` ist ein String-Array. Leerzeilen sowie Zeilen, die mit `#` oder `//` beginnen, werden ignoriert.

```
let Name = Ausdruck        bindet eine Variable, der Hauptwert bleibt unverändert
set("/a/b", Ausdruck)      schreibt in den Hauptwert zurück (der Hauptwert muss JSON sein, Text wird zuerst zu parsen versucht)
Ausdruck                   das Auswertungsergebnis wird der neue Hauptwert
```

Ausdrücke unterstützen:

- Literale: Ganzzahlen (auch `0x1F`, `0b1010`), Dezimalzahlen, Zeichenketten (einfache/doppelte Anführungszeichen, mit `\n`, `\x41`), `true`, `false`, `null`
- Variablen: `self` (aktueller Hauptwert), mit `let` gebundene Namen, `secret.Name` (Schlüssel), `rx.received_at`, `rx.len`, `rx.data`
- Funktionsaufrufe: positionale und benannte Parameter, zum Beispiel `aes_decrypt(key: hex_decode(secret.device_key), mode: "cbc")`
- Indexzugriff: `split(self, ",")[1]`; JSON-Arrays/-Objekte, Text und Bytes werden unterstützt
- Pipes: `Wert |> Funktion(Parameter)`; der linke Wert wird automatisch zum ersten Parameter. Bei `get` / `set` / `del` / `has`
  ist der erste Parameter ein JSON-Pfad; in der Pipe-Schreibweise ist der linke Wert das „abgefragte Objekt“: `json_parse |> get("/a")`
- Operatoren: `+ - * / %`, Vergleiche, `&& || !`, Ternär `? :`, Klammern; `+` verkettet **Text**
  und fügt **Bytes** aneinander (`hex_decode(secret.mk) + hex_decode(factor)` = `MK‖factor`)

Beispiel (Gerätemeldung: im Base64-Paket liegt ein einlagiger AES-CBC-Chiffretext, entschlüsselt ergibt sich JSON, danach wird eine Spalte mit der Eintreffverzögerung ergänzt):

```
# Eine ganze Zeile, die mit # oder // beginnt, ist ein Kommentar
base64_decode
aes_decrypt(key: hex_decode(secret.device_key), mode: "cbc", iv_hex: "000102030405060708090a0b0c0d0e0f", padding: "pkcs7")
json_parse
let t = get("/ts")
let delay = seconds_between(rx.received_at, parse_time(t, "%Y-%m-%d %H:%M:%S"))
set("/delay_s", delay)
```

## 2. Werttypen

Der Typ des Hauptwerts ändert sich mit den Schritten; JSON ist nicht zwingend:

| Typ | Beschreibung | Typische Quelle |
|---|---|---|
| `bytes` | Rohbytes | Startpunkt der Pipeline, Ergebnisse von Entschlüsselung/Dekodierung |
| `secret` | Schlüssel im Originaltext (sensibel) | `secret.Name`, mit `hex_decode` in Bytes umwandeln |
| `text` | UTF-8-Text | `base64_decode`, `decode_charset`, `time_format` |
| `json` | strukturiertes JSON | `json_parse`, `get`, `set`, `jwt_decode` |
| `number` | Zahlenwert (f64) | binäres Auslesen, Arithmetik, Zeitdifferenz |

Konvertierungsfunktionen (in beide Richtungen): `json_parse`, `json_stringify`, `text_of`, `bytes_of`, `json_wrap`, `typeof`.

## 3. Zugriff auf den Empfangs-Frame

| Name | Beschreibung |
|---|---|
| `rx.received_at` | Empfangszeitpunkt (Epoch-Sekunden, nutzbar für Zeitdifferenzen und die X-Achse von Diagrammen) (ab v1.6.0) |
| `rx.len` | Byteanzahl des Rohframes (ab v1.6.0) |
| `rx.data` | Rohbytes des Frames (ab v1.6.0) |
| `rx.u8(offset)` / `rx.i8(offset)` | 8 Bit an der Position (ab v1.6.0) |
| `rx.u16be(offset)` / `rx.u16le(offset)` | 16 Bit (Big-Endian/Little-Endian) (ab v1.6.0) |
| `rx.i16be(offset)` / `rx.i16le(offset)` | vorzeichenbehaftet 16 Bit (ab v1.6.0) |
| `rx.u32be(offset)` / `rx.u32le(offset)` | 32 Bit (ab v1.6.0) |
| `rx.i32be(offset)` / `rx.i32le(offset)` | vorzeichenbehaftet 32 Bit (ab v1.6.0) |
| `rx.u64be(offset)` / `rx.u64le(offset)` | 64 Bit (ab v1.6.0) |
| `rx.i64be(offset)` / `rx.i64le(offset)` | vorzeichenbehaftet 64 Bit (ab v1.6.0) |
| `rx.f32be(offset)` / `rx.f32le(offset)` | 32-Bit-Gleitkommazahl (ab v1.6.0) |
| `rx.f64be(offset)` / `rx.f64le(offset)` | 64-Bit-Gleitkommazahl (ab v1.6.0) |
| `rx.bit(index)` | ein einzelnes Bit (0/1) (ab v1.6.0) |
| `rx.bits(start, width)` | Bitfeld (ab v1.6.0) |

Binäre Werte werden immer aus den Rohbytes `rx` gelesen, nie aus der Hex-Anzeige (die Anzeige ist eine abgeleitete Projektion).

## 4. Funktionstabelle

### Typkonvertierung

- `json_parse` — parst Text/Bytes als JSON, der Hauptwert wird dadurch JSON (ab v1.6.0)
- `json_stringify` — serialisiert den Hauptwert als JSON-Text (zweiter Parameter `true` formatiert) (ab v1.6.0)
- `text_of` — liefert Text: `text_of()` als Text des aktuellen Hauptwerts, `text_of(path)` als Text des JSON-Felds (ab v1.6.0)
- `bytes_of` — wandelt den Hauptwert in Bytes um, für Ver-/Entschlüsselung, Prüfsummen und Hex-Ausgabe (ab v1.6.0)
- `json_wrap` — verpackt einen beliebigen Wert in ein JSON-Objekt: `json_wrap("data", self)` (ab v1.6.0)
- `typeof` — gibt den Typnamen des Werts zurück: bytes/text/json/number (ab v1.6.0)

### Kodierung und Dekodierung

- `base64_encode` — Base64-Kodierung (zweiter Parameter standard/url/nopad) (ab v1.6.0)
- `base64_decode` — Base64-Dekodierung (toleriert Zeilenumbrüche und fehlendes Padding) (ab v1.6.0)
- `hex_encode` — Hexadezimal-Kodierung (zweiter Parameter `false` gibt Kleinbuchstaben aus) (ab v1.6.0)
- `hex_decode` — Hexadezimal-Dekodierung, toleriert Leerzeichen/0x/Doppelpunkte/Bindestriche (ab v1.6.0)
- `decode_charset` — Dekodierung nach Zeichensatz: `decode_charset(data, "gbk")` (ab v1.6.0)
- `encode_charset` — Kodierung nach Zeichensatz: `encode_charset(text, "gbk")` (ab v1.6.0)
- `url_encode` — URL-Prozentkodierung (ab v1.6.0)
- `url_decode` — URL-Prozentdekodierung (ab v1.6.0)
- `bcd_decode` — BCD-Dekodierung (bei zweitem Parameter `high` / `high_first` / `ab` kommt das hohe Halbbyte zuerst, sonst das niedrige Halbbyte zuerst) (ab v1.6.0)
- `bcd_encode` — BCD-Kodierung (zweiter Parameter `true` bedeutet niedriges Halbbyte zuerst, weggelassen oder `false` bedeutet hohes Halbbyte zuerst) (ab v1.6.0)
- `gzip_decode` — gzip entpacken (ab v1.6.0)
- `zlib_decode` — zlib entpacken (ab v1.6.0)
- `deflate_decode` — deflate entpacken (ab v1.6.0)
- `gzip_encode` — gzip komprimieren (ab v1.6.0)
- `unescape_c` — stellt C-Escapes wieder her (`\x41`, `\r\n`); `\xNN` ist ein Rohbyte,
  ist das Ergebnis kein gültiges UTF-8, bleibt der Typ `bytes` (danach weiter mit `decode_charset` / `hex_encode`) (ab v1.6.0)
- `jwt_decode` — dekodiert JWT zu `{header, payload}` (nur Dekodierung, keine Signaturprüfung) (ab v1.6.0)

### Symmetrische Ver- und Entschlüsselung

### Schlüsselreferenzen (`secret.Name`)

Die Schlüssel liegen im Schlüsselbund des Systems. `secret.Name` liefert in der Pipeline **den Schlüsseltext im Original**;
wie dieser interpretiert wird, bestimmt ausschließlich die explizite Schreibweise in der Pipeline (keine Formaterkennung, kein Präfix):

```
sm4_decrypt(c1, key: hex_decode(secret.device_kp), mode: "cbc", iv_hex: "0000…", padding: "pkcs7")
let kout = slice(hex_decode(sm3(hex_decode(secret.mk) + hex_decode(f))), 0, 16)
```

Bei textuellen Passphrasen übergeben Sie den Schlüssel direkt: `sm4_decrypt(…, key: secret.passphrase, …)` (Text als UTF-8-Bytes).

- Der Schlüsselbund speichert ausschließlich Zeichenketten: Was im Eingabefeld steht, liefert auch `secret.Name`
- Schlüsselwerte dienen nur der Berechnung: In Zwischenvorschauen erscheint `***`, und **ein Schlüssel darf nicht die endgültige Ausgabe der Pipeline sein** (dies führt zu einem Fehler);
  sobald er in eine Berechnung eingeht (`hex_decode`, `bytes_of`, Verkettung usw.), wird er wie ein normaler Wert behandelt, was einer expliziten Dereferenzierung entspricht
- `len(secret.x)` liefert die **Zeichenzahl**; für die Byteanzahl schreiben Sie `len(hex_decode(secret.x))`
- Referenzierte, aber nicht erfasste Schlüssel erscheinen als Hinweis oben im Tab „密钥“ der rechten Editorleiste; zur Laufzeit erscheint
  `密钥 'x' 未设置`

Alle Ver- und Entschlüsselungsfunktionen akzeptieren benannte Parameter:

- `key`: Schlüssel (Bytes, oder Text als UTF-8; hexadezimal als `hex_decode(...)`)
- `mode`: `ecb` / `cbc` / `ctr` / `cfb` / `ofb` / `gcm`
- `padding`: `pkcs7` / `zero` / `none` (ECB/CBC standardmäßig pkcs7, die übrigen standardmäßig none;
  `ctr` / `cfb` / `ofb` / `gcm` akzeptieren kein anderes Padding als `none`, sonst meldet die Prüfung einen Fehler)
- `iv` / `iv_hex` / `nonce` / `nonce_hex`: IV für CBC/CTR/CFB/OFB, nonce für GCM
- `aad` / `aad_hex`: zusätzliche authentifizierte Daten für GCM
- `tag` / `tag_len`: GCM-Authentifizierungs-Tag (Standard 16 Byte, am Ende des Chiffretexts; `tag` wird immer hexadezimal
  interpretiert, die Länge muss zu `tag_len` passen)
- `data`: erster positionaler Parameter (standardmäßig der Hauptwert)

| Funktion | Beschreibung |
|---|---|
| `sm4_encrypt` | SM4-Verschlüsselung (Schlüssel 16 Byte) (ab v1.6.0) |
| `sm4_decrypt` | SM4-Entschlüsselung (ab v1.6.0) |
| `aes_encrypt` | AES-Verschlüsselung (Schlüssel 16/24/32 Byte) (ab v1.6.0) |
| `aes_decrypt` | AES-Entschlüsselung (ab v1.6.0) |
| `des3_encrypt` | 3DES-Verschlüsselung (ECB/CBC) (ab v1.6.0) |
| `des3_decrypt` | 3DES-Entschlüsselung (ab v1.6.0) |
| `chacha20_encrypt` | ChaCha20-Verschlüsselung (12-Byte-Nonce) (ab v1.6.0) |
| `chacha20_decrypt` | ChaCha20-Entschlüsselung (ab v1.6.0) |
| `chacha20_poly1305_encrypt` | ChaCha20-Poly1305 authentifizierte Verschlüsselung (16-Byte-Tag hinter dem Chiffretext) (ab v1.6.0) |
| `chacha20_poly1305_decrypt` | ChaCha20-Poly1305 authentifizierte Entschlüsselung (ab v1.6.0) |
| `derive_key` | Schlüsselableitung: `derive_key("sha256", Passphrase, 16)` (ab v1.6.0) |

### Digest und Prüfsummen

- `md5` — MD5-Digest (Hexadezimal, Kleinbuchstaben) (ab v1.6.0)
- `sha1` — SHA1-Digest (Hexadezimal, Kleinbuchstaben) (ab v1.6.0)
- `sha256` — SHA256-Digest (Hexadezimal, Kleinbuchstaben) (ab v1.6.0)
- `sha512` — SHA512-Digest (Hexadezimal, Kleinbuchstaben) (ab v1.6.0)
- `sm3` — SM3-Digest (Hexadezimal, Kleinbuchstaben) (ab v1.6.0)
- `hmac_sha256` — HMAC-SHA256(key, data) (ab v1.6.0)
- `hmac_sha1` — HMAC-SHA1(key, data) (ab v1.6.0)
- `hmac_sm3` — HMAC-SM3(key, data) (ab v1.6.0)
- `crc32` — CRC32/ISO-HDLC (Hexadezimal, Kleinbuchstaben) (ab v1.6.0)
- `crc16_modbus` — CRC16/MODBUS (Hexadezimal, Kleinbuchstaben) (ab v1.6.0)
- `crc16_ccitt` — CRC16/CCITT-FALSE (Hexadezimal, Kleinbuchstaben) (ab v1.6.0)
- `xor_sum` — XOR-Prüfsumme (BCC, Hexadezimal, Kleinbuchstaben) (ab v1.6.0)
- `sum8` — Summenprüfsumme (Hexadezimal, Kleinbuchstaben) (ab v1.6.0)
- `lrc` — Modbus LRC (Hexadezimal, Kleinbuchstaben) (ab v1.6.0)

### Zeichenketten

- `trim` — entfernt Leerraum am Anfang und Ende (ab v1.6.0)
- `ltrim` — entfernt Leerraum links (ab v1.6.0)
- `rtrim` — entfernt Leerraum rechts (ab v1.6.0)
- `upper` — in Großbuchstaben umwandeln (ab v1.6.0)
- `lower` — in Kleinbuchstaben umwandeln (ab v1.6.0)
- `split` — teilt nach Trennzeichen in ein JSON-Array: `split(self, ",")` (ab v1.6.0)
- `join` — fügt ein JSON-Array zu Text zusammen: `join(arr, ",")` (ab v1.6.0)
- `substr` — `substr(s, start, len?)` (ab v1.6.0)
- `replace` — `replace(s, Originaltext, Ersatztext)` (ab v1.6.0)
- `contains` — Enthält-Prüfung (liefert 0/1) (ab v1.6.0)
- `starts_with` — Präfix-Prüfung (liefert 0/1) (ab v1.6.0)
- `ends_with` — Suffix-Prüfung (liefert 0/1) (ab v1.6.0)
- `regex_match` — ob der reguläre Ausdruck passt (liefert 0/1) (ab v1.6.0)
- `regex_capture` — N-te Capture-Gruppe des regulären Ausdrucks (Standard 1) (ab v1.6.0)
- `regex_replace` — Ersetzen per regulärem Ausdruck (ab v1.6.0)
- `format` — formatiert mit `{}`-Platzhaltern: `format("t={}", x)` (ab v1.6.0)
- `pad` — `pad(s, Breite, Füllzeichen)` (ab v1.6.0)

### Zahlen

- `int` — in eine Ganzzahl umwandeln: `int(v)` oder `int(v, 16)` (ab v1.6.0)
- `float` — in eine Zahl umwandeln (ab v1.6.0)
- `to_hex` — Zahl als Hexadezimaltext (Großbuchstaben) (ab v1.6.0)
- `round` — kaufmännisch runden (ab v1.6.0)
- `floor` — abrunden (ab v1.6.0)
- `ceil` — aufrunden (ab v1.6.0)
- `abs` — Betrag (ab v1.6.0)
- `min` — kleinerer Wert (ab v1.6.0)
- `max` — größerer Wert (ab v1.6.0)
- `clamp` — `clamp(x, Untergrenze, Obergrenze)` (ab v1.6.0)
- `scale` — lineare Umrechnung: `scale(x, k, b) = x*k + b` (ab v1.6.0)

### Binärdaten

- `len` — Byteanzahl / Zeichenzahl / Arraylänge (ab v1.6.0)
- `at` — liest das i-te Byte: `at(i)` oder `at(data, i)` (ab v1.6.0)
- `slice` — schneidet Bytes heraus: `slice(start, end)` oder `slice(data, start, end)` (ab v1.6.0)
- `u8` — vorzeichenloses 8-Bit an der Position (ab v1.6.0)
- `i8` — vorzeichenbehaftetes 8-Bit an der Position (ab v1.6.0)
- `u16be` — vorzeichenlos 16 Bit, Big-Endian (ab v1.6.0)
- `u16le` — vorzeichenlos 16 Bit, Little-Endian (ab v1.6.0)
- `i16be` — vorzeichenbehaftet 16 Bit, Big-Endian (ab v1.6.0)
- `i16le` — vorzeichenbehaftet 16 Bit, Little-Endian (ab v1.6.0)
- `u32be` — vorzeichenlos 32 Bit, Big-Endian (ab v1.6.0)
- `u32le` — vorzeichenlos 32 Bit, Little-Endian (ab v1.6.0)
- `i32be` — vorzeichenbehaftet 32 Bit, Big-Endian (ab v1.6.0)
- `i32le` — vorzeichenbehaftet 32 Bit, Little-Endian (ab v1.6.0)
- `u64be` — vorzeichenlos 64 Bit, Big-Endian (ab v1.6.0)
- `u64le` — vorzeichenlos 64 Bit, Little-Endian (ab v1.6.0)
- `i64be` — vorzeichenbehaftet 64 Bit, Big-Endian (ab v1.6.0)
- `i64le` — vorzeichenbehaftet 64 Bit, Little-Endian (ab v1.6.0)
- `f32be` — 32-Bit-Gleitkommazahl, Big-Endian (ab v1.6.0)
- `f32le` — 32-Bit-Gleitkommazahl, Little-Endian (ab v1.6.0)
- `f64be` — 64-Bit-Gleitkommazahl, Big-Endian (ab v1.6.0)
- `f64le` — 64-Bit-Gleitkommazahl, Little-Endian (ab v1.6.0)
- `bit` — liest ein einzelnes Bit (`bit(3)` oder `bit(data, 3)`) (ab v1.6.0)
- `bits` — liest ein Bitfeld (`bits(value, start, width)`) (ab v1.6.0)

### JSON

- `get` — liest einen Wert über einen RFC-6901-Pfad: `get("/data/temp")` (ab v1.6.0)
- `set` — schreibt in JSON zurück: `set("/data/x", 1)` (der Elternknoten muss bereits existieren) (ab v1.6.0)
- `del` — löscht ein JSON-Feld (ab v1.6.0)
- `has` — ob der Pfad existiert (liefert 0/1) (ab v1.6.0)
- `keys` — Array der Objektschlüssel (ab v1.6.0)
- `merge` — flache Zusammenführung zweier JSON-Objekte (ab v1.6.0)

RFC-6901-Escaping: `~1` steht für `/`, `~0` für `~`.

### Zeit

- `now` — aktuelle Zeit (Epoch-Sekunden) (ab v1.6.0)
- `parse_time` — parst eine Zeit nach Format: `parse_time(text, "%Y-%m-%d %H:%M:%S")` (ab v1.6.0)
- `time_format` — gibt die lokale Zeit als Text im Format aus (ab v1.6.0)
- `minutes_between` — Zeitdifferenz (Minuten, a - b) (ab v1.6.0)
- `seconds_between` — Zeitdifferenz (Sekunden, a - b) (ab v1.6.0)
- `epoch_ms` — in Epoch-Millisekunden umrechnen (ab v1.6.0)
- `fmt_delta` — Zeitdifferenz als Text (zum Beispiel 1m 5s) (ab v1.6.0)
- `today_at` — Zeitpunkt heute zur lokalen Stunde:Minute (Epoch-Sekunden) (ab v1.6.0)

Zeitwerte können Epoch-Sekunden (Zahl) oder erkennbarer Zeittext sein (RFC3339, `%Y-%m-%d %H:%M:%S` usw.).

### Logik

- `if` — `if(Bedingung, Wert_wahr, Wert_falsch)` (ab v1.6.0)
- `coalesce` — liefert den ersten auswertbaren und nicht leeren Wert (ab v1.6.0)

### Tag-Index

Das Funktionsfenster filtert Funktionen nach Tags; mehrere Tags wirken als **Vereinigung**, das Ergebnis wird anschließend
mit dem Suchbegriff geschnitten. Standardmäßig werden nur die ersten Tags angezeigt (bereits gewählte zuerst), der Pfeil am
Zeilenende klappt alle auf:

`解密` (Entschlüsseln), `加密` (Verschlüsseln), `压缩` (Komprimierung), `校验和` (Prüfsumme),
`JSON`, `正则` (Regulärer Ausdruck), `时间` (Zeit), `取字节` (Bytes lesen).

| Tag | Abgedeckte Funktionen |
|---|---|
| `解密` (Entschlüsseln) | `sm4_decrypt`, `aes_decrypt`, `des3_decrypt`, `chacha20_decrypt`, `chacha20_poly1305_decrypt` |
| `加密` (Verschlüsseln) | `sm4_encrypt`, `aes_encrypt`, `des3_encrypt`, `chacha20_encrypt`, `chacha20_poly1305_encrypt` |
| `压缩` (Komprimierung) | `gzip_decode`, `zlib_decode`, `deflate_decode`, `gzip_encode` |
| `校验和` (Prüfsumme) | `crc32`, `crc16_modbus`, `crc16_ccitt`, `xor_sum`, `sum8`, `lrc` |
| `JSON` | `json_parse`, `json_stringify`, `json_wrap`, `jwt_decode`, `get`, `set`, `del`, `has`, `keys`, `merge` |
| `正则` (Regulärer Ausdruck) | `regex_match`, `regex_capture`, `regex_replace` |
| `时间` (Zeit) | `now`, `parse_time`, `time_format`, `minutes_between`, `seconds_between`, `epoch_ms`, `fmt_delta`, `today_at` |
| `取字节` (Bytes lesen) | `len`, `at`, `slice`, `u8`…`f64le` alle Auslesefunktionen fester Breite, `bit`, `bits` |

Tags beeinflussen nur, „wie man eine Funktion findet“, nicht die Auswertungssemantik. Ein Doppelklick auf einen Funktionsnamen
fügt die Aufrufvorlage an der Cursorposition ein; bei Ver- und Entschlüsselungsfunktionen wird zusätzlich `key: hex_decode(secret.)`
vorbelegt und der Cursor hinter den Punkt gesetzt.

## 5. Fähigkeitstabelle der Algorithmen

Algorithmus × Modus × Padding sind durch eine statische Tabelle in `src/pipeline/codec/algo.rs` eingeschränkt; die Prüfung erfolgt bereits beim Speichern.

| Algorithmus | Modus | Padding | Schlüssellänge | Stufe |
|---|---|---|---|---|
| SM4 | ecb / cbc / ctr / cfb / ofb / gcm | pkcs7 / zero / none | 16 | P0 |
| AES | ecb / cbc / ctr / cfb / ofb / gcm | pkcs7 / zero / none | 16 / 24 / 32 | P0 |
| 3DES | ecb / cbc | pkcs7 / zero / none | 24 | P1 |
| ChaCha20 | Stromchiffre (12-Byte-Nonce) | — | 32 | P1 |
| ChaCha20-Poly1305 | AEAD (12-Byte-Nonce) | — | 32 | P1 |

GCM akzeptiert kein Block-Padding, das Tag ist standardmäßig 16 Byte; beim Entschlüsseln kann das Tag am Ende des Chiffretexts
stehen oder mit `tag` separat angegeben werden.

## 6. Schlüssel

- Die Konfigurationsdatei (`netassistant_config.json`) speichert nur **Schlüsselnamen** (`key_names`), kein Schlüsselmaterial.
- Schlüssel sind **global**: Sie sind an keine Verbindung gebunden, derselbe Schlüssel kann in Pipelines beliebiger Verbindungen
  über `secret.Name` referenziert werden; das Löschen einer Verbindung löscht auch keine Schlüssel.
- Schlüssel liegen im Schlüsselbund des Systems: Windows Anmeldeinformationsverwaltung / macOS Keychain, Eintragsname `NetAssistant/{Schlüsselname}`.
- In Umgebungen ohne Schlüsselbund wird auf die Klartextdatei `secrets.json` im Konfigurationsverzeichnis zurückgegriffen; Oberfläche und Protokoll warnen ausdrücklich.
- Schlüsselinhalte werden unverändert gespeichert: Ist der Inhalt hexadezimal, dekodieren Sie ihn mit `hex_decode(secret.Name)`; ist er eine Passphrase,
  übergeben Sie ihn direkt; es gibt keine Präfixe wie `hex:` / `text:`
- Für Schlüsselnamen sind Buchstaben, Ziffern und Unterstriche empfehlenswert: `secret.Name` muss als Bezeichner schreibbar sein,
  Namen mit Leerzeichen oder chinesischen Zeichen lassen sich in der Pipeline nicht referenzieren.
- Im Tab „密钥“ der rechten Editorleiste lassen sich Schlüssel erfassen, überschreiben und löschen; Schlüsselnamen, die „in Schritten referenziert,
  aber noch nicht erfasst“ sind, stehen oben und lassen sich mit einem Klick nachtragen.
- Referenzierte, aber nicht erfasste Schlüssel verhindern das Speichern nicht; erst bei der Ausführung dieses Schritts schlägt die Verarbeitung fehl.
- Die Liste der Schlüsselnamen dient ausschließlich der Anzeige in der Oberfläche; exportierte Konfigurationen enthalten von Natur aus kein Schlüsselmaterial.

## 7. Drei Zustände und Diagramm-Semantik

- Der Status wird über das **aktuell aufbewahrte Fenster** und ausschließlich für die **Empfangsrichtung** gezählt: Erfolg / Fehler (Schritt N) / Nicht verarbeitet.
- „Nicht verarbeitet“ umfasst: Pipeline nicht aktiviert, Flut-Schutz bei mehr als 1000 Nachrichten in einem Stapel, Senderichtung.
- Diagrammserien liegen in einem eigenen Ringpuffer und werden nicht mit dem Aufbewahrungsfenster der Nachrichten (`keep_last`) verworfen; die Kapazität
  bestimmt die „maximale Punktzahl“ des Diagramms.
- `x` / `y` des Diagramms sind ebenfalls Ausdrücke: `self` ist der Hauptwert der Pipeline, `rx` steht für die Rohbytes; ein JSON-Pfad ist nur Syntaxzucker für `get()`.
- Nach dem Wechsel der Pipeline, dem Ändern eines Schlüssels oder dem Bearbeiten von Schritten werden Nachrichtenfenster und Diagrammserien neu berechnet
  (alte Punkte werden anhand des Fingerabdrucks verworfen).

### 7.1 Verhältnis von Diagramm-Ausdrücken und Pipeline

Diagramme und Pipelines sind **dieselbe Sprache**: derselbe Parser, dieselbe Funktionstabelle, dasselbe `self` / `rx.*` / Indexzugriff / `|>`.
Es gibt nur zwei Unterschiede:

| Unterschied | Pipeline | Diagramm x / y |
|---|---|---|
| Struktur | mehrere Schritte, `let` / `set` möglich | **ein einzelner Ausdruck**, kein `let`, kein mehrzeiliger Aufbau |
| Fehlerstelle | `Schritt N, Spalte M: …` | `X-Achse / Y-Achse, Spalte M: …` (ohne Schrittnummer) |

Wenn Sie im Diagramm „zuerst parsen, dann ein Feld lesen“ möchten, verwenden Sie daher einen **Pipeline-Ausdruck** statt mehrerer Schritte:

```
float(json_parse["a"])            # der Hauptwert ist der Text {"a":67}
float(json_parse["data"]["temp"]) # verschachtelte Felder Ebene für Ebene mit []
float(get("/data/temp"))          # äquivalent, wenn der Hauptwert bereits JSON ist
```

Einen Mitgliedszugriff wie `self.a` gibt es **nicht**; er meldet „未定义标识符（不支持成员访问）“ (unbekannter Bezeichner, kein Mitgliedszugriff).

### 7.2 Konfiguration ohne Eingabe

Im Diagrammdialog lässt sich alles auch ohne Tippen zusammenstellen:

- **Felder**: X- und Y-Achse haben jeweils ein „取字段“, das Zeit und Index, den Hauptwert, Offsets in den Rohbytes
  sowie die JSON-Felder der **zuletzt empfangenen Nachricht** gruppiert auflistet; ein Klick fügt den Ausdruck an der Cursorposition ein
  (nach einem Byte-Zugriff steht der Cursor auf dem Offset).
- **Vorlagen**: Einzelwert, JSON-Feld, 16-Bit-Binärwert, Framelänge – ein Klick füllt beide Achsen.
- **Probe**: wertet mit der zuletzt empfangenen Nachricht sofort aus und zeigt den Trefferwert, den Zeitpunkt und die Datenquelle
  oder den Fehlergrund.
- **Syntaxhilfe**: nutzt dasselbe Dokument wie der Pipeline-Editor (diese Datei, offline eingebettet).
- **Rechtsklick**: Rechtsklick auf eine Nachrichtenblase → „Als Diagramm-Y-Achse setzen“, dann direkt aus den Feldern dieser Nachricht wählen.

## 8. P2-Vorbehalt (v1.1, nicht verfügbar)

Die folgenden Funktionen sind nur registriert, nicht implementiert; ihre Verwendung in einer Pipeline meldet beim Speichern
„P2 预留能力“ (P2-Vorbehaltsfähigkeit, ab v1.1):

`sm2_decrypt`, `sm2_sign`, `zuc_encrypt`, `rc4`, `rsa_decrypt`, `hkdf`, `pbkdf2`,
`base32_decode`, `base58_decode`, `cbor_decode`, `msgpack_decode`, `der_fields`,
`to_tz`, `map`, `filter`, `pluck`, `sort`.

Ausdrücklich nicht unterstützt: SM1 (kein öffentlicher Algorithmus), SM9 (identitätsbasierte Kryptographie, keine reine Rust-Implementierung), Protobuf (externes Schema erforderlich).
