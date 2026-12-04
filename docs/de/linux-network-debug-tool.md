---
title: "Linux-Netzwerk-Debugging-Tool – TCP/UDP"
description: "Kostenloses, quelloffenes Linux-Netzwerk-Debugging-Tool: deb, AppImage und tar.gz für x86_64 und ARM64, TCP/UDP-Client und -Server, Decoder und TCP/UDP-Lasttests."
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
            "operatingSystem": "Linux x86_64, Linux ARM64",
            "description": "Kostenloses, quelloffenes Linux-Netzwerk-Debugging-Tool mit deb-, AppImage- und tar.gz-Paketen für x86_64 und ARM64, TCP/UDP-Client und -Server, Decodern und TCP/UDP-Lasttests.",
            "url": "https://netassistant.trydo.top/de/linux-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Wie installiere ich NetAssistant unter Linux?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Unter Debian oder Ubuntu laden Sie das deb-Paket herunter und führen sudo apt install ./netassistant-linux-x86_64.deb aus. Andere Distributionen können das AppImage oder tar.gz-Paket verwenden. Siehe die Download-Seite."
                }
              },
              {
                "@type": "Question",
                "name": "Wie behebe ich den AppImage-FUSE-Fehler?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Installieren Sie libfuse2 mit sudo apt install libfuse2 und führen Sie das AppImage anschließend erneut aus."
                }
              },
              {
                "@type": "Question",
                "name": "Was tun, wenn libgtk-3.so.0 fehlt?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Installieren Sie GTK3 mit sudo apt install libgtk-3-0. Die reine Binärdatei und das tar.gz-Paket benötigen sie."
                }
              },
              {
                "@type": "Question",
                "name": "Unterstützt der Linux-Build ARM64 und Raspberry Pi?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja. aarch64-deb-, AppImage- und tar.gz-Pakete sind verfügbar."
                }
              },
              {
                "@type": "Question",
                "name": "Hat NetAssistant eine CLI?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Nein, es ist eine grafische Anwendung. Für Skripttests verwenden Sie nc, socat oder iperf; NetAssistant ist für GUI-Debugging, Sticky-Packet-Decodierung und Live-Metriken gedacht."
                }
              }
            ]
          }
        ]
      }
---

# Linux-Netzwerk-Debugging-Tool: TCP/UDP-Debugging und Lasttests

Linux hat viele Netzwerkwerkzeuge, aber die meisten sind Kommandozeilenprogramme wie `nc`, `socat` und `tcpdump`: flexibel, aber ohne klare Sicht auf den Paketaustausch, mit manueller Behandlung von TCP-Sticky-Packets und ohne integrierte Lasttests.

NetAssistant ist ein grafisches Linux-Netzwerk-Debugging-Tool, kostenlos und quelloffen, verfügbar als **deb, AppImage und tar.gz** für x86_64 und ARM64 (einschließlich Raspberry Pi). TCP/UDP-Client und -Server, vier Sticky-Packet-Decoder, MQTT-3.1.1-/5.0-Debugging und Hochlast-Lasttests (nur TCP/UDP) leben in einer App.

> [Download für Linux](/de/download) · [Alle Funktionen](/de/features) · [Erste Schritte](/de/guide/)

![NetAssistant-Server-Oberfläche](../../assets/screenshots/en/screenshot_server.png)

## Warum Linux-Nutzer NetAssistant wählen

- **Grafisches Sende-/Empfangs-Debugging**: Paketaustausch chat-artig sehen, statt `nc`-Argumente zusammenzubauen
- **Empfangsseitige Decoder**: Roh-, zeilengetrennte, Längenpräfix- und JSON-Decoder teilen Nachrichten anhand der Protokollgrenze auf
- **Integrierte Lasttests**: QPS und p50/p95/p99-Latenz, ohne einen separaten Lastgenerator bereitzustellen
- **Plattformübergreifend konsistent**: derselbe Workflow unter Windows, macOS und Linux, mit gespeicherten Konfigurationen
- **ARM64-Unterstützung**: native aarch64-Builds für Raspberry Pi 5, ARM-Server und ähnliche Geräte

## Installation unter Linux

### Empfohlen: deb-Paket (Debian / Ubuntu und Derivate)

1. Laden Sie `netassistant-linux-x86_64.deb` von der [Download-Seite](/de/download) herunter
2. Installieren Sie es und lassen Sie apt die Abhängigkeiten auflösen:

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

3. Starten Sie es aus dem Anwendungsmenü oder führen Sie `netassistant` im Terminal aus

### AppImage (portabel, für Fedora / Arch und andere)

```bash
chmod +x netassistant-linux-x86_64.AppImage
./netassistant-linux-x86_64.AppImage
```

Wenn beim ersten Start ein FUSE-Fehler gemeldet wird:

```bash
sudo apt install libfuse2
```

### tar.gz (leichtgewichtig)

```bash
tar -xzf netassistant-linux-x86_64.tar.gz
chmod +x netassistant
./netassistant
```

Die reine Binärdatei benötigt GTK3. Wenn `libgtk-3.so.0` als fehlend gemeldet wird:

```bash
sudo apt install libgtk-3-0
```

### ARM64 / Raspberry Pi

Ersetzen Sie `x86_64` im Dateinamen durch `aarch64`, zum Beispiel `netassistant-linux-aarch64.deb`, `netassistant-linux-aarch64.AppImage` oder `netassistant-linux-aarch64.tar.gz`. Der ARM64-Build ist ein automatisiertes Artefakt, das nicht vollständig auf physischen Geräten getestet wurde.

