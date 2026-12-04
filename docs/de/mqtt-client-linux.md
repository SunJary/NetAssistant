---
title: "MQTT-Client für Linux – Installation per deb und AppImage"
description: "Installieren Sie den NetAssistant MQTT-Client für Linux mit deb, AppImage oder tar.gz auf Ubuntu 22.04+ x86_64 oder ARM64, mit Hinweisen zu Vulkan und TLS."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@type": "FAQPage",
        "mainEntity": [
          {
            "@type": "Question",
            "name": "Wie installiere ich einen MQTT-Client unter Linux?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Unter Debian/Ubuntu laden Sie das deb-Paket herunter und installieren es mit sudo apt install ./netassistant-linux-x86_64.deb; unter anderen Distributionen verwenden Sie AppImage oder tar.gz, setzen das Ausführungsrecht und starten es."
            }
          },
          {
            "@type": "Question",
            "name": "Was tun, wenn der Start einen Vulkan-Fehler meldet?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "NetAssistant benötigt eine Vulkan-kompatible GPU und einen Treiber. Unter Ubuntu können Sie mesa-vulkan-drivers installieren, und in einer virtuellen Maschine oder Remote-Umgebung stellen Sie sicher, dass 3D-Beschleunigung aktiviert ist; eine Umgebung ohne Vulkan kann die grafische Oberfläche nicht starten."
            }
          },
          {
            "@type": "Question",
            "name": "Werden ARM64-Geräte wie Raspberry Pi unterstützt?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ja, es werden linux-aarch64-deb-, AppImage- und tar.gz-Builds bereitgestellt. Dies sind automatische Build-Artefakte, die nicht vollständig auf echter Hardware getestet wurden; prüfen Sie sie auf dem Zielgerät, bevor Sie sie in der Produktion einsetzen."
            }
          },
          {
            "@type": "Question",
            "name": "Was tun, wenn das AppImage nicht startet?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Führen Sie zuerst chmod +x aus, um das Ausführungsrecht zu setzen; wenn es weiterhin fehlschlägt, prüfen Sie, ob FUSE fehlt, oder wechseln Sie zum tar.gz-Build und starten Sie die entpackte ausführbare Datei."
            }
          },
          {
            "@type": "Question",
            "name": "Unterstützt die Linux-Version MQTT over WebSocket?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ja. Wie die anderen Plattformen unterstützt die Linux-Version MQTT over WebSocket mit ws:// (8083) und wss:// (8084) neben mqtt:// (1883) und mqtts:// (8883); ws/wss verwenden einen WebSocket-Pfad, der standardmäßig /mqtt ist."
            }
          }
        ]
      }
---

# MQTT-Client für Linux: installieren, verbinden und debuggen

Ein MQTT-Debugging-Tool unter Linux ist meist entweder ein Kommandozeilenwerkzeug oder ein Electron-basierter grafischer Client. NetAssistant ist eine native App, gebaut mit Rust und GPUI, verfügbar als deb, AppImage oder tar.gz, und hält MQTT 3.1.1 / 5.0 und TCP/UDP-Debugging im selben Fenster.

## Warum es unter Linux wählen

- **Native App**: kein Electron-Wrapper, daher schneller Start und etwa 20 MB Speicherbedarf
- **Jedes Installationsformat**: Das deb löst Abhängigkeiten automatisch auf, das AppImage benötigt keine Installation, und das tar.gz eignet sich für minimale Umgebungen
- **x86_64 und ARM64**: deckt gängige Server, Entwicklerrechner und Raspberry Pi 5 ab
- **Vollständiges Protokoll-Set**: TCP/UDP-Client und -Server plus MQTT 3.1.1 / 5.0
- **Vollständiges TLS**: Systemstammzertifikate, benutzerdefinierte CA und übersprungene Prüfung, mit Unterstützung für gegenseitige Authentifizierung

## Systemanforderungen

| Element | Anforderung |
| ---- | ---- |
| Distribution | Ubuntu 22.04 und höher sowie Derivate; andere Distributionen sollten das AppImage verwenden |
| Architektur | x86_64 oder ARM64 (aarch64) |
| Grafik | Vulkan-kompatible GPU und Treiber |
| Netzwerk | Zugriff auf den Broker über Port 1883 (mqtt), 8883 (mqtts), 8083 (ws) oder 8084 (wss) |

NetAssistant benötigt Vulkan zum Rendern der Oberfläche. Unter Ubuntu können Sie `mesa-vulkan-drivers` installieren; in einer virtuellen Maschine, WSL oder Remote-Desktop-Umgebung stellen Sie sicher, dass 3D-Beschleunigung aktiviert ist, da die grafische Oberfläche sonst nicht startet.

## Installation

### Empfohlen: deb-Paket

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

Nach der Installation starten Sie es aus dem Anwendungsmenü oder führen `netassistant` im Terminal aus. Das deb löst Abhängigkeiten automatisch auf.

### AppImage (keine Installation)

```bash
chmod +x netassistant-linux-x86_64.AppImage
./netassistant-linux-x86_64.AppImage
```

