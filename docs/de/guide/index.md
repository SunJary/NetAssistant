---
title: "Erste Schritte – Installation und erstes Paket"
description: "Installieren Sie NetAssistant unter Windows (winget), Linux (AppImage) oder macOS und führen Sie in drei Schritten Ihre erste TCP/UDP-Sitzung aus, mit x64- und ARM64-Builds."
---

# Erste Schritte

## Systemanforderungen

- **Windows**: Windows 10 Version 1709 (Build 16299) oder höher, einschließlich Windows 11; Windows Server 2019 und höher werden unterstützt, Windows Server 2016 und älter nicht, auf x64 oder ARM64
- **Linux**: GTK3-Bibliothek erforderlich (z. B. Ubuntu 22.04 oder höher), auf x86_64 oder ARM64
- **macOS**: 10.15 oder höher

## Installation

### Windows

**Empfohlen: Installation mit winget**

```bash
winget install SunJary.NetAssistant
```

Zum späteren Aktualisieren einfach ausführen:

```bash
winget upgrade SunJary.NetAssistant
```

**Alternative**: Laden Sie die neueste Version von der Seite [GitHub Release](https://github.com/sunjary/netassistant/releases) herunter. Auf ARM64-Geräten (Surface Pro X, Snapdragon-Laptops usw.) stehen weder winget noch der Installer zur Verfügung – laden Sie stattdessen `netassistant-windows-aarch64.zip` herunter.

### Linux

1. Laden Sie das neueste deb-Paket von der Seite [GitHub Release](https://github.com/sunjary/netassistant/releases) herunter (empfohlen für Debian/Ubuntu und Derivate, Ubuntu 22.04 und höher)
2. Installieren (Abhängigkeiten werden automatisch aufgelöst):

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

3. Starten Sie die Anwendung aus dem Anwendungsmenü oder führen Sie `netassistant` im Terminal aus

Unter anderen Distributionen verwenden Sie das AppImage (portabel, beim ersten Start ist `sudo apt install libfuse2` erforderlich) oder entpacken Sie das tar.gz und starten Sie die Binärdatei direkt.

Auf ARM64-Geräten (Raspberry Pi 5, ARM-Server usw.) ersetzen Sie `x86_64` im obigen Dateinamen durch `aarch64`.

### macOS

1. Laden Sie das neueste macOS-Archiv von der Seite [GitHub Release](https://github.com/sunjary/netassistant/releases) herunter
2. Entpacken Sie das Archiv und ziehen Sie NetAssistant in den Ordner „Programme“
3. Klicken Sie mit der rechten Maustaste auf die App und wählen Sie „Öffnen“, um sie auszuführen (beim ersten Start erforderlich)

Weitere Details finden Sie auf der [Download-Seite](/de/download).

## Ihre erste Debugging-Sitzung: drei Schritte

1. **Verbindung anlegen**: Klicken Sie im linken Panel auf `[+ Neu]`, wählen Sie den Verbindungstyp (Client/Server) und das Protokoll (TCP/UDP) und füllen Sie Adresse und Port aus. Nach dem Anlegen können Sie auf der Verbindungsdetailseite den TCP-Decodertyp konfigurieren.
2. **Verbindung starten**: Klicken Sie bei einer Client-Verbindung auf `[Verbinden]`, bei einer Server-Verbindung auf `[Starten]`.
3. **Nachricht senden**: Wählen Sie über dem Eingabefeld unten den Sendemodus (Text oder Hex), geben Sie Ihren Inhalt ein und klicken Sie auf `[Senden]` oder drücken Sie Enter.

![Screenshot der neuen Verbindung](../../../assets/screenshots/en/screenshot_new_client.png)

Nächste Schritte:

- Treten beim TCP-Debugging Sticky-Packet-Probleme auf? → Lesen Sie [TCP/UDP-Debugging](/de/guide/tcp-udp) oder den ausführlicheren Leitfaden [TCP-Sticky-Packets](/de/tcp-sticky-packet)
- Müssen Sie Antworten der Gegenstelle simulieren, periodisch senden oder Lasttests ausführen? → Lesen Sie [Lasttests](/de/guide/stress)
