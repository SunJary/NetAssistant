---
title: "MQTT-Client für Windows – winget-Installationsanleitung"
description: "Installieren Sie den NetAssistant MQTT-Client unter Windows 10/11 über winget, Setup-Programm oder portables ZIP, mit MQTT 3.1.1/5.0, TLS und rund 20 MB Speicherbedarf."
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
            "name": "Wie installiere ich einen MQTT-Client unter Windows?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Führen Sie winget install SunJary.NetAssistant in einem Terminal aus und aktualisieren Sie später mit winget upgrade; alternativ erhalten Sie das Setup-Programm oder ein portables ZIP von der Download-Seite."
            }
          },
          {
            "@type": "Question",
            "name": "Welche Windows-Versionen werden unterstützt?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Windows 10 1709 und höher sowie Windows 11, mit verfügbaren x64- und ARM64-Builds."
            }
          },
          {
            "@type": "Question",
            "name": "Was tun, wenn winget das Paket nicht findet?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Aktualisieren Sie App Installer und die winget-Quellen und versuchen Sie es erneut; falls es weiterhin fehlt, verwenden Sie das Setup-Programm oder das portable ZIP von der Download-Seite."
            }
          },
          {
            "@type": "Question",
            "name": "Müssen Firewall-Ports geöffnet werden?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Der Client verbindet sich ausgehend zum Broker, daher benötigt ausgehender Verkehr normalerweise keine Regel; wenn ein Unternehmensnetz ausgehende Ports beschränkt, erlauben Sie 1883 oder 8883."
            }
          },
          {
            "@type": "Question",
            "name": "Ist dies dieselbe App wie der Windows-Netzwerk-Debugging-Assistent?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ja. NetAssistant bietet TCP/UDP-Client und -Server, den MQTT-Client, Sticky-Packet-Decodierung und TCP/UDP-Lasttests in einer App; Lasttests sind für MQTT nicht verfügbar."
            }
          }
        ]
      }
---

# MQTT-Client für Windows: installieren, verbinden und im Feld debuggen

An MQTT-Clients für Windows mangelt es nicht, aber die meisten sind dedizierte Electron-Tools: mehrere hundert MB Speicher dauerhaft belegen, nur um ein paar Nachrichten zu prüfen, lohnt sich selten. NetAssistant ist ein Rust-natives Netzwerk-Debugging-Tool, das MQTT 3.1.1 / 5.0 und TCP/UDP-Debugging in derselben App vereint, mit etwa 20 MB Speicherbedarf – ideal für Rechner, die lange über Remote Desktop oder auf schwacher Feldhardware laufen.

## Warum es unter Windows wählen

- **Native Desktop-App**: kein Electron-Wrapper, daher schneller Start und geringer Speicherbedarf
- **Vollständiges Protokoll-Set**: TCP/UDP-Client und -Server plus MQTT 3.1.1 / 5.0
- **Flexible Installation**: winget, Setup-Programm oder portables ZIP
- **Vollständiges Debugging-Toolkit**: Schalter pro Abonnement, QoS 0/1/2, retain, Last Will, automatische Antwort, Suche und Export
- **TLS-fähig**: drei Modi der Zertifikatsprüfung, mit Client-Zertifikat und privatem Schlüssel für gegenseitige Authentifizierung

## Systemanforderungen

- Windows 10 1709 oder höher bzw. Windows 11
- x64 oder ARM64
- Ausgehender Netzwerkzugriff auf den Broker über Port 1883 (mqtt), 8883 (mqtts), 8083 (ws) oder 8084 (wss)

## Installation

### Empfohlen: winget

```powershell
winget install SunJary.NetAssistant
```

Zum Aktualisieren:

```powershell
winget upgrade SunJary.NetAssistant
```

### Setup-Programm oder portables ZIP

Holen Sie sich das Windows-Setup-Programm von der [Download-Seite](/de/download) oder laden Sie das ZIP herunter und starten Sie die App nach dem Entpacken direkt. Die portable Version eignet sich für Rechner ohne Administratorrechte oder wenn Sie das Tool auf einem USB-Stick mitführen möchten.

