---
title: Erste Schritte und Rezepte für die Nachrichtenverarbeitung
description: Vom ersten Frame zur Pipeline – ein Fünf-Minuten-Einstieg, Rezepte für typische Szenarien und Fehlersuche; alle Beispiele sind durch Regressionstests abgedeckt.
---

# Erste Schritte und Rezepte für die Nachrichtenverarbeitung

Dieses Dokument richtet sich an alle, die zum ersten Mal eine Pipeline schreiben: von einem einzelnen Frame
über schrittweise erzeugte Diagramme bis zu fertigen Rezepten für konkrete Szenarien.
Eingabe, Schritte und Ausgabe jedes Beispiels sind durch Regressionstests abgedeckt (`cookbook_cases` /
`cookbook_errors` in `src/pipeline/tests_vectors.rs`) und lassen sich direkt in den Pipeline-Editor kopieren.

Die vollständige Syntax und Funktionstabelle finden Sie in der [Sprachreferenz](/de/pipeline-language).

## Zuerst eine Sache verstehen: der Hauptwert `self`

Eine Pipeline ist eine **Datenkette**: Jeder Schritt übernimmt das Ergebnis des vorherigen Schritts
(den „Hauptwert“, geschrieben `self`), verarbeitet es und reicht es an den nächsten Schritt weiter.
Jeder Funktionsaufruf ohne Argument arbeitet standardmäßig auf `self`:

```
base64_decode      ← entspricht base64_decode(self)
```

Kurze Pipelines kommen daher mit einem Schritt pro Zeile und ohne Argumente aus; wenn Zwischenergebnisse
erhalten bleiben sollen, vergeben Sie mit `let` einen Namen. Der Trace in der Editor-Vorschau zeigt Typ und
Inhalt des Hauptwerts nach jedem Schritt – schauen Sie zuerst dort nach, wenn es nicht weitergeht.

## In fünf Minuten zum Ziel: Temperaturwert aus einer Base64-Nachricht

**Eingabe** (Inhalt des Empfangs-Frames):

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

**Ausgabe**: `25.5`

Verlauf des Hauptwerts:

| Schritt | Typ des Hauptwerts | Inhalt |
|---|---|---|
| Start | bytes | Base64-Text |
| `base64_decode` | bytes | `{"deviceId":"SN-0001","data":{"temp":25.5}}` |
| `json_parse` | json | dasselbe JSON-Objekt wie oben |
| `get("/data/temp")` | json | `25.5` (Zahl) |
| `float(self)` | number | `25.5` |

Damit lässt sich dieser Schritt bereits im „Diagramm“ als Y-Achse festlegen.

## Eine Kurve für Felder aus einer JSON-Meldung

**Eingabe**: `{"a":67}` (pro Frame eine Zahl, zum Beispiel eine vom Gerät gemeldete Temperatur)

Klicken Sie im „Diagramm“-Dialog bei der Y-Achse auf „取字段“ → „JSON 字段“ → `a`, dann sehen beide Achsen so aus:

| Achse | Ausdruck | Bedeutung |
|---|---|---|
| X-Achse | `rx.received_at` | Empfangszeitpunkt (Epoch-Sekunden) |
| Y-Achse | `float(json_parse["a"])` | den Hauptwert als JSON parsen, `a` herausnehmen und in eine Zahl umwandeln |

Von Hand geht es genauso: `json_parse` ohne Klammern bedeutet „verarbeitet den aktuellen Hauptwert“, `["a"]` ist ein Indexzugriff auf ein Feld.
Verschachtelte Felder schreiben Sie Ebene für Ebene: `float(json_parse["data"]["temp"])`.

Zwei Hinweise:

- Diagramm x / y ist **ein einzelner Ausdruck**, `let` und mehrere Zeilen sind nicht möglich (ein Fehler nennt nur die Spalte, kein „Schritt N“).
- Die Sprache kennt keinen Mitgliedszugriff, `self.a` meldet „未定义标识符“.

Wenn Sie zuerst entschlüsseln / Base64 dekodieren müssen, wählen Sie in der „数据视图“ eine Pipeline und lassen Dekodierung und Parsen
von der Pipeline erledigen; die Y-Achse schreibt dann weiterhin nur `float(json_parse["a"])` – `self` ist in diesem Fall die Ausgabe der Pipeline.

