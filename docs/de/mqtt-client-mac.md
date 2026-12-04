---
title: "MQTT-Client für Mac – Installation unter Apple Silicon"
description: "Installieren Sie den NetAssistant MQTT-Client auf dem Mac: ein universelles DMG oder ZIP, das nativ auf Apple Silicon und Intel läuft, mit MQTT 3.1.1/5.0, TLS und gegenseitiger Authentifizierung."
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
            "name": "Wie installiere ich einen MQTT-Client unter macOS?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Holen Sie sich netassistant-macos-universal.dmg von der Download-Seite, öffnen Sie es und ziehen Sie NetAssistant in den Ordner Programme; alternativ können Sie das ZIP herunterladen und nach dem Entpacken ausführen."
            }
          },
          {
            "@type": "Question",
            "name": "Wird Apple Silicon unterstützt?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ja. Der universelle Build läuft nativ auf M1/M2/M3 und anderen Apple-Silicon-Macs sowie auf Intel-Macs, ohne Rosetta."
            }
          },
          {
            "@type": "Question",
            "name": "Was tun, wenn macOS meldet, der Entwickler könne nicht überprüft werden?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Das ist die normale Aufforderung bei einer nicht notarisierten App, keine beschädigte Datei. Klicken Sie mit der rechten Maustaste auf NetAssistant und wählen Sie Öffnen, oder wählen Sie Trotzdem öffnen unter Systemeinstellungen → Datenschutz & Sicherheit."
            }
          },
          {
            "@type": "Question",
            "name": "Kann ich es mit Homebrew installieren?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Derzeit werden ein universelles DMG und ein ZIP bereitgestellt; einen Homebrew-Cask gibt es noch nicht. Nach der Installation starten und aktualisieren Sie es wie gewohnt."
            }
          },
          {
            "@type": "Question",
            "name": "Unterstützt die Mac-Version MQTT TLS?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ja. Die Zertifikatsprüfung kann Systemstammzertifikate, eine benutzerdefinierte CA verwenden oder übersprungen werden, und ein Client-Zertifikat und privater Schlüssel (PEM) ermöglichen gegenseitige Authentifizierung."
            }
          }
        ]
      }
---

# MQTT-Client für Mac: Installation und Debugging unter Apple Silicon

Native macOS-Tools, die sowohl TCP/UDP- als auch MQTT-Debugging beherrschen, sind selten: Die klassischen Assistenten für serielle und Netzwerk-Debugging haben keine Mac-Version, und die meisten MQTT-Clients sind Electron-Apps. NetAssistant ist mit Rust + GPUI gebaut und liefert einen universellen Installer, sodass Apple Silicon und Intel beide nativ laufen, mit etwa 20 MB Speicherbedarf.

## Warum es auf dem Mac wählen

- **Nativ, kein Wrapper**: schneller Start, geringer Speicherbedarf und keine Lüftergeräusche beim Dauerbetrieb
- **Universeller Build**: ein DMG deckt M1/M2/M3 und Intel ab, ohne Rosetta
- **Vollständiges Protokoll-Set**: TCP/UDP-Client und -Server plus MQTT 3.1.1 / 5.0
- **Vollständiges TLS**: Systemstammzertifikate, benutzerdefinierte CA oder übersprungene Prüfung, mit mTLS-Unterstützung
- **Bequemes Debugging**: Schalter pro Abonnement, QoS 0/1/2, retain, Last Will, automatische Antwort, Suche und Export

## Systemanforderungen

- macOS 10.15 oder höher
- Apple Silicon oder Intel
- Zugriff auf den Broker über Port 1883 (mqtt), 8883 (mqtts), 8083 (ws) oder 8084 (wss)

## Installation

### Empfohlen: universelles DMG

1. Holen Sie sich `netassistant-macos-universal.dmg` von der [Download-Seite](/de/download)
2. Öffnen Sie das DMG und ziehen Sie NetAssistant in den Ordner „Programme“
3. Wenn beim ersten Start gemeldet wird, der Entwickler könne nicht überprüft werden, klicken Sie mit der rechten Maustaste auf NetAssistant → Öffnen, oder wählen Sie „Trotzdem öffnen“ unter „Systemeinstellungen → Datenschutz & Sicherheit“

Dies ist normal bei einer App, die nicht notarisiert ist, und Sie müssen Gatekeeper nicht deaktivieren.

