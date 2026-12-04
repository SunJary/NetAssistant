---
title: "TCP-Debug-Tool – Senden, Empfangen und Framing"
description: "TCP-Client- und -Server-Modus, IPv4/IPv6, vier Framing-Decoder, Hex-Payloads, periodisches Senden und Antwortregeln. Kostenlos für Windows, macOS und Linux."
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
            "description": "Ein schlankes TCP-Debug-Tool mit Client- und Server-Modus, vier Framing-Decodern, Hex-Payloads, periodischem Senden und automatischen Antworten.",
            "url": "https://netassistant.trydo.top/de/tcp-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Welche Probleme löst ein TCP-Debug-Tool?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Erreichbarkeit, korrektes Nachrichten-Framing und schnelle Antwortvalidierung – der Kern der meisten TCP-Integrationsarbeiten."
                }
              },
              {
                "@type": "Question",
                "name": "Warum kommen empfangene Daten zusammengeklebt an?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "TCP ist ein Byte-Stream ohne Nachrichtengrenzen. Definieren Sie Grenzen über Zeilenumbrüche, Längenpräfixe oder JSON und wählen Sie den passenden Decoder."
                }
              },
              {
                "@type": "Question",
                "name": "Kann es sowohl als Client als auch als Server agieren?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja, beide Modi werden unterstützt, und der Server-Modus kann mehrere Client-Verbindungen verwalten."
                }
              },
              {
                "@type": "Question",
                "name": "Wird IPv6 unterstützt?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja, sowohl Client- als auch Server-Modus funktionieren mit IPv4 und IPv6."
                }
              },
              {
                "@type": "Question",
                "name": "Werden serielle Schnittstellen oder Unix-Sockets unterstützt?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Nein. NetAssistant behandelt ausschließlich TCP/UDP/MQTT-Netzwerkverbindungen und ist kein Tool für serielle Schnittstellen."
                }
              }
            ]
          }
        ]
      }
---

# TCP-Debug-Tool: Verbinden, Framen und Antworten

Beim TCP-Debugging hakt es meist an drei Stellen: Der Port verbindet nicht, die empfangenen Bytes wirken zusammengeklebt, oder eine Anfrage erhält keine Antwort. NetAssistant vereint alle drei in einem Fenster: Client- und Server-Verbindungen, vier Decoder, Antwortregeln und periodisches Senden.

> [NetAssistant herunterladen](/de/download) · [TCP/UDP-Debugging-Anleitung](/de/guide/tcp-udp) · [Alle Funktionen](/de/features)

![Senden und Empfangen im TCP-Client](../../assets/screenshots/en/screenshot_client.png)

## Für wen es gedacht ist

- **Embedded- und IoT-Entwickler**: TCP-Geräte, Gateways und DTUs debuggen
- **Backend-Entwickler**: eine rohe Anfrage an einen internen Dienst senden, ohne ein Wegwerfskript zu schreiben
- **Protokoll-Integratoren**: Frames Byte für Byte im Hex-Modus prüfen
- **Wer einen Server simuliert**: auf einem lokalen Port lauschen und auf Geräteverbindungen warten

## Drei Verbindungsmodi

| Modus | Zweck | Typischer Einsatz |
| ---- | ---- | ---- |
| TCP-Client | Verbindung zu einer Remote-Adresse und einem Port herstellen | Geräte, Dienstendpunkte |
| TCP-Server | Auf einem lokalen Port lauschen und Verbindungen annehmen | Plattform- oder Gerätedienst simulieren |
| Lokales Binden | Quelladresse oder NIC wählen | Multi-NIC-Hosts, Prüfungen der Quell-IP |

Sowohl IPv4 als auch IPv6 werden unterstützt. Der Server-Modus hält mehrere Client-Verbindungen, jede mit eigener Sende- und Empfangsansicht.

## Sticky Packets beheben: vier Decoder

