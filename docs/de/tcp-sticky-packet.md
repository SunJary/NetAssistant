---
title: "TCP-Sticky-Packets – Ursachen und Lösungen"
description: "Warum TCP-Sticky- und Split-Packets auftreten, vier Framing-Lösungen auf Anwendungsebene (feste Länge, Trennzeichen, Längenpräfix, JSON) und wie man sie debuggt."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@graph": [
          {
            "@type": "Article",
            "headline": "TCP-Sticky-Packets: Ursachen, vier Lösungen und Debugging",
            "description": "Erklärt, warum TCP-Sticky- und Split-Packets auftreten, vergleicht Framing mit fester Länge, Trennzeichen, Längenpräfix und selbstbeschreibendem Format und zeigt, wie man sie debuggt.",
            "inLanguage": "de",
            "datePublished": "2026-11-11",
            "dateModified": "2026-11-11",
            "author": { "@type": "Organization", "name": "NetAssistant" },
            "publisher": { "@type": "Organization", "name": "NetAssistant" },
            "mainEntityOfPage": "https://netassistant.trydo.top/de/tcp-sticky-packet"
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Was ist der Unterschied zwischen Sticky- und Split-Packets?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sticky-Packets fassen mehrere Nachrichten in einem Lesevorgang zusammen; Split-Packets teilen eine Nachricht auf mehrere Lesevorgänge auf. Beides bedeutet, dass die Anwendung keine Nachrichtengrenzen definiert hat."
                }
              },
              {
                "@type": "Question",
                "name": "Warum funktioniert es lokal, aber nicht in der Produktion?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Lokale Tests haben oft kleine Schreibvorgänge und große Abstände, sodass ein Senden tendenziell einem Empfangen entspricht. In der Produktion verändern Nagle, Puffer-Zusammenfassung, Latenz und Parallelität die Lesegrenzen."
                }
              },
              {
                "@type": "Question",
                "name": "Sollte ein Längenpräfix Big-Endian oder Little-Endian sein?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Beides funktioniert, wenn beide Seiten übereinstimmen, aber die Big-Endian-Netzwerkbyte-Reihenfolge ist die übliche Konvention. Verwenden Sie eine 4-Byte-Ganzzahl ohne Vorzeichen und erzwingen Sie eine maximale Framegröße."
                }
              },
              {
                "@type": "Question",
                "name": "Welches Trennzeichen sollte ich verwenden?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Wählen Sie eine Sequenz, die in der Payload nicht vorkommen kann. Textprotokolle verwenden häufig \\n oder \\r\\n; wenn die Payload sie enthalten kann, maskieren Sie sie oder verwenden Sie stattdessen ein Längenpräfix."
                }
              },
              {
                "@type": "Question",
                "name": "Warum hat HTTP keine Sticky-Packets?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "HTTP definiert Nachrichtengrenzen auf Anwendungsebene mit Content-Length, Chunked Encoding oder längenpräfigierten Frames."
                }
              },
              {
                "@type": "Question",
                "name": "Leidet UDP unter Sticky-Packets?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Nein. UDP bewahrt Nachrichtengrenzen, kann aber Datagramme verlieren, umordnen oder duplizieren und oberhalb der MTU fragmentieren."
                }
              }
            ]
          }
        ]
      }
---

# TCP-Sticky-Packets: Ursachen, vier Lösungen und Debugging

**Kurzantwort**: TCP ist ein Byte-Stream und bewahrt keine Nachrichtengrenzen. Sticky Packets sind kein TCP-Fehler; sie treten auf, wenn die Anwendung nicht definiert hat, wo eine Nachricht beginnt und endet. Die Lösung ist Framing auf Anwendungsebene: feste Länge, Trennzeichen, Längenpräfix oder ein selbstbeschreibendes Format.

## Wie Sticky- und Split-Packets aussehen

Angenommen, ein Client sendet drei Nachrichten:

```text
Message A: hello
Message B: world
Message C: netassistant
```

Ein Empfänger, der `recv` aufruft, kann Folgendes sehen:

| Fall | Von einem recv zurückgegebener Inhalt | Symptom |
| ---- | ---- | ---- |
| Normal | `hello`, `world`, `netassistant` in drei Lesevorgängen | Erwartet |
| Sticky | `helloworldnetassistant` in einem Lesevorgang | Mehrere Nachrichten zusammengefasst |
| Split | `hel`, dann `loworld` | Eine Nachricht aufgeteilt |
| Gemischt | `hellowor`, dann `ldnetassistant` | Beides gleichzeitig |