Geeignet für Nicht-Debian-Distributionen wie Fedora und Arch. Wenn dem System FUSE fehlt, verwenden Sie stattdessen das tar.gz.

### tar.gz (minimale Umgebungen)

```bash
tar -xzf netassistant-linux-x86_64.tar.gz
chmod +x netassistant
./netassistant
```

### ARM64

Auf einem Raspberry Pi 5, einem ARM-Server oder ähnlicher Hardware laden Sie das `linux-aarch64`-deb, -AppImage oder -tar.gz herunter; die Verwendung ist dieselbe. ARM64-Builds sind automatische Artefakte, die nicht vollständig auf echter Hardware getestet wurden; prüfen Sie sie zuerst auf dem Zielgerät.

## Erste MQTT-Verbindung

1. Öffnen Sie NetAssistant, klicken Sie auf `+ Neu` und wählen Sie **MQTT** als Protokoll
2. Wählen Sie die Übertragung (`mqtt://`, `mqtts://`, `ws://` oder `wss://`) und geben Sie dann Broker-Adresse, Port, Client-ID, Benutzername und Passwort ein
3. Wenn Verschlüsselung benötigt wird, wählen Sie mqtts:// (8883) oder wss:// (8084) und den Prüfmodus passend zur Zertifikatsquelle
4. Abonnieren Sie nach dem Verbinden `test/#` oder ein echtes Geschäfts-Topic
5. Füllen Sie im Sendebereich Topic, QoS, retain und Payload aus und veröffentlichen Sie

Die vollständige Schritt-für-Schritt-Anleitung finden Sie im [MQTT-Debugging-Tutorial](/de/guide/mqtt).

## TLS unter Linux konfigurieren

- Zertifikate und private Schlüssel sind PEM-Dateipfade; unterstützt werden PKCS#8, PKCS#1 und SEC1
- Für eine private CA wählen Sie „Benutzerdefinierte CA“ und verweisen auf die CA-PEM; öffentliche CAs verwenden die Standard-Systemstammzertifikate
- Gegenseitige Authentifizierung erfordert Client-Zertifikat und privaten Schlüssel als Paar; nur die Pfade werden gespeichert
- Für lokale Tests mit selbstsignierten Zertifikaten können Sie die Prüfung vorübergehend überspringen; verwenden Sie das nicht in der Produktion

Bei Handshake-Fehlern siehe [MQTT-Fehlerbehebung](/de/mqtt-troubleshooting).

## Für Linux geeignete Szenarien

- EMQX / Mosquitto in Docker auf einem Entwicklerrechner betreiben und direkt mit `127.0.0.1` verbinden
- Gerätemeldungen auf einem Server-Desktop diagnostizieren, ohne das System auszubremsen
- Ein serielles Gerät an einen Raspberry Pi anschließen und MQTT und TCP/UDP auf demselben Rechner erfassen
- Das AppImage von einem USB-Stick oder freigegebenen Verzeichnis ausführen, ohne etwas zu installieren

Wenn Ihnen TCP/UDP-Debugging unter Linux wichtiger ist, siehe das [Linux-Netzwerk-Debugging-Tool](/de/linux-network-debug-tool).

## FAQ

### Wie installiere ich einen MQTT-Client unter Linux?

Verwenden Sie unter Ubuntu/Debian das deb-Paket; unter anderen Distributionen verwenden Sie AppImage oder tar.gz, setzen das Ausführungsrecht und starten es.

### Was tun, wenn der Start einen Vulkan-Fehler meldet?

Installieren Sie `mesa-vulkan-drivers` und stellen Sie sicher, dass 3D-Beschleunigung in einer virtuellen Maschine oder Remote-Umgebung aktiviert ist; ohne Vulkan kann die grafische Oberfläche nicht starten.

### Werden ARM64-Geräte wie Raspberry Pi unterstützt?

Ja, aarch64-deb-, AppImage- und tar.gz-Builds werden bereitgestellt, aber es sind automatische Artefakte, prüfen Sie sie zuerst.

### Was tun, wenn das AppImage nicht startet?

Führen Sie zuerst `chmod +x` aus und prüfen Sie FUSE; wenn es weiterhin fehlschlägt, wechseln Sie zum tar.gz.

### Unterstützt die Linux-Version MQTT over WebSocket?

Ja. Wie die anderen Plattformen unterstützt die Linux-Version MQTT over WebSocket mit ws:// (8083) und wss:// (8084) neben mqtt:// (1883) und mqtts:// (8883); ws/wss verwenden einen WebSocket-Pfad, der standardmäßig /mqtt ist.

## Verwandte Seiten

- Funktionen und Parameter: [MQTT-Client](/de/mqtt-client)
- Verbinden und Abonnieren: [MQTT-Debugging-Tutorial](/de/guide/mqtt)
- Verbindungsfehler diagnostizieren: [MQTT-Fehlerbehebung](/de/mqtt-troubleshooting)
- Andere Plattformen: [Windows-Client](/de/mqtt-client-windows), [macOS-Client](/de/mqtt-client-mac)
- [Download für Linux](/de/download)