TCP bewahrt keine Nachrichtengrenzen. Der Decoder entscheidet, wann eine Nachricht vollständig ist. NetAssistant bietet Roh-, Zeilen-, Längenpräfix- und JSON-Decoder für benutzerdefinierte Binärprotokolle, Textprotokolle, TLV und JSON über TCP.

Der falsche Decoder ist die häufigste Ursache dafür, dass Nachrichten zusammengeklebt wirken. Decoder beeinflussen nur Anzeige und Aufteilung; sie ändern nicht die gesendeten Bytes. Grenzregeln, Abwägungen und Fehlerbehebung finden Sie unter [TCP-Sticky-Packets](/de/tcp-sticky-packet).

![TCP-Decoder-Einstellungen](../../assets/screenshots/en/screenshot_tcp_decoder.png)

## Senden und automatische Antworten

- **Text-/Hex-Modus**: Text wird als UTF-8 gesendet; Hex sendet rohe Bytes, was für Frames mit `0x00` oder nicht druckbaren Daten wichtig ist
- **Zeilenende**: erben, keines, LF oder CRLF, sodass Sie Zeilenumbrüche nicht von Hand anhängen müssen
- **Periodisches Senden**: in festem Intervall wiederholen, für Heartbeats oder simulierte Gerätemeldungen
- **Antwortregeln**: eingehende Nachrichten nach Bytes, JSON, Regex oder Prüfsumme abgleichen und automatisch antworten, um einen Server nachzubilden
- **Dateiquelle**: eine Payload aus einer lokalen Datei mit UTF-8-/GBK-/ANSI-Dekodierung laden, bis zu 1 MiB

![Automatische Antwortregel](../../assets/screenshots/en/screenshot_reply_rule.png)

## Schnellstart

1. Legen Sie eine Verbindung an und wählen Sie TCP-Client oder -Server
2. Geben Sie Zieladresse und Port oder den lokalen Listening-Port ein
3. Wählen Sie nach dem Verbinden den Decoder passend zu Ihrem Protokoll
4. Geben Sie eine Payload ein und wählen Sie den Text- oder Hex-Modus
5. Fügen Sie eine Antwortregel für automatische Antworten hinzu oder aktivieren Sie das periodische Senden
6. Verwenden Sie die Suche, um eine Nachricht zu finden, oder exportieren Sie das Log als TXT / JSON / CSV

## Wann Lasttests sinnvoll sind

Sobald die Funktionsprüfungen bestehen, messen Sie mit den integrierten [TCP/UDP-Lasttests](/de/tcp-stress-test) QPS und p99-Latenz, statt JMeter oder wrk zu installieren.

## FAQ

### Welche Probleme löst ein TCP-Debug-Tool?

Erreichbarkeit, korrektes Nachrichten-Framing und schnelle Antwortvalidierung – der Kern der meisten TCP-Integrationsarbeiten.

### Warum kommen empfangene Daten zusammengeklebt an?

TCP ist ein Byte-Stream ohne Nachrichtengrenzen. Definieren Sie Grenzen über Zeilenumbrüche, Längenpräfixe oder JSON und wählen Sie den passenden Decoder.

### Kann es sowohl als Client als auch als Server agieren?

Ja, beide Modi werden unterstützt, und der Server-Modus kann mehrere Client-Verbindungen verwalten.

### Wird IPv6 unterstützt?

Ja, sowohl Client- als auch Server-Modus funktionieren mit IPv4 und IPv6.

### Werden serielle Schnittstellen oder Unix-Sockets unterstützt?

Nein. NetAssistant behandelt ausschließlich TCP/UDP/MQTT-Netzwerkverbindungen und ist kein Tool für serielle Schnittstellen.

## Verwandte Seiten

- [TCP-Sticky-Packets](/de/tcp-sticky-packet)
- [TCP/UDP-Lasttests](/de/tcp-stress-test)
- [Socket-Debug-Tool](/de/socket-debug-tool)
- [UDP-Debug-Tool](/de/udp-debug-tool)
- [Windows-Netzwerk-Debugging-Tool](/de/windows-network-debug-tool)
- [Alle Funktionen](/de/features)
