---
title: "HEX-Senden – HEX-Payloads und ASCII-Konvertierung"
description: "Senden Sie rohe Bytes im Hex-Modus, konvertieren Sie bytegenau zwischen Text und Hex, maskieren Sie nicht druckbare Bytes und laden Sie Payloads aus Dateien. Kostenlos und plattformübergreifend."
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
            "description": "Ein Netzwerk-Debug-Tool mit Hex-Senden/-Empfangen, bytegenauer Text- und Hex-Konvertierung, maskierten nicht druckbaren Bytes und Datei-Payloads.",
            "url": "https://netassistant.trydo.top/de/hex-send",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Was ist der Unterschied zwischen Text- und Hex-Senden?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Text kodiert die Eingabe als UTF-8; Hex interpretiert sie als Hexadezimal-Bytes und sendet sie unverändert."
                }
              },
              {
                "@type": "Question",
                "name": "Wie konvertiere ich zwischen Text und Hex?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Das Umschalten der Modi konvertiert die gesamte Payload; das Nachrichtenmenü und die Toolbox bieten einmalige Konvertierungen, bytegenau."
                }
              },
              {
                "@type": "Question",
                "name": "Wie werden nicht druckbare Bytes angezeigt?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sie werden als \\xNN maskiert, zum Beispiel wird 0x00 zu \\x00."
                }
              },
              {
                "@type": "Question",
                "name": "Kann ich Dateiinhalte senden?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja. Die Dateiquelle unterstützt UTF-8 / GBK / ANSI mit einem Limit von 1 MiB."
                }
              },
              {
                "@type": "Question",
                "name": "Wird Hex-Senden über eine serielle Schnittstelle unterstützt?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Nein. Hex-Senden/-Empfangen funktioniert über TCP/UDP/MQTT; NetAssistant hat keine serielle Unterstützung."
                }
              }
            ]
          }
        ]
      }
---

# HEX-Senden: jedes Byte auf der Leitung kontrollieren

Der Textmodus ist gut für JSON, AT-Befehle und Logs, aber Binärprotokolle verstehen keine Zeichenketten. Frame-Header wie `AA 55`, Registeradressen wie `0x00 0x0A` und Abschlusszeichen wie `0D 0A` müssen als Bytes übertragen werden. Der **Hex-Modus** von NetAssistant sendet rohe Bytes – er sendet nicht die Zeichen „AA 55“ als Text.

> [NetAssistant herunterladen](/de/download) · [TCP-Debug-Tool](/de/tcp-debug-tool) · [Alle Funktionen](/de/features)

![Hex-Senden und -Empfangen](../../assets/screenshots/en/screenshot_hex.png)

## Für wen es gedacht ist

- **Binärprotokoll-Integration**: benutzerdefinierte Header, Längen, Befehlscodes und Prüfsummen
- **Gerätebefehle**: Frames mit `0x00` oder nicht druckbaren Daten
- **Protokoll-Replay**: einen Frame aus einem Mitschnitt oder Handbuch einfügen und unverändert erneut senden
- **Prüfsummenprüfung**: vor dem Senden eine CRC berechnen und mit der Antwort vergleichen

## Text- vs. Hex-Modus

| Modus | Was `41 42` sendet | Am besten für |
| ---- | ---- | ---- |
| Text | UTF-8-Bytes für `4`, `1`, Leerzeichen, `4`, `2` | JSON, AT-Befehle, lesbare Logs |
| Hex | Die beiden Bytes `0x41` `0x42` | Binärframes, Protokolle fester Länge, Prüfsummen |

Der häufigste Fehler ist, einen Frame in Hex zu schreiben, aber zu vergessen, den Modus umzuschalten, sodass die Gegenstelle eine ASCII-Zeichenkette empfängt. Prüfen Sie den Modus vor dem Senden und das Anzeigeformat im Empfangsbereich.

## Konvertierung und Maskierung

- Das Umschalten des Sendebereichs zwischen Text und Hex konvertiert die Payload als UTF-8
- Das Nachrichtenkontextmenü bietet **In Hex konvertieren / In Text konvertieren**, mit dem Ergebnis in einem Fenster, aus dem Sie kopieren können
- Die Gruppe Konvertieren der Toolbox hat getrennte Blöcke Text → Hex und Hex → Text
- Nicht druckbare Bytes werden als `\xNN` maskiert, und der Roundtrip ist bytegenau
- Sechs Prüfsummen können auf eine Auswahl oder eine ganze Nachricht angewendet werden: XOR / Sum8 / LRC / CRC16-Modbus / CRC16-CCITT-FALSE / CRC32

![Text- und Hex-Konvertierung](../../assets/screenshots/en/screenshot_text_hex_convert.png)

## Ein vollständiger Sendeworkflow

Nehmen wir einen benutzerdefinierten Frame `AA 55 | Länge | Befehl | Daten | CRC16`:

1. Stellen Sie die Bytes ohne Prüfsumme zusammen, z. B. `AA 55 04 01 00 02 03 04`
2. Fügen Sie sie in die Gruppe Prüfsumme der Toolbox ein und lesen Sie das CRC16-Ergebnis ab
3. Hängen Sie die Prüfsumme in der von Ihrem Protokoll geforderten Byte-Reihenfolge an
4. Wechseln Sie in den Hex-Modus, fügen Sie den vollständigen Frame ein und senden Sie
5. Lassen Sie den Empfangsbereich in der Hex-Anzeige und vergleichen Sie die Antwort Byte für Byte

Aktivieren Sie das periodische Senden für wiederholte Befehle oder verwenden Sie Antwortregeln, um einen festen Frame zurückzugeben, wenn die Anfrage-Bytes passen.

## Dateiquelle

Bei langen Frames, die aus Firmware oder einem Paketmitschnitt exportiert wurden, sparen Sie sich das manuelle Kopieren: Die Dateiquelle lädt eine lokale Datei in den Sendebereich, unterstützt UTF-8-/GBK-/ANSI-Dekodierung mit Vorschau, zeigt eine lesbare Dateigröße und akzeptiert bis zu **1 MiB** pro Datei.

## FAQ

### Was ist der Unterschied zwischen Text- und Hex-Senden?

Text kodiert die Eingabe als UTF-8; Hex interpretiert sie als Hexadezimal-Bytes und sendet sie unverändert.

### Wie konvertiere ich zwischen Text und Hex?

Das Umschalten der Modi konvertiert die gesamte Payload; das Nachrichtenmenü und die Toolbox bieten einmalige Konvertierungen, bytegenau.

### Wie werden nicht druckbare Bytes angezeigt?

Sie werden als `\xNN` maskiert, zum Beispiel `0x00` wird zu `\x00`.

### Kann ich Dateiinhalte senden?

Ja. Die Dateiquelle unterstützt UTF-8 / GBK / ANSI mit einem Limit von 1 MiB.

### Wird Hex-Senden über eine serielle Schnittstelle unterstützt?

Nein. Hex-Senden/-Empfangen funktioniert über TCP/UDP/MQTT; NetAssistant hat keine serielle Unterstützung.

## Verwandte Seiten

- [Modbus-TCP-Debugging](/de/modbus-tcp)
- [TCP-Debug-Tool](/de/tcp-debug-tool)
- [TCP-Sticky-Packets](/de/tcp-sticky-packet)
- [Windows-Netzwerk-Debugging-Tool](/de/windows-network-debug-tool)
- [Alle Funktionen](/de/features)
- [NetAssistant herunterladen](/de/download)
