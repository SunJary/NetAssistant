---
title: "Mac-Netzwerk-Debugging-Tool – TCP/UDP und MQTT"
description: "macOS-TCP/UDP-Debugging-Tool für Apple Silicon und Intel: Client- und Server-Modus, Sticky-Packet-Decoder, MQTT und TCP/UDP-Lasttests. Kostenlos und quelloffen."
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
            "operatingSystem": "macOS 10.15+, Apple Silicon, Intel",
            "description": "Nativer macOS-Netzwerk-Debugger für Apple Silicon und Intel mit TCP/UDP-Client und -Server, Sticky-Packet-Decodern, MQTT und TCP/UDP-Lasttests.",
            "url": "https://netassistant.trydo.top/de/mac-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Gibt es eine Mac-Version von NetAssist?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "NetAssist ist nur für Windows verfügbar. NetAssistant ist ein nativer macOS-Netzwerk-Debugger, der es beim TCP/UDP-Debugging ersetzen kann."
                }
              },
              {
                "@type": "Question",
                "name": "Unterstützt NetAssistant Apple Silicon?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja. Das universelle DMG läuft auf Apple-Silicon- und Intel-Macs mit macOS 10.15 oder höher."
                }
              },
              {
                "@type": "Question",
                "name": "Wie öffne ich eine App, die macOS nicht überprüfen kann?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Klicken Sie mit der rechten Maustaste auf NetAssistant und wählen Sie Öffnen, oder erlauben Sie es unter Systemeinstellungen > Datenschutz & Sicherheit. Das ist bei einer nicht notarisierten App normal."
                }
              },
              {
                "@type": "Question",
                "name": "Worin unterscheidet sich NetAssistant von Packet Sender?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Packet Sender deckt mehr Protokolle ab, darunter SSL/DTLS, HTTP und CLI-Automatisierung. NetAssistant konzentriert sich auf TCP/UDP-Debugging mit Sticky-Packet-Decodern und Lasttests. Siehe den Vergleich oder die NetAssist-Alternativanleitung."
                }
              },
              {
                "@type": "Question",
                "name": "Wird MQTT unterstützt?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja, MQTT 3.1.1 / 5.0 mit TLS, Abonnements, QoS 0/1/2, retain und Last-Will-Nachrichten. MQTT over WebSocket wird über ws:// und wss:// unterstützt; erweiterte 5.0-Funktionen werden nicht bereitgestellt."
                }
              }
            ]
          }
        ]
      }
---

# Mac-Netzwerk-Debugging-Tool: TCP/UDP-Debugging unter macOS

Entwickler, die von Windows auf Mac wechseln, stoßen oft auf dasselbe Problem: **NetAssist ist nur für Windows verfügbar**, und es gibt nicht viele Mac-Tools, die TCP/UDP-Client, Server, Sticky-Packet-Behandlung und Lasttests an einem Ort vereinen.

NetAssistant ist ein nativer macOS-Netzwerk-Debugger für Apple Silicon und Intel. Er ist kostenlos und quelloffen und bringt TCP/UDP-Client und -Server, vier TCP-Decoder, MQTT-3.1.1-/5.0-Debugging, Hex-Senden/-Empfangen und Hochlast-Lasttests (nur TCP/UDP) in eine App.

> [Download für macOS](/de/download) · [Alle Funktionen](/de/features) · [Erste Schritte](/de/guide/)

![NetAssistant-Client-Oberfläche unter macOS](../../assets/screenshots/en/screenshot_client.png)

## Warum Mac-Nutzer NetAssistant wählen

- **NetAssist hat keine Mac-Version**: mit einem vertrauten Debugging-Workflow unter macOS weiterarbeiten
- **Nativer Build**: Rust + GPUI, kein Electron-Wrapper, mit schnellem Start und geringem Speicherbedarf
- **Apple-Silicon-Unterstützung**: ein universelles DMG läuft auf M1/M2/M3 und Intel-Macs
- **Vollständiger Funktionsumfang**: TCP/UDP-Client und -Server, Decoder, MQTT, Toolbox und TCP/UDP-Lasttests
- **Konsistentes Erlebnis**: Dark Mode folgt dem System, Multi-Tab-Verbindungen und gespeicherte Konfigurationen

## Installation unter macOS

### Empfohlen: universelles DMG

1. Laden Sie `netassistant-macos-universal.dmg` von der [Download-Seite](/de/download) herunter
2. Öffnen Sie das DMG und ziehen Sie NetAssistant in den Ordner „Programme“
3. Wenn macOS meldet, der Entwickler könne nicht überprüft werden, klicken Sie mit der rechten Maustaste auf NetAssistant und wählen Sie Öffnen, oder erlauben Sie es unter Systemeinstellungen > Datenschutz & Sicherheit

Dies ist die normale Aufforderung bei einer nicht notarisierten App. Sie bedeutet nicht, dass die App beschädigt ist, und Sie müssen Gatekeeper nicht deaktivieren.

### Alternative: ZIP

Laden Sie `netassistant-macos-universal.zip` herunter und entpacken Sie es. Die Ausführungsrechte bleiben erhalten.

## Kernfunktionen

### TCP/UDP-Client und -Server