Sticky- und Split-Packets sind dasselbe Problem: **Der Empfänger kann Nachrichtengrenzen nicht allein aus dem Byte-Stream bestimmen**.

## Warum es passiert

- **TCP ist ein Byte-Stream**: Es garantiert geordnete, zuverlässige Bytes, nicht die `write`-Grenzen des Senders
- **Nagle-Algorithmus**: kleine Schreibvorgänge können vor der Übertragung zusammengefasst werden
- **MSS/MTU-Grenzen**: große Nachrichten werden auf IP/TCP-Ebene segmentiert
- **Empfangspuffer**: Der Kernel kann mehrere Ankünfte zusammenführen, sodass ein `recv` mehrere Nachrichten zurückgeben kann
- **Aufeinanderfolgende Schreibvorgänge**: eine Schleife kleiner `send`-Aufrufe ist ein häufiger Auslöser

Der Kernpunkt: Nagle zu deaktivieren oder zwischen Sendevorgängen zu schlafen senkt nur die Wahrscheinlichkeit. Es garantiert nicht, dass ein `send` einem `recv` entspricht.

## Vier Framing-Lösungen

### 1. Feste Länge

Jede Nachricht hat dieselbe Länge und wird bei Bedarf mit Leerzeichen oder Nullen aufgefüllt.

- Vorteile: einfachste und schnellste Analyse
- Nachteile: verschwendet Bandbreite und ist unflexibel
- Am besten für: Binärbefehle in festem Format und ältere Industrieprotokolle

### 2. Trennzeichen

Verwenden Sie ein Sonderzeichen oder eine Sequenz als Endmarkierung, z. B. `\n`, `\r\n`, `\0` oder ein benutzerdefiniertes Trennzeichen.

- Vorteile: lesbar und leicht zu prüfen
- Nachteile: Der Inhalt muss das Trennzeichen maskieren; für Binärdaten ungeeignet
- Am besten für: AT-Befehle, Logs, JSON Lines und andere Textprotokolle

### 3. Längenpräfix

Stellen Sie jeder Nachricht ein Längenfeld fester Größe voran. Der Empfänger liest zuerst die Länge und dann genau so viele Payload-Bytes.

```text
+----------+------------------+
| 4B length|   N bytes payload |
+----------+------------------+
```

- Vorteile: binärfreundlich, effizient und eindeutig
- Nachteile: Beide Seiten müssen sich auf Byte-Reihenfolge, Feldgröße und maximale Framelänge einigen
- Am besten für: benutzerdefinierte Binärprotokolle, RPC, Spieleprotokolle und IoT-Geräteprotokolle

### 4. Selbstbeschreibendes Format

Verwenden Sie JSON, Protobuf oder MessagePack, damit der Parser erkennen kann, wann ein vollständiges Objekt endet. Beachten Sie, dass JSON über TCP weiterhin Framing benötigt, üblicherweise eine neue Zeile oder ein Längenpräfix.

- Vorteile: erweiterbar und leicht weiterzuentwickeln
- Nachteile: höhere Analyse-Kosten; JSON ist ausführlich
- Am besten für: Konfiguration, Geschäftsnachrichten und Debugging-APIs

### Vergleich

| Lösung | Grenze | Vorteile | Nachteile | Typischer Einsatz |
| ---- | ---- | ---- | ---- | ---- |
| Feste Länge | Feste Byte-Anzahl | Einfachste, schnellste | Unflexibel, verschwenderisch | Feste Befehle |
| Trennzeichen | Sonderzeichen | Lesbar | Maskierung nötig, nicht binärsicher | Textprotokolle, Logs |
| Längenpräfix | Längenfeld | Binärfreundlich, effizient | Byte-Reihenfolge und Grenzen müssen definiert sein | Benutzerdefinierte Binärprotokolle |
| Selbstbeschreibend | Struktur selbst | Erweiterbar | Analyse-Kosten und Größe | JSON/Protobuf-Nachrichten |

## Codebeispiele

### Längenpräfix: Python-Empfänger

```python
import struct

MAX_FRAME = 1024 * 1024  # 1 MiB, prevents memory abuse

def recv_exact(sock, n):
    buf = b""
    while len(buf) < n:
        chunk = sock.recv(n - len(buf))
        if not chunk:
            raise ConnectionError("connection closed")
        buf += chunk
    return buf

def recv_frame(sock):
    header = recv_exact(sock, 4)
    (length,) = struct.unpack(">I", header)  # big-endian uint32
    if length > MAX_FRAME:
        raise ValueError(f"frame too large: {length}")
    return recv_exact(sock, length)
```

Der Sender schreibt `struct.pack(">I", len(payload)) + payload`.