Beim ersten Start warnt SmartScreen möglicherweise vor einem unbekannten Herausgeber; nachdem Sie der Quelle vertrauen, wählen Sie „Weitere Informationen → Trotzdem ausführen“. Wenn ein Firmengerät durch eine Richtlinie eingeschränkt ist, befolgen Sie die Vorgaben Ihrer IT.

## Erste MQTT-Verbindung

1. Öffnen Sie NetAssistant, klicken Sie auf `+ Neu` und wählen Sie **MQTT** als Protokoll
2. Geben Sie Broker-Adresse, Port (1883, 8883, 8083 oder 8084), Client-ID, Benutzername und Passwort ein
3. Wenn Verschlüsselung benötigt wird, wählen Sie mqtts:// (8883) oder wss:// (8084) und den Modus der Zertifikatsprüfung
4. Abonnieren Sie nach dem Verbinden im linken Panel `test/#` oder ein echtes Geschäfts-Topic
5. Füllen Sie im Sendebereich Topic, QoS, retain und Payload aus und veröffentlichen Sie

Die vollständige Schritt-für-Schritt-Anleitung mit Screenshots finden Sie im [MQTT-Debugging-Tutorial](/de/guide/mqtt).

## Für Windows-Feldarbeit geeignete Szenarien

- **Remote Desktop / Jump-Hosts**: geringer Speicherbedarf, sodass ein ganztägiger Betrieb den Rechner nicht ausbremst
- **Wechsel zwischen Umgebungen**: Benennen Sie Verbindungen für Test, Staging und Produktion und öffnen Sie sie in parallelen Tabs
- **TCP/UDP und MQTT zusammen**: Gateways, proprietäre Protokolle und MQTT in einem Tool beheben
- **Offline-Installation**: Die ZIP-Version hängt nicht von einem Online-Installer ab, was für Intranet-Rechner geeignet ist
- **Gespeicherte Konfiguration**: Verbindungen werden automatisch gespeichert und beim nächsten Start wiederhergestellt

Wenn Ihnen TCP/UDP-Debugging unter Windows wichtiger ist, siehe das [Windows-Netzwerk-Debugging-Tool](/de/windows-network-debug-tool).

## FAQ

### Wie installiere ich einen MQTT-Client unter Windows?

Führen Sie `winget install SunJary.NetAssistant` aus oder holen Sie sich das Setup-Programm / portable ZIP von der Download-Seite.

### Welche Windows-Versionen werden unterstützt?

Windows 10 1709 und höher sowie Windows 11, mit verfügbaren x64- und ARM64-Builds.

### Was tun, wenn winget das Paket nicht findet?

Aktualisieren Sie App Installer und die winget-Quellen und versuchen Sie es erneut; falls es weiterhin fehlt, verwenden Sie das Setup-Programm oder ZIP.

### Müssen Firewall-Ports geöffnet werden?

Die Verbindung zum Broker ist ausgehender Verkehr, daher muss normalerweise nichts freigegeben werden; wenn ein Unternehmensnetz ausgehende Ports beschränkt, erlauben Sie 1883 / 8883.

### Ist dies dieselbe App wie der Windows-Netzwerk-Debugging-Assistent?

Ja. MQTT- und TCP/UDP-Debugging befinden sich beide in NetAssistant.

## Verwandte Seiten

- Funktionen und Parameter: [MQTT-Client](/de/mqtt-client)
- Verbinden und Abonnieren: [MQTT-Debugging-Tutorial](/de/guide/mqtt)
- Verbindungsfehler diagnostizieren: [MQTT-Fehlerbehebung](/de/mqtt-troubleshooting)
- Andere Plattformen: [macOS-Client](/de/mqtt-client-mac), [Linux-Client](/de/mqtt-client-linux)
- FAQ: [MQTT-FAQ](/de/mqtt-faq)
- [Download für Windows](/de/download)