## Kernfunktionen

### TCP/UDP-Client und -Server

Legen Sie TCP-Client-, TCP-Server-, UDP-Client- und UDP-Server-Verbindungen mit IPv4/IPv6, Multi-Tab-Debugging und Binden lokaler Adresse/Ports an.

### TCP-Sticky-Packets und vier Decoder

TCP-Sticky-Packets gehören zu den häufigsten Problemen beim Debuggen von Linux-Servern. NetAssistant bietet empfangsseitig Roh-, zeilengetrennte, Längenpräfix- und JSON-Decoder.

![TCP-Decoder-Einstellungen](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### Integrierte Lasttests

Bewerten Sie Parallelität, Latenzverteilung und Stabilität: Ping-Pong- und Durchsatzmodus, Live-QPS, p50/p95/p99, Fehleraufschlüsselung und CSV-Export. Siehe die [Lasttest-Anleitung](/de/guide/stress).

### MQTT-Debugging

Ein MQTT-3.1.1-/5.0-Client mit Abonnementverwaltung, QoS 0/1/2, retain, Last-Will-Nachrichten und automatischer Antwort.

### Integrierte Toolbox

Konvertieren-, Prüfsummen-, Hash-, Zeit-, JSON-, Kodierungs- und Zufallswerkzeuge in einem dauerhaften Tab, darunter Hex-/Text-Konvertierung, CRC16/CRC32, MD5/SHA, Zeitstempel-Konvertierung, Base64-/URL-Kodierung und UUID-/SM2-/SM4-Schlüsselerzeugung.

## NetAssistant vs. Kommandozeilenwerkzeuge

| Dimension | NetAssistant | nc / socat | Wireshark / tshark |
| ---- | ---- | ---- | ---- |
| Form | Grafische App | Kommandozeile | Paketmitschnitt und -analyse |
| Paketaustausch-Ansicht | Chat-artiges Log mit Suche, Favoriten und Export | Manuelle Ausgabeverarbeitung | Pro-Paket-Ansicht |
| TCP-Sticky-Packet-Decoder | Roh / Zeile / Längenpräfix / JSON | Eigenes Parsing nötig | Teilweise Stream-Reassembly |
| Integrierte Lasttests | QPS + p50/p95/p99 | Nein | Nein |
| Skripting | Nein | Stark | Stark (tshark) |
| Am besten für | GUI-Debugging und Protokollvalidierung | Skripte, Pipes und Server | Mitschnittbasierte Fehlerbehebung |

`nc` und `socat` eignen sich besser für Skripting und Headless-Umgebungen; Wireshark eignet sich besser für den Paketmitschnitt. NetAssistant füllt die Lücke für **grafisches Senden/Empfangen, Sticky-Packet-Decodierung und Live-Lastmetriken**.

## Typische Anwendungsfälle

- **Embedded Linux / Raspberry Pi**: TCP/UDP direkt auf dem Gerät debuggen und Sensor- oder Steuerbefehle prüfen
- **Server-Debugging**: als Client oder Server agieren, um Protokollformate und Fehlerbehandlung zu validieren
- **IoT-Geräteerkennung**: einen UDP-Broadcast-Erkennungsbefehl senden und Antworten unerwarteter Adressen hervorheben
- **Lehre und Labore**: Netzwerkprogrammier-Labore auf einem Linux-Desktop ohne Windows-VM durchführen

## Systemanforderungen

| Element | Anforderung |
| ---- | ---- |
| Betriebssystem | Ubuntu 22.04 oder höher, oder eine andere gängige Distribution |
| Architektur | x86_64 oder ARM64 (aarch64) |
| Grafik | GTK3 erforderlich; eine Vulkan-kompatible GPU wird empfohlen |
| Installation | deb, AppImage oder tar.gz |
| Lizenz | Apache-2.0, kostenlos nutzbar |

## FAQ

### Wie installiere ich NetAssistant unter Linux?

Unter Debian oder Ubuntu laden Sie das deb-Paket herunter und führen `sudo apt install ./netassistant-linux-x86_64.deb` aus. Andere Distributionen können das AppImage- oder tar.gz-Paket verwenden. Siehe die [Download-Seite](/de/download).

### Wie behebe ich den AppImage-FUSE-Fehler?

Installieren Sie `libfuse2` mit `sudo apt install libfuse2` und führen Sie das AppImage anschließend erneut aus.

### Was tun, wenn libgtk-3.so.0 fehlt?

Installieren Sie GTK3 mit `sudo apt install libgtk-3-0`. Die reine Binärdatei und das tar.gz-Paket benötigen sie.

### Unterstützt der Linux-Build ARM64 und Raspberry Pi?

Ja. aarch64-deb-, AppImage- und tar.gz-Pakete sind verfügbar.

### Hat NetAssistant eine CLI?

Nein, es ist eine grafische Anwendung. Für Skripttests verwenden Sie `nc`, `socat` oder `iperf`; NetAssistant ist für GUI-Debugging, Sticky-Packet-Decodierung und Live-Metriken gedacht.

## Verwandte Seiten

- [Windows-Netzwerk-Debugging-Tool](/de/windows-network-debug-tool)
- [Mac-Netzwerk-Debugging-Tool](/de/mac-network-debug-tool)
- [TCP/UDP-Debugging-Anleitung](/de/guide/tcp-udp)
- [NetAssistant herunterladen](/de/download)