Nach dem Schreiben sehen Sie in der Zeile „试算“ das Ergebnis: Sie rechnet einmal mit der zuletzt empfangenen Nachricht und zeigt den Trefferwert,
den Zeitpunkt und die Datenquelle (Rohframe / Pipeline-Name), bei einem Fehler direkt den Grund. Alternativ klicken Sie mit der rechten Maustaste
auf eine Nachrichtenblase → „Als Diagramm-Y-Achse setzen“ und wählen ein Feld dieser Nachricht aus.

## Rezepte

### 1. Binärframe: Länge lesen, dann Felder schneiden

**Eingabe** (hexadezimal): `00 05 48 65 6C 6C 6F`

```
let frame = self
let len = int(u16be(frame, 0))
text_of(slice(frame, 2, 2 + len))
```

**Ausgabe**: `Hello`

Kernpunkte: `u16be(frame, 0)` liest ab Offset 0 16 Bit in Big-Endian; `slice(Daten, Start, Ende)` verwendet
ein links geschlossenes, rechts offenes Intervall. Speichern Sie den Rohframe zuerst mit `let frame = self`,
denn sobald der Hauptwert überschrieben ist, sind die Rohbytes nicht mehr erreichbar.

### 2. CRC16/MODBUS-Prüfsumme

**Eingabe** (hexadezimal): `31 32 33 34 35 36 37 38 39` (ASCII `123456789`)

```
crc16_modbus
```

**Ausgabe**: `4b37`

Dies ist der Standard-Prüfwert `0x4B37` von CRC16/MODBUS. `crc16_modbus` liefert Hexadezimaltext;
wenn Sie ihn mit dem Prüffeld im Frame vergleichen wollen, schneiden Sie denselben Datenbereich heraus,
berechnen beide Prüfwerte getrennt und vergleichen die Texte mit `==`.

### 3. AES-128-CBC entschlüsseln

**Eingabe** (Base64-Chiffretext): `DYWqPAMQHEk7O2nSn7yGTQ==`

```
base64_decode
aes_decrypt(key: hex_decode("000102030405060708090a0b0c0d0e0f"), mode: "cbc", iv_hex: "101112131415161718191a1b1c1d1e1f", padding: "pkcs7")
```

**Ausgabe**: `hello pipeline!`

Kernpunkte: `iv_hex` nimmt Hexadezimaltext entgegen; `key:` nimmt Bytes entgegen, deshalb wird der Schlüssel
zuerst mit `hex_decode` dekodiert. Im praktischen Einsatz ersetzen Sie `hex_decode("…")` durch
`hex_decode(secret.Name)`, dann muss der Schlüssel nicht in der Pipeline stehen.

### 4. Millisekunden-Zeitstempel auf Sekunden normalisieren

**Eingabe**:

```json
{"timestamp":1797504000000}
```

```
json_parse
get("/timestamp")
self / 1000
```

**Ausgabe**: `1797504000`

Die X-Achse des Diagramms erwartet Epoch-Sekunden; solche Millisekunden-Zeitstempel werden daher vor dem
Eintragen ins Diagramm durch 1000 geteilt.

### 5. Protokollfelder per regulärem Ausdruck extrahieren

**Eingabe** (Text): `temp=25.5 hum=61.2`

```
regex_capture(self, "temp=([0-9.]+)")
float(self)
```

**Ausgabe**: `25.5`

`regex_capture(Text, Regulärer Ausdruck, Gruppennummer?)` liefert standardmäßig die 1. Capture-Gruppe;
ein fehlerhafter regulärer Ausdruck führt direkt zum Fehler „正则未匹配“ statt still einen leeren Wert zu liefern.

### 6. Ersatzwert bei fehlendem Feld

**Eingabe**:

```json
{"a":1}
```

```
json_parse
if(has("/b"), get("/b"), 0)
```

**Ausgabe**: `0`

`has` liefert 0/1, `if` wertet nur den zutreffenden Zweig aus, daher schlägt `get("/b")` nicht fehl, wenn das
Feld fehlt. Beachten Sie, dass `coalesce(get("/b"), 0)` dafür **nicht** verwendet werden kann: `0` gilt als
leerer Wert, am Ende erscheint der Fehler „coalesce 没有任何可用值“.

### 7. JSON in ein neues Feld umordnen

**Eingabe**:

```json
{"temp":25.5}
```

```
json_parse
set("/value", get("/temp"))
json_stringify
```

**Ausgabe**: `{"temp":25.5,"value":25.5}`