Legen Sie unter macOS TCP-Client-, TCP-Server-, UDP-Client- und UDP-Server-Verbindungen an, mit IPv4/IPv6, Multi-Tab-Debugging und Binden lokaler Adresse/Ports.

### TCP-Sticky-Packets und vier Decoder

Der Empfänger unterstützt Roh-, zeilengetrennte, Längenpräfix- und JSON-Decoder und teilt Nachrichten anhand der Protokollgrenze auf. Senden und Empfangen unterstützen den Text- und Hex-Modus.

![TCP-Decoder-Einstellungen](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### Integrierte Lasttests

Testen Sie Ihren eigenen Server, ohne ein weiteres Tool zu installieren: Live-QPS, p50/p95/p99-Latenz, Fehleraufschlüsselung und CSV-Export. Siehe die [Lasttest-Anleitung](/de/guide/stress).

### MQTT-Debugging

Ein MQTT-3.1.1-/5.0-Client mit Abonnementverwaltung, QoS 0/1/2, retain, Last-Will-Nachrichten und automatischer Antwort.

![MQTT-Client](../../assets/screenshots/en/screenshot_mqtt_client.png)

### Integrierte Toolbox

Konvertieren-, Prüfsummen-, Hash-, Zeit-, JSON-, Kodierungs- und Zufallswerkzeuge in einem dauerhaften Tab, sodass Sie beim Debuggen nicht zwischen Browser und Editor wechseln müssen.

## NetAssistant vs. andere Mac-Tools

| Dimension | NetAssistant | Packet Sender | Wireshark |
| ---- | ---- | ---- | ---- |
| Fokus | TCP/UDP-Sende-/Empfangs-Debugging | Multi-Protokoll-Senden/-Empfangen | Paketmitschnitt und -analyse |
| Client/Server | TCP und UDP | Ja | Nicht für interaktives Senden/Empfangen |
| Empfangsseitige Decoder | Roh / Zeile / Längenpräfix / JSON | Nein | Teilweise Stream-Reassembly |
| Integrierte Lasttests | QPS + Latenz-Perzentile | Grundlegend | Nein |
| Skripting/CLI | Nein | Ja | tshark |
| Lizenz | Apache-2.0 | Open Source | GPL |

Packet Sender deckt mehr Protokolle ab, darunter SSL/DTLS, HTTP und CLI-Automatisierung. Wireshark ist das Werkzeug für den Paketmitschnitt. NetAssistant ist für **schnelles TCP/UDP-Senden/-Empfangen, Sticky-Packet-Behandlung und Lasttests auf einem Mac** gebaut.

## Typische Anwendungsfälle

- **Embedded und IoT**: UDP-Broadcast-Erkennung, Hex-Senden/-Empfangen und Hervorhebung von Antworten unerwarteter Adressen
- **Backend-Verifikation**: als TCP/UDP-Client oder -Server agieren, um die Kommunikationslogik zu validieren
- **Lernen und Lehre**: TCP/UDP-Labore auf einem Mac ohne Windows-VM durchführen
- **Plattformübergreifende Arbeit**: denselben Workflow unter Windows, Linux und macOS beibehalten

## Systemanforderungen

| Element | Anforderung |
| ---- | ---- |
| Betriebssystem | macOS 10.15 oder höher |
| Architektur | Apple Silicon und Intel (universell) |
| Installation | Universelles DMG oder ZIP |
| Lizenz | Apache-2.0, kostenlos nutzbar |

## FAQ

### Gibt es eine Mac-Version von NetAssist?

NetAssist ist nur für Windows verfügbar. NetAssistant ist ein nativer macOS-Netzwerk-Debugger, der es beim TCP/UDP-Debugging ersetzen kann.

### Unterstützt NetAssistant Apple Silicon?

Ja. Das universelle DMG läuft auf Apple-Silicon- und Intel-Macs mit macOS 10.15 oder höher.

### Wie öffne ich eine App, die macOS nicht überprüfen kann?

Klicken Sie mit der rechten Maustaste auf NetAssistant und wählen Sie Öffnen, oder erlauben Sie es unter Systemeinstellungen > Datenschutz & Sicherheit. Das ist bei einer nicht notarisierten App normal.

### Worin unterscheidet sich NetAssistant von Packet Sender?

Packet Sender deckt mehr Protokolle ab, darunter SSL/DTLS, HTTP und CLI-Automatisierung. NetAssistant konzentriert sich auf TCP/UDP-Debugging mit Sticky-Packet-Decodern und Lasttests. Siehe den [Vergleich](/de/comparison) oder die [NetAssist-Alternativanleitung](/de/compare/netassist).

### Wird MQTT unterstützt?

Ja, MQTT 3.1.1 / 5.0 mit TLS, Abonnements, QoS 0/1/2, retain und Last-Will-Nachrichten. MQTT over WebSocket wird über ws:// und wss:// unterstützt; erweiterte 5.0-Funktionen werden nicht bereitgestellt.

## Verwandte Seiten

- [Windows-Netzwerk-Debugging-Tool](/de/windows-network-debug-tool)
- [Linux-Netzwerk-Debugging-Tool](/de/linux-network-debug-tool)
- [TCP/UDP-Debugging-Anleitung](/de/guide/tcp-udp)
- [NetAssistant herunterladen](/de/download)
