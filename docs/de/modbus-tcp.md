---
title: "Modbus-TCP-Debugging – Frames und CRC16"
description: "Modbus-TCP-Frames als strukturiertes Hex erstellen und senden, rohe Antworten prüfen, Logs exportieren und CRC16-Modbus in der Toolbox berechnen. Kein nativer Modbus-Parser."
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
            "description": "Ein Netzwerk-Debug-Tool zum Erstellen und Senden von Modbus-TCP-Frames als Hex, mit CRC16-Modbus in der Toolbox und automatischen Antworten.",
            "url": "https://netassistant.trydo.top/de/modbus-tcp",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Ist NetAssistant ein Modbus-Protokoll-Client?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Nein. Es bietet TCP-Konnektivität und Hex-Senden/-Empfangen; Funktionscodes und Daten erstellen Sie selbst."
                }
              },
              {
                "@type": "Question",
                "name": "Benötigt Modbus TCP eine CRC?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Nein. MBAP enthält ein Längenfeld, und TCP garantiert die Integrität; CRC16-Modbus ist für RTU-Frames gedacht."
                }
              },
              {
                "@type": "Question",
                "name": "Wie erstelle ich eine Anfrage?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Verketten Sie Transaktions-ID + 0000 + Länge + Einheit-ID + Funktionscode + Daten und senden Sie sie im Hex-Modus."
                }
              },
              {
                "@type": "Question",
                "name": "Kann ein Modbus-Slave simuliert werden?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Auf Byte-Ebene: Mit einem TCP-Server auf 502 lauschen und über Antwortregeln festes Hex zurückgeben. Registermodelle und Exception-Codes benötigen ein echtes Gerät oder einen dedizierten Simulator."
                }
              },
              {
                "@type": "Question",
                "name": "Warum antwortet das Gerät nicht?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Prüfen Sie, ob der Port 502 ist, die Einheit-ID stimmt, das Längenfeld zur tatsächlichen Byte-Anzahl passt und ob das Gerät eine RTU-over-TCP-Rahmung erwartet."
                }
              }
            ]
          }
        ]
      }
---

# Modbus-TCP-Debugging: in Hex-Frames kommunizieren

Zuerst die Abgrenzung: **NetAssistant ist kein Modbus-Protokoll-Client**. Es versteht keine Funktionscodes, Registeradressen oder Datenmodelle und liefert keine Punktetabelle. Es bietet eine TCP-Verbindung und Hex-Senden/-Empfangen – Sie erstellen die Bytes gemäß der Modbus-Spezifikation, und das Tool sendet sie unverändert und zeigt die Antwort. Für Integrationsarbeiten, bei denen jedes Byte zählt, ist das oft direkter.

> [NetAssistant herunterladen](/de/download) · [TCP-Debug-Tool](/de/tcp-debug-tool) · [Alle Funktionen](/de/features)

![Hex-Senden und -Empfangen](../../assets/screenshots/en/screenshot_hex.png)

## Für wen es gedacht ist

- **PLC- und Gateway-Integration**: prüfen, ob Port 502 antwortet und Frames korrekt strukturiert sind
- **Protokollentwicklung**: Anfragen und Antworten Byte für Byte vergleichen, einschließlich MBAP-Länge und Einheit-ID
- **Fehlerreproduktion**: einen einzelnen Frame erneut senden, um zu entscheiden, ob der Frame oder die Anwendung das Problem ist
- **Schnelle Prüfungen**: keinen vollständigen Modbus-Master für eine Debugging-Sitzung installieren

## Aufbau eines Modbus-TCP-Frames

Ein Modbus-TCP-Frame besteht aus einem MBAP-Header gefolgt von einer PDU:

| Feld | Länge | Bedeutung |
| ---- | ---- | ---- |
| Transaktions-ID | 2 Byte | Paart Anfrage und Antwort; ein Zähler funktioniert gut |
| Protokoll-ID | 2 Byte | Für Modbus immer `00 00` |
| Länge | 2 Byte | Anzahl der folgenden Bytes (Einheit-ID + PDU) |
| Einheit-ID | 1 Byte | Slave-Adresse, hinter Gateways oft verwendet |
| Funktionscode | 1 Byte | z. B. 03 Holding-Register lesen, 06 Einzelregister schreiben |
| Daten | N Bytes | Startadresse, Anzahl oder Wert |