### Trennzeichen: an Zeilenumbruch aufteilen

```python
buffer = b""

while True:
    chunk = sock.recv(4096)
    if not chunk:
        break
    buffer += chunk
    while b"\n" in buffer:
        line, buffer = buffer.split(b"\n", 1)
        handle(line)  # process one complete line
```

Behalten Sie den unvollständigen Rest in `buffer`; leeren Sie ihn nicht nach jedem `recv`.

## Sticky Packets mit NetAssistant debuggen

NetAssistant bietet vier empfangsseitige Decoder, sodass Sie rohe Bytes mit geframten Nachrichten vergleichen können:

1. Legen Sie eine TCP-Client- oder -Server-Verbindung an
2. Wählen Sie **Roh / Zeilengetrennt / Längenpräfix / JSON** als Decoder
3. Senden Sie Testverkehr und prüfen Sie, ob die Empfangsansicht Nachrichten korrekt aufteilt
4. Wechseln Sie in den Hex-Modus, um Längenfelder, Trennzeichen und Byte-Reihenfolge zu prüfen
5. Verwenden Sie Suche, Favoriten und Export, um lang laufende Sitzungen zu untersuchen

![TCP-Decoder-Einstellungen in NetAssistant](../../assets/screenshots/en/screenshot_tcp_decoder.png)

Der Längenpräfix-Decoder benötigt Feldgröße und Byte-Reihenfolge; der Zeilendecoder benötigt ein Trennzeichen; der JSON-Decoder framt vollständige JSON-Objekte.

## Häufige Missverständnisse

- **„Sticky Packets sind ein TCP-Fehler“**: Nein. TCP liefert einen Byte-Stream; Framing gehört zur Anwendung
- **„Ein größerer Empfangspuffer behebt es“**: Die Puffergröße ändert das Timing, nicht die Nachrichtengrenzen
- **„Nach jedem Senden schlafen“**: Senkt nur die Wahrscheinlichkeit, garantiert keine Korrektheit
- **„UDP hat auch Sticky Packets“**: UDP ist datagrammorientiert und bewahrt Nachrichtengrenzen; es hat stattdessen Verlust-, Umordnungs- und Fragmentierungsprobleme
- **„HTTP hat kein Problem, also ist TCP in Ordnung“**: HTTP definiert Content-Length, Chunked Encoding oder Framelängen. Das ist genau Framing auf Anwendungsebene

## FAQ

### Was ist der Unterschied zwischen Sticky- und Split-Packets?

Sticky-Packets fassen mehrere Nachrichten in einem Lesevorgang zusammen; Split-Packets teilen eine Nachricht auf mehrere Lesevorgänge auf. Beides bedeutet, dass die Anwendung keine Nachrichtengrenzen definiert hat.

### Warum funktioniert es lokal, aber nicht in der Produktion?

Lokale Tests haben oft kleine Schreibvorgänge und große Abstände, sodass ein `send` tendenziell einem `recv` entspricht. In der Produktion verändern Nagle, Puffer-Zusammenfassung, Latenz und Parallelität die Lesegrenzen.

### Sollte ein Längenpräfix Big-Endian oder Little-Endian sein?

Beides funktioniert, wenn beide Seiten übereinstimmen, aber die Big-Endian-Netzwerkbyte-Reihenfolge ist die übliche Konvention. Verwenden Sie eine 4-Byte-Ganzzahl ohne Vorzeichen und erzwingen Sie eine maximale Framegröße.

### Welches Trennzeichen sollte ich verwenden?

Wählen Sie eine Sequenz, die in der Payload nicht vorkommen kann. Textprotokolle verwenden häufig `\n` oder `\r\n`; wenn die Payload sie enthalten kann, maskieren Sie sie oder verwenden Sie stattdessen ein Längenpräfix.

### Warum hat HTTP keine Sticky-Packets?

HTTP definiert Nachrichtengrenzen auf Anwendungsebene mit `Content-Length`, Chunked Encoding oder längenpräfigierten Frames.

### Leidet UDP unter Sticky-Packets?

Nein. UDP bewahrt Nachrichtengrenzen, kann aber Datagramme verlieren, umordnen oder duplizieren und oberhalb der MTU fragmentieren.

## Verwandte Seiten

- [TCP/UDP-Debugging-Anleitung](/de/guide/tcp-udp)
- [TCP-Debug-Tool](/de/tcp-debug-tool)
- [Alle Funktionen](/de/features)
- [NetAssist-Alternative im Vergleich](/de/compare/netassist)
- [NetAssistant herunterladen](/de/download)