`set` schreibt nur in bereits existierende Elternknoten; wenn ein Feld auf oberster Ebene neu angelegt werden
soll, verpacken Sie den Wert direkt mit `json_wrap` in eine Ebene.

### 8. Doppelter Umschlag: Kout per SM3 ableiten, dann zwei SM4-CBC-Schichten entschlüsseln

**Eingabe** (Umschlag-JSON aus dem Empfangs-Frame):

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

**Ausgabe**:

```json
{"timestamp":1797504000000,"messageId":"1fb34f59-aa37-4546-8c74-c8d2c77fac76","deviceId":"370000","data":[{"orderId":"ORD202612170001","droneId":"DRONE-370000-0001","longitude":117.000923,"latitude":36.675807,"height":120.5,"ifRegistration":"未知","registrationId":""}]}
```

Kernpunkte:

- `sm3(...)` liefert **Hexadezimaltext**; erst `hex_decode`, dann mit `slice` die ersten 16 Bytes entnehmen;
- beide Schichten verwenden CBC + Null-IV + PKCS7;
- `MK` und `PK` stehen nur zur einfachen Reproduktion als Literale; im Produktivbetrieb ersetzen Sie sie durch
  `hex_decode(secret.mk)` und `hex_decode(secret.pk)`; die Schlüsselnamen entsprechen den Einträgen im Tab
  „密钥“ der rechten Editorleiste.

## Schlüssel verwenden

- Der Schlüsselbund speichert nur den **Originaltext**: Wenn Sie `85c85f…41ec` erfassen, liefert `secret.mk` genau diese Zeichenkette;
- Hexadezimale Schlüssel müssen explizit dekodiert werden: `key: hex_decode(secret.pk)`;
- Textuelle Passphrasen werden direkt übergeben: `key: secret.passphrase` (als UTF-8-Bytes);
- Ein Schlüssel darf nicht die endgültige Ausgabe der Pipeline sein, in der Vorschau erscheint `***`; `len(secret.x)` liefert die Zeichenzahl.

## Häufige Fehler

| Fehler | Ursache | Behebung |
|---|---|---|
| `PKCS#7 填充非法（末字节 185）` | Schlüssel, IV oder Modus sind falsch, das Ergebnis sind Zufallsbytes | Parameter des Algorithmus prüfen; denselben Chiffretext zuerst mit einem bekannten Werkzeug verifizieren |
| `SM4 密钥长度不符：需要 16 字节，实际 24 字节` | Der Schlüssel hat nicht die vom Algorithmus geforderte Länge | SM4/AES verwenden 16/24/32 Byte; Passphrasen zuerst mit `derive_key` ableiten |
| `JSON 路径不存在: /nope` | Der Pfad ist falsch geschrieben, oder der vorherige Schritt lieferte kein JSON | Zuerst `json_parse`; mit `has("/nope")` prüfen und dann lesen |
| `密钥 'missing' 未设置（请在管道编辑器中录入该密钥）` | Die Pipeline referenziert einen Namen, der im Schlüsselbund fehlt | Im Tab „密钥“ der rechten Leiste erfassen oder den Namen an die Pipeline anpassen |
| `正则未匹配: temp=...` | Der reguläre Ausdruck passt nicht zur Eingabe | Zuerst mit `regex_match` prüfen, dann die Capture-Gruppe lesen |

Reihenfolge der Fehlersuche: Prüfen Sie zuerst im Vorschau-Trace, **in welchem Schritt der Hauptwert zu welchem Typ wird**,
und dann, in welchem Schritt der Fehler auftritt – Padding- und Schlüsselfehler entstehen immer im Schritt der Ver- bzw.
Entschlüsselung, nicht in der späteren JSON-Verarbeitung.

## Syntax-Schnellreferenz

| Schreibweise | Bedeutung |
|---|---|
| `base64_decode` | Aufruf ohne Argument auf dem Hauptwert, entspricht `base64_decode(self)` |
| `let x = expr` | Zwischenwert festhalten, der Hauptwert bleibt unverändert |
| `f(a, b)` | positionale Parameter |
| `f(key: ..., mode: ...)` | benannte Parameter |
| `a \|> f` | übergibt `a` als Eingabe an `f` |
| `+` | Textverkettung / Byteverkettung (gleicher Typ), Addition von Zahlen |
| `hex_decode` / `bytes_of` / `text_of` | explizite Konvertierung: Hexadezimal→Bytes, beliebiger Wert→Bytes, beliebiger Wert→Text |