### Alternative: ZIP

Laden Sie `netassistant-macos-universal.zip` herunter, entpacken Sie es und starten Sie die App direkt; die Ausführungsberechtigung bleibt erhalten.

## Erste MQTT-Verbindung

1. Öffnen Sie NetAssistant, klicken Sie auf `+ Neu` und wählen Sie **MQTT** als Protokoll
2. Geben Sie Broker-Adresse, Port, Client-ID, Benutzername und Passwort ein
3. Wenn Verschlüsselung benötigt wird, wählen Sie mqtts:// (8883) oder wss:// (8084) und den Prüfmodus passend zur Herkunft des Zertifikats
4. Abonnieren Sie nach dem Verbinden `test/#` oder ein Geschäfts-Topic
5. Füllen Sie im Sendebereich Topic, QoS, retain und Payload aus und veröffentlichen Sie

Die vollständige Schritt-für-Schritt-Anleitung finden Sie im [MQTT-Debugging-Tutorial](/de/guide/mqtt).

## TLS unter macOS konfigurieren

- Zertifikate und private Schlüssel verwenden PEM-Dateipfade, unterstützt werden PKCS#8, PKCS#1 und SEC1
- Für eine private CA wählen Sie „Benutzerdefinierte CA“ und verweisen auf die PEM-Datei der CA; für eine öffentliche CA belassen Sie die Standard-Systemstammzertifikate
- Gegenseitige Authentifizierung erfordert, dass Client-Zertifikat und privater Schlüssel als Paar ausgefüllt werden; die Konfiguration speichert nur die Pfade, niemals den Schlüsselinhalt
- Das Überspringen der Prüfung ist für lokale Tests mit selbstsignierten Zertifikaten nützlich, sollte aber nicht in der Produktion verwendet werden

Bei Handshake-Fehlern siehe [MQTT-Fehlerbehebung](/de/mqtt-troubleshooting).

## Für Mac-Entwickler geeignete Szenarien

- EMQX / Mosquitto in lokalem Docker betreiben und direkt vom Mac aus mit `127.0.0.1` verbinden
- Test-, Staging- und Produktionsverbindungen gleichzeitig offen halten und zwischen Tabs wechseln
- Neben proprietären TCP/UDP-Protokollen debuggen, ohne Daten zwischen zwei Apps zu kopieren
- Unterwegs oder vor Ort vom Laptop debuggen, wo geringer Speicherbedarf andere Tools reaktionsfähig hält

Wenn Ihnen TCP/UDP-Debugging unter macOS wichtiger ist, siehe das [Mac-Netzwerk-Debugging-Tool](/de/mac-network-debug-tool).

## FAQ

### Wie installiere ich einen MQTT-Client unter macOS?

Laden Sie das universelle DMG herunter und ziehen Sie es in den Ordner Programme, oder verwenden Sie das ZIP und führen Sie es nach dem Entpacken aus.

### Wird Apple Silicon unterstützt?

Ja, der universelle Build läuft nativ sowohl auf Apple Silicon als auch auf Intel, ohne Rosetta.

### Was tun, wenn macOS meldet, der Entwickler könne nicht überprüft werden?

Mit der rechten Maustaste öffnen oder „Trotzdem öffnen“ unter Datenschutz & Sicherheit wählen; es ist die normale Aufforderung bei einer nicht notarisierten App.

### Kann ich es mit Homebrew installieren?

Derzeit sind ein DMG und ein ZIP verfügbar; einen Homebrew-Cask gibt es noch nicht.

### Unterstützt die Mac-Version MQTT TLS?

Ja, mit drei Modi der Zertifikatsprüfung und gegenseitiger Authentifizierung.

## Verwandte Seiten

- Funktionen und Parameter: [MQTT-Client](/de/mqtt-client)
- Verbinden und Abonnieren: [MQTT-Debugging-Tutorial](/de/guide/mqtt)
- Verbindungsfehler diagnostizieren: [MQTT-Fehlerbehebung](/de/mqtt-troubleshooting)
- Andere Plattformen: [Windows-Client](/de/mqtt-client-windows), [Linux-Client](/de/mqtt-client-linux)
- FAQ: [MQTT-FAQ](/de/mqtt-faq)
- [Download für macOS](/de/download)
