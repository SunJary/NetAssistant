---
title: "MQTT-Debugging: Anleitung, TLS, 5.0 und Fehlersuche"
description: "MQTT-Debugging mit NetAssistant: Broker verbinden, abonnieren und veröffentlichen, TLS einrichten, MQTT-5.0-Sitzungen sowie QoS, retain und Last Will testen und Fehler beheben."
---

# MQTT-Debugging: Vom Verbinden bis zur Fehlersuche

Diese Seite bündelt die MQTT-Inhalte nach Aufgaben. Wenn Sie neu sind, beginnen Sie mit dem Schnellstart; wenn die Verbindung bereits steht, aber Nachrichten oder Zertifikate Probleme bereiten, gehen Sie direkt zu Fehlersuche und TLS; wenn Sie ein Tool auswählen möchten, sehen Sie sich die Vergleichsübersicht an.

## Schnellstart

1. [NetAssistant herunterladen und installieren](/de/download) – verfügbar für Windows, macOS und Linux
2. Folgen Sie der [MQTT-Anleitung](/de/guide/mqtt), um eine Verbindung zu erstellen, zu abonnieren und Ihre erste Nachricht zu veröffentlichen
3. Wenn keine Verbindung zustande kommt oder keine Nachrichten ankommen, prüfen Sie die [MQTT-Fehlersuche](/de/mqtt-troubleshooting)
4. Für verschlüsselte Verbindungen wählen Sie einen Modus der Zertifikatsprüfung in der [MQTT-TLS-Konfiguration](/de/mqtt-tls)

## Seite nach Aufgabe finden

| Vorhaben | Weiter zu |
| ---- | ---- |
| Verstehen, was der Client unterstützt | [MQTT-Client](/de/mqtt-client) |
| Erstmalig mit einem Broker verbinden, abonnieren und veröffentlichen | [MQTT-Anleitung](/de/guide/mqtt) |
| TLS, selbstsignierte Zertifikate, gegenseitige Authentifizierung einrichten | [MQTT TLS](/de/mqtt-tls) |
| Sitzungsablauf, Empfangsmaximum und Reason Codes nutzen | [MQTT 5.0](/de/mqtt-5) |
| QoS, retain, Last Will und Wildcards prüfen | [MQTT-Testszenarien](/de/mqtt-testing) |
| Verbindung abgelehnt, Abonnement fehlgeschlagen, keine Nachrichten | [MQTT-Fehlersuche](/de/mqtt-troubleshooting) |
| Installation unter Windows / macOS / Linux | [Windows](/de/download), [macOS](/de/download), [Linux](/de/download) |
| Vergleich mit MQTTX, Explorer und MQTT.fx | [MQTT-Client-Vergleich](/de/compare/) |
| Ports, Client-ID, QoS und ähnliche Fragen schnell nachschlagen | [MQTT-FAQ](/de/mqtt-faq) |

## Funktionen im Überblick

- Protokollversionen: MQTT 3.1.1 und 5.0, in derselben Verbindungskonfiguration umschaltbar
- Übertragung: `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) und `wss://` (8084); MQTT over WebSocket nutzt einen konfigurierbaren WebSocket-Pfad (Standard `/mqtt`). Die Zertifikatsprüfung unterstützt Systemstammzertifikate, eine benutzerdefinierte CA, übersprungene Prüfung und gegenseitige Authentifizierung – sowohl für `mqtts://` als auch für `wss://`
- Senden und Empfangen: QoS 0/1/2, retain, Last-Will-Nachrichten, Wildcard-Abonnements, Schalter pro Abonnement
- 5.0: Clean Start, Sitzungsablauf, Empfangsmaximum, Reason Codes für Verbinden, Abonnieren und Veröffentlichen
- Debugging: Nachrichtensuche, ein Sitzungs-Topic-Baum mit Filter nach exaktem Topic oder Präfix, Favoriten, Export nach TXT / JSON / CSV, automatische Antwort, periodisches Senden
- Grenzen: kein eigenständiger WebSocket-Protokoll-Client, kein Scripting, keine Shared Subscriptions, keine MQTT-Lasttests

Die vollständigen Einstellungen finden Sie unter [MQTT-Client](/de/mqtt-client).

## Plattforminstallation

| Plattform | Installationsweg |
| ---- | ---- |
| Windows | winget, Installer oder portables ZIP, siehe [Windows-Version](/de/download) |
| macOS | Universelles DMG oder ZIP, siehe [macOS-Version](/de/download) |
| Linux | deb, AppImage, tar.gz, siehe [Linux-Version](/de/download) |

## Auswählen und vergleichen

- [Übersicht MQTT-Client-Vergleich](/de/compare/): MQTTX, MQTT Explorer, MQTT.fx und NetAssistant im Vergleich – und wann welches Tool passt
- [MQTTX-Vergleich](/de/comparison-mqttx): die Unterschiede bei Scripting, vollem 5.0 und Datenvisualisierung
- [MQTT-Explorer-Vergleich](/de/compare/mqtt-explorer): Sitzungs-Topic-Baum oder brokerweiter Topic-Baum
- [MQTT.fx-Vergleich](/de/compare/mqtt-fx): kommerzielle Lizenzierung oder kostenlos und quelloffen

## Empfohlene Lesereihenfolge

- Neue Nutzer: Anleitung → Client → Fehlersuche
- Plattform/Backend: 5.0 → Testszenarien → Fehlersuche
- Feld/Hardware: Windows- oder Linux-Installationsseite → Anleitung → TLS
- Tool-Auswahl: Vergleichsübersicht → passender Wettbewerbsvergleich → Client

## Verwandte Seiten

- [MQTT-Client](/de/mqtt-client)
- [MQTT-Anleitung](/de/guide/mqtt)
- [MQTT-FAQ](/de/mqtt-faq)
- [NetAssistant herunterladen](/de/download)
