---
title: "Windows-Netzwerk-Debugging-Tool – TCP/UDP"
description: "Kostenloses, quelloffenes Windows-Netzwerk-Debugging-Tool mit TCP/UDP-Client und -Server, Sticky-Packet-Decodern, MQTT-3.1.1-/5.0-Debugging und integrierten TCP/UDP-Lasttests."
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
            "operatingSystem": "Windows 10, Windows 11",
            "description": "Kostenloses, quelloffenes Windows-Netzwerk-Debugging-Tool mit TCP/UDP-Client und -Server, TCP-Sticky-Packet-Decodern, MQTT-Debugging und TCP/UDP-Lasttests.",
            "url": "https://netassistant.trydo.top/de/windows-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Wie installiere ich NetAssistant unter Windows?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Führen Sie winget install SunJary.NetAssistant in PowerShell oder Terminal aus, oder laden Sie den Installer bzw. das portable ZIP von der Download-Seite herunter."
                }
              },
              {
                "@type": "Question",
                "name": "Unterstützt NetAssistant Windows 7?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Nein. NetAssistant erfordert Windows 10 Version 1709 (Build 16299) oder höher und unterstützt Windows Server 2016 und älter nicht."
                }
              },
              {
                "@type": "Question",
                "name": "Gibt es einen Windows-ARM64-Build?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja. Laden Sie netassistant-windows-aarch64.zip für ARM64-Geräte herunter."
                }
              },
              {
                "@type": "Question",
                "name": "Worin unterscheidet sich NetAssistant von NetAssist?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "NetAssist ist nur für Windows verfügbar und quellgeschlossen. NetAssistant ist kostenlos, quelloffen und plattformübergreifend, mit vier TCP-Decodern und integrierten Lasttests. Details finden Sie im Vergleich."
                }
              },
              {
                "@type": "Question",
                "name": "Ist es kostenlos?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja. NetAssistant ist unter der Apache-2.0-Lizenz veröffentlicht, und alle Funktionen sind kostenlos."
                }
              },
              {
                "@type": "Question",
                "name": "Wird IPv6 unterstützt?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja. Verbindungen akzeptieren IPv4- oder IPv6-Adressen wie ::1 oder fe80::xxxx sowohl im Client- als auch im Server-Modus."
                }
              }
            ]
          }
        ]
      }
---

# Windows-Netzwerk-Debugging-Tool: TCP/UDP-Debugging, Lasttests und MQTT

Wenn Sie unter Windows TCP/UDP debuggen, haben Sie wahrscheinlich schon **NetAssist** (网络调试助手) verwendet: klein und direkt, aber nur Windows, quellgeschlossen, mit begrenzter Hilfe bei TCP-Sticky-Packets und ohne integrierte Lasttests.

NetAssistant ist ein kostenloses, quelloffenes Windows-Netzwerk-Debugging-Tool für Windows 10/11. Es vereint einen TCP/UDP-Client und -Server, vier TCP-Decoder, MQTT-3.1.1-/5.0-Debugging, Hex-Senden/-Empfangen, Nachrichtenverwaltung und Hochlast-Lasttests (nur TCP/UDP) in einer nativen Desktop-App.

> [Download für Windows](/de/download) · [Alle Funktionen](/de/features) · [Erste Schritte](/de/guide/)

![NetAssistant-Client-Oberfläche](../../assets/screenshots/en/screenshot_client.png)

## Warum Windows-Nutzer NetAssistant wählen

- **Kostenlos und quelloffen**: Apache-2.0-lizenziert, alle Funktionen verfügbar, Quellcode auf GitHub
- **Sticky-Packet-Decoder**: Roh-, zeilengetrennte, Längenpräfix- und JSON-TCP-Decoder
- **Integrierte Lasttests**: QPS plus p50/p95/p99-Latenz, ohne ein weiteres Tool zu installieren
- **Mehrere Protokolle in einer App**: TCP/UDP-Client und -Server, MQTT-3.1.1-/5.0-Client, IPv4/IPv6-Dual-Stack
- **Native Performance**: Rust + Tokio, schneller Start, geringer Speicherbedarf und eine GPUI-gerenderte Oberfläche

## Installation unter Windows

### Option 1: winget (empfohlen)

```bash
winget install SunJary.NetAssistant
```

Später aktualisieren mit:

```bash
winget upgrade SunJary.NetAssistant
```

### Option 2: Installer

Laden Sie `netassistant-windows-x86_64-setup.exe` von der [Download-Seite](/de/download) herunter und folgen Sie dem Assistenten. Er erstellt automatisch Startmenü- und Desktop-Verknüpfungen.

### Option 3: portables ZIP

Laden Sie `netassistant-windows-x86_64.zip` herunter, entpacken Sie es und starten Sie `netassistant.exe`.

### ARM64-Geräte

Für Surface Pro X, Snapdragon-Laptops und andere ARM64-Geräte laden Sie `netassistant-windows-aarch64.zip` herunter. winget und der Installer liefern derzeit nur x64-Builds; der ARM64-Build ist ein automatisiertes Artefakt, das nicht vollständig auf physischen Geräten getestet wurde.

## Kernfunktionen

### TCP/UDP-Client und -Server