Hinweis: **Modbus TCP hat keine CRC**. Die Integrität kommt von TCP und dem MBAP-Längenfeld. `CRC16-Modbus` ist eine Modbus-RTU-Prüfsumme und gehört nur an das Ende eines RTU-Frames.

## Beispiel: Holding-Register lesen

10 Holding-Register ab Adresse 0 von Einheit 1 lesen:

```text
00 01 00 00 00 06 01 03 00 00 00 0A
```

- `00 01`: Transaktions-ID
- `00 00`: Protokoll-ID
- `00 06`: Länge = Einheit-ID (1) + Funktionscode (1) + Daten (4)
- `01`: Einheit-ID
- `03`: Holding-Register lesen
- `00 00`: Startadresse
- `00 0A`: Anzahl, 10 Register

Eine normale Antwort könnte sein:

```text
00 01 00 00 00 05 01 03 02 00 64
```

`00 64` ist 100 dezimal. Wird der Funktionscode zu `83`, hat der Slave eine Exception zurückgegeben; konsultieren Sie das Gerätehandbuch für ungültige Adresse, ungültige Anzahl oder Berechtigungsprobleme.

## So geht es in NetAssistant

1. Legen Sie einen TCP-Client an und verbinden Sie sich mit dem Gerät auf Port 502
2. Wechseln Sie den Sendebereich in den Hex-Modus und fügen Sie den vollständigen Frame ein
3. Senden Sie und prüfen Sie die Antwort; lassen Sie die Hex-Anzeige für den Byte-Vergleich aktiv
4. Aktivieren Sie zum Polling das periodische Senden und setzen Sie das Intervall auf Ihre Abtastperiode
5. Um einen Slave zu simulieren, legen Sie einen TCP-Server auf Port 502 an und verwenden Antwortregeln, um eine feste Hex-Antwort zurückzugeben, wenn die Anfrage-Bytes passen

![Text- und Hex-Konvertierung](../../assets/screenshots/en/screenshot_text_hex_convert.png)

## Wohin CRC16-Modbus gehört

Modbus-RTU-Frames über eine serielle Schnittstelle enden mit einer 2-Byte-CRC, niederwertiges Byte zuerst. Die Gruppe Prüfsumme der Toolbox bietet `CRC16-Modbus`: Fügen Sie die Hex-Bytes ohne CRC ein, um den Wert zu erhalten. Da NetAssistant keine serielle Unterstützung hat, ist dies hauptsächlich nützlich, um:

- einen in einem Trace aufgezeichneten oder in einem Handbuch dokumentierten RTU-Frame zu prüfen
- RTU-Bytes für ein Gateway oder einen Protokollkonverter vorzubereiten

Modbus-TCP-Frames benötigen diese Prüfsumme weder noch tragen sie sie.

## FAQ

### Ist NetAssistant ein Modbus-Protokoll-Client?

Nein. Es bietet TCP-Konnektivität und Hex-Senden/-Empfangen; Funktionscodes und Daten erstellen Sie selbst.

### Benötigt Modbus TCP eine CRC?

Nein. MBAP enthält ein Längenfeld, und TCP garantiert die Integrität; CRC16-Modbus ist für RTU-Frames gedacht.

### Wie erstelle ich eine Anfrage?

Verketten Sie Transaktions-ID + 0000 + Länge + Einheit-ID + Funktionscode + Daten und senden Sie sie im Hex-Modus.

### Kann ein Modbus-Slave simuliert werden?

Auf Byte-Ebene: Mit einem TCP-Server auf 502 lauschen und über Antwortregeln festes Hex zurückgeben. Registermodelle und Exception-Codes benötigen ein echtes Gerät oder einen dedizierten Simulator.

### Warum antwortet das Gerät nicht?

Prüfen Sie, ob der Port 502 ist, die Einheit-ID stimmt, das Längenfeld zur tatsächlichen Byte-Anzahl passt und ob das Gerät eine RTU-over-TCP-Rahmung erwartet.

## Verwandte Seiten

- [HEX-Senden](/de/hex-send)
- [TCP-Debug-Tool](/de/tcp-debug-tool)
- [TCP-Sticky-Packets](/de/tcp-sticky-packet)
- [Windows-Netzwerk-Debugging-Tool](/de/windows-network-debug-tool)
- [Alle Funktionen](/de/features)
- [NetAssistant herunterladen](/de/download)