Legen Sie TCP-Client-, TCP-Server-, UDP-Client- und UDP-Server-Verbindungen in einer Oberfläche an, mit Multi-Tab-Debugging, gespeicherten Konfigurationen und Binden lokaler Adresse/Ports.

### TCP-Sticky-Packets und vier Decoder

TCP ist ein Byte-Stream, daher sind Sticky- und Split-Packets unvermeidlich. NetAssistant bietet Roh-, zeilengetrennte, Längenpräfix- und JSON-Decoder, damit der Empfänger Nachrichten anhand der Protokollgrenze aufteilen kann, statt Bytes von Hand zu zählen.

![TCP-Decoder-Einstellungen](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### Integrierte Lasttests

Führen Sie Hochlast-TCP/UDP-Tests im Ping-Pong- oder Durchsatzmodus aus. Sehen Sie QPS, Erfolgsrate, aktive Verbindungen, p50/p95/p99-Latenz und Fehleraufschlüsselung in Echtzeit und exportieren Sie einen CSV-Bericht. Siehe die [Lasttest-Anleitung](/de/guide/stress).

### MQTT-3.1.1-/5.0-Debugging

Legen Sie eine MQTT-Verbindung mit Broker-Adresse, Client-ID, Zugangsdaten, Keep-Alive und Last-Will-Einstellungen an. Fügen Sie Abonnements zur Laufzeit hinzu oder entfernen Sie sie und veröffentlichen Sie mit Topic, QoS und retain.

### Integrierte Toolbox

Konvertieren-, Prüfsummen-, Hash-, Zeit-, JSON-, Kodierungs- und Zufallswerkzeuge in einem dauerhaften Tab: Hex-/Text-Konvertierung, CRC16/CRC32, MD5/SHA, Zeitstempel-Konvertierung, Base64-/URL-Kodierung und UUID-/SM2-/SM4-Schlüsselerzeugung.

## NetAssistant vs. NetAssist

| Dimension | NetAssistant | NetAssist |
| ---- | ---- | ---- |
| Plattform | Windows / macOS / Linux (x64 + ARM64) | Nur Windows |
| Open Source | Apache-2.0 | Quellgeschlossen |
| TCP-Sticky-Packet-Decoder | Roh / Zeile / Längenpräfix / JSON | Eingeschränkt |
| Integrierte Lasttests | QPS + p50/p95/p99 | Nein |
| IPv6 | Volle Unterstützung | Teilweise |
| Nachrichtenexport | TXT / JSON / CSV | Eingeschränkt |
| Automatische Antwort / periodisches Senden | Ja | Ja |

Siehe den vollständigen [Tool-Vergleich](/de/comparison) oder die [NetAssist-Alternativanleitung](/de/compare/netassist).

## Typische Anwendungsfälle

- **Embedded- und Hardware-Debugging**: ein Gerät oder einen Server simulieren, um Protokollformate und Fehlerbehandlung zu prüfen
- **Industrie und IoT**: UDP-Broadcast-Erkennung, Hex-Senden/-Empfangen und Hervorhebung von Antworten unerwarteter Adressen
- **Backend-Verifikation**: als TCP/UDP-Client oder -Server agieren, um die Kommunikationslogik zu validieren
- **Lehre und Labore**: kostenlos, einfach zu installieren und für Netzwerkprogrammierkurse geeignet

## Systemanforderungen

| Element | Anforderung |
| ---- | ---- |
| Betriebssystem | Windows 10 Version 1709 (Build 16299) oder höher, einschließlich Windows 11; Windows Server 2016 und älter werden nicht unterstützt |
| Architektur | x64 oder ARM64 |
| Installation | winget, Installer oder portables ZIP |
| Lizenz | Apache-2.0, kostenlos nutzbar |

## FAQ

### Wie installiere ich NetAssistant unter Windows?

Führen Sie `winget install SunJary.NetAssistant` in PowerShell oder Terminal aus, oder laden Sie den Installer bzw. das portable ZIP von der [Download-Seite](/de/download) herunter.

### Unterstützt NetAssistant Windows 7?

Nein. NetAssistant erfordert Windows 10 Version 1709 (Build 16299) oder höher und unterstützt Windows Server 2016 und älter nicht.

### Gibt es einen Windows-ARM64-Build?

Ja. Laden Sie `netassistant-windows-aarch64.zip` für ARM64-Geräte herunter.

### Worin unterscheidet sich NetAssistant von NetAssist?

NetAssist ist nur für Windows verfügbar und quellgeschlossen. NetAssistant ist kostenlos, quelloffen und plattformübergreifend, mit vier TCP-Decodern und integrierten Lasttests. Details finden Sie im [Vergleich](/de/comparison).

### Ist es kostenlos?

Ja. NetAssistant ist unter der Apache-2.0-Lizenz veröffentlicht, und alle Funktionen sind kostenlos.

### Wird IPv6 unterstützt?

Ja. Verbindungen akzeptieren IPv4- oder IPv6-Adressen wie `::1` oder `fe80::xxxx` sowohl im Client- als auch im Server-Modus.

## Verwandte Seiten

- [Mac-Netzwerk-Debugging-Tool](/de/mac-network-debug-tool)
- [Linux-Netzwerk-Debugging-Tool](/de/linux-network-debug-tool)
- [TCP/UDP-Debugging-Anleitung](/de/guide/tcp-udp)
- [NetAssistant herunterladen](/de/download)
