---
title: MQTT-Client – schlankes MQTT-Debug-Tool
description: "Schlanker MQTT-3.1.1-/5.0-Client mit TLS, Abonnements, QoS 0/1/2, retain, Last Will und automatischer Antwort in einer Rust-App mit rund 20 MB."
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
            "description": "Ein schlanker MQTT-3.1.1-/5.0-Client mit TLS, integriert in ein Netzwerk-Debugging-Tool, mit Abonnements, QoS 0/1/2, retain, Last Will und automatischer Antwort.",
            "url": "https://netassistant.trydo.top/de/mqtt-client",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Unterstützt NetAssistant MQTT 5.0?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja. NetAssistant bietet MQTT 3.1.1 und 5.0 als auswählbare Protokollversionen. Der 5.0-Modus umfasst Versionsauswahl, Sitzungsablauf, Empfangsmaximum und Reason Codes; erweiterte Funktionen wie User Properties und Subscription Identifiers werden nicht bereitgestellt."
                }
              },
              {
                "@type": "Question",
                "name": "Unterstützt es MQTT über TLS oder WebSocket?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Beides wird unterstützt. TLS funktioniert für mqtts:// (8883) und wss:// (8084); MQTT over WebSocket läuft über ws:// (8083) und wss:// (8084) mit konfigurierbarem WebSocket-Pfad (Standard /mqtt). Wählen Sie Systemstammzertifikate, eine benutzerdefinierte CA oder eine übersprungene Prüfung, optional mit Client-Zertifikat und privatem Schlüssel für gegenseitige Authentifizierung; dies gilt für 3.1.1 und 5.0."
                }
              },
              {
                "@type": "Question",
                "name": "Kann NetAssistant MQTTX ersetzen?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Für leichtes Debugging ja: alltägliches Abonnieren, Veröffentlichen und TLS funktionieren, ebenso Umgebungen mit wenig Speicher, Windows-Feldgeräte oder das Debuggen von MQTT zusammen mit TCP/UDP. Für Scripting, Wertediagramme oder umfassendere 5.0-Funktionen bleibt MQTTX die bessere Wahl."
                }
              },
              {
                "@type": "Question",
                "name": "Werden QoS 2 und retain unterstützt?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja. Das Veröffentlichen unterstützt QoS 0/1/2 und retain. Abonnements lassen sich zur Laufzeit hinzufügen, bearbeiten oder entfernen und werden nach dem erneuten Verbinden wiederhergestellt."
                }
              }
            ]
          }
        ]
      }
---

# MQTT-Client: schlank abonnieren, veröffentlichen und debuggen

Wenn Sie nur gelegentlich eine Verbindung zu einem Broker benötigen, um zu prüfen, ob ein Gerät veröffentlicht, ob das Topic stimmt oder ob QoS funktioniert, ist ein Electron-Client übertrieben. NetAssistant enthält einen **MQTT-Client** (MQTT 3.1.1 / 5.0) in derselben App wie die TCP/UDP-Werkzeuge – in Rust entwickelt und mit rund 20 MB Speicherbedarf.

**Positionierung**: eine schlanke, szenariobezogene Alternative zu dedizierten Clients wie MQTTX – ausreichend für alltägliches Abonnieren, Veröffentlichen und TLS, und handlicher in Umgebungen mit wenig Speicher, auf Windows-Feldrechnern oder wenn MQTT zusammen mit TCP/UDP debuggt werden muss. Sie ersetzt nicht jede MQTTX-Funktion: Scripting und Wertediagramme werden nicht unterstützt, und MQTT 5.0 deckt nur die Grundlagen ab – dafür bleibt MQTTX die bessere Wahl.

> [NetAssistant herunterladen](/de/download) · [Ausführlicher MQTTX-Vergleich](/de/comparison-mqttx) · [Alle Funktionen](/de/)

## Für wen es gedacht ist

- **IoT- und Embedded-Entwickler**: Gerätemeldungen, Plattformbefehle und Topic-Design überprüfen
- **Backend-Entwickler**: schnell mit einem Broker verbinden und den Abonnementspfad bestätigen
- **Entwickler, die weniger Apps möchten**: TCP/UDP- und MQTT-Debugging in einem Tool
- **Umgebungen mit wenig Speicher**: für gelegentliche MQTT-Prüfungen keinen Client mit mehreren hundert MB starten

**Nicht ideal für**: den vollen 5.0-Funktionsumfang wie User Properties, Scripting, umfangreiche Verbindungsverwaltung oder einen eigenständigen WebSocket-Protokoll-Client. Nutzen Sie dafür MQTTX, EMQX oder einen anderen dedizierten Client.

## Kernfunktionen

### Verbindungseinstellungen

Erstellen Sie eine MQTT-Verbindung mit Broker-Adresse und Port (Standard 1883), Client-ID, Benutzername/Passwort und Keep-Alive-Intervall; die Protokollversion kann 5.0 (Standard) oder 3.1.1 sein. Die Übertragung bietet vier Optionen: `mqtt://` (Standard 1883), `mqtts://` (8883), `ws://` (8083) und `wss://` (8084); bei ws oder wss erscheint ein Feld für den WebSocket-Pfad mit Standard `/mqtt`, zum Beispiel `ws://broker.emqx.io:8083/mqtt`. Bestehende gespeicherte Verbindungen bleiben kompatibel und müssen nicht migriert werden. Weitere Einstellungen umfassen Clean Session und Last-Will-Nachrichten (Topic / Payload / QoS / retain).

| Feld | Hinweise |
| --- | --- |
| Verbindungsname | Optional; die Verbindungsliste und der Tab-Titel zeigen den Namen |
| Adresse / Port | Host und Port des Brokers (Standard 1883) |
| Protokollversion | MQTT 5.0 (Standard) oder 3.1.1 |
| Übertragung | `mqtt://` 1883 · `mqtts://` 8883 · `ws://` 8083 · `wss://` 8084; ws/wss ergänzt ein Feld für den WebSocket-Pfad (Standard `/mqtt`) |
| Client-ID | Unter 5.0 leer lassen, um Clean Start zu erzwingen |
| Benutzername / Passwort | Optionale Zugangsdaten des Brokers |
| KeepAlive | Heartbeat-Intervall in Sekunden |
| Weitere Einstellungen | Clean Session und Last-Will-Nachrichten (Topic / Payload / QoS / retain); unter 5.0 zusätzlich Sitzungsablauf und Empfangsmaximum |

Der Verbindungsname ist optional: Sobald er gesetzt ist, zeigen Verbindungsliste und Tab-Titel den Namen (die Adresse erscheint weiterhin im Info-Panel und als `Name @ Host:Port [PROTOKOLL]` in der Liste); ein leerer Name fällt auf die Adresse zurück. Ein Rechtsklick auf eine Verbindung bietet „Verbindung umbenennen“ und „Verbindung duplizieren“; beim Duplizieren wird die Quellkonfiguration in eine neue Verbindung übernommen und für MQTT eine neue Client-ID erzeugt, damit sich zwei Clients nicht gegenseitig vom selben Broker verdrängen.

### MQTT über TLS

Mit `mqtts://` oder `wss://` wird die Verbindung verschlüsselt – für 3.1.1 und 5.0 gleichermaßen. Die Zertifikatsprüfung kennt drei Modi:

- **Systemstammzertifikate** (Standard): Prüfung gegen den Vertrauensspeicher des Betriebssystems
- **Benutzerdefinierte CA**: ein PEM-Dateipfad, über die Dateiauswahl eingetragen, für Broker mit privater CA
- **Prüfung überspringen (unsicher)**: keine Zertifikatsprüfung, nur für Tests mit selbstsignierten Zertifikaten; der Datenverkehr bleibt verschlüsselt

Für gegenseitige Authentifizierung können optional ein Client-Zertifikat und ein privater Schlüssel angegeben werden (PEM, PKCS#8 / PKCS#1 / SEC1); beide müssen als Paar vorliegen. ALPN ist optional, kommagetrennt und wird bei leerem Feld ausgelassen. Es werden nur Zertifikatsdateipfade gespeichert, niemals der PEM-Inhalt. Handshake-Fehler wie ein abgelaufenes Zertifikat, ein Hostnamen-Konflikt oder eine nicht vertrauenswürdige Kette melden eine lesbare Ursache und einen Lösungsvorschlag.

### MQTT 5.0 (optional)

Mit der **Protokollversion** wechseln Sie zwischen **5.0** (Standard für neue Verbindungen) und **3.1.1**. Bei gewähltem 5.0 stehen unter **Weitere Einstellungen** zwei Verbindungseigenschaften bereit:

- **Sitzungsablauf (Sekunden)**: leer lassen, um die Eigenschaft auszulassen; 0 beendet die Sitzung beim Trennen, ein positiver Wert hält sie bis dahin.
- **Empfangsmaximum**: 1–65535, leer lassen, um die Eigenschaft auszulassen; begrenzt, wie viele QoS-1/2-Veröffentlichungen gleichzeitig unterwegs sein dürfen.

Unter 5.0 zeigen ein abgelehnter CONNACK, ein fehlgeschlagenes SUBACK und ein vom Broker ausgelöstes DISCONNECT jeweils den Reason Code samt Reason-String des Brokers; Clean Start nutzt den Schalter Sitzung bereinigen (Clean Session) und wird erzwungen, wenn die Client-ID leer ist. User Properties, Will Delay, Subscription Identifiers, Shared Subscriptions und weitere erweiterte Funktionen werden nicht bereitgestellt; QoS, retain und Last Will verhalten sich wie in 3.1.1.

### Abonnementverwaltung

Abonnements lassen sich zur Laufzeit hinzufügen, bearbeiten oder entfernen, ohne die Verbindung neu aufzubauen. Abonnements sind pro Verbindung getrennt, und nach einer automatischen Wiederverbindung werden nur aktivierte Einträge wiederhergestellt. Jedes Abonnement hat einen eigenen Schalter: Er leuchtet erst, nachdem der Broker es bestätigt hat (SUBACK); ein Fehler oder ein Timeout nach 10 Sekunden deaktiviert den Eintrag mit einer Begründung (MQTT 5 kann „nicht autorisiert“ unterscheiden, 3.1.1 kann nur eine Ablehnung melden). Der Aus-Zustand wird gespeichert und übersteht Neustarts und Wiederverbindungen. Während der Offline-Phase kann eine Verbindung mit Clean Session einen Eintrag direkt ausschalten, während eine persistente Sitzung (Clean Session aus in 3.1.1 bzw. Clean Start aus mit positivem Sitzungsablauf in 5.0) das Abonnement weiterhin beim Broker hält und Sie auffordert, sich zu verbinden, bevor Sie es abbestellen. Die Liste füllt die Seitenleiste und scrollt bei Bedarf; zeigen Sie mit der Maus darauf, um das vollständige Topic zu sehen, und doppelklicken Sie, um es zu kopieren.

### Veröffentlichen

Legen Sie Topic, QoS (0/1/2) und retain fest; die Payload unterstützt Text- und Hex-Modus. Das Topic-Dropdown verwendet aktuelle Topics der Verbindung einschließlich QoS und retain wieder, mit bis zu 20 Einträgen pro Verbindung.

Fehlgeschlagene Veröffentlichungen lösen eine Benachrichtigung oben rechts aus, die das Ziel-Topic und den Grund nennt: Eine vom Broker abgelehnte QoS-1/2-Veröffentlichung zeigt den Reason Code (MQTT 5 unterscheidet Fälle wie „nicht autorisiert“, während PUBACK in 3.1.1 keinen Reason Code trägt und nur lokale Sendefehler melden kann); bei QoS 0 gibt es keine Broker-Bestätigung, sodass nur lokale Zustellfehler gemeldet werden. Wenn Sendevorgänge oder periodisches Senden mit hoher Frequenz auf dasselbe Topic veröffentlichen, werden identische Benachrichtigungen einmal pro 3 Sekunden angezeigt, während das Nachrichtenprotokoll weiterhin jeden Eintrag erfasst. Zeigen Sie mit der Maus auf ein QoS-Chip, um seine Semantik zu sehen (höchstens einmal / mindestens einmal / genau einmal).

![MQTT-Client-Oberfläche](../../assets/screenshots/en/screenshot_mqtt_client.png)

### Topic-Baum und Filterung

Die MQTT-Seitenleiste wechselt zwischen **Abonnements** und **Themen**, jeweils mit einem Zähler daneben. Die Themen-Ansicht gruppiert die im Nachrichtenprotokoll der aktuellen Sitzung gesehenen Topics nach der `/`-Hierarchie und zeigt, wie viele Nachrichten jeder Knoten enthält. Bei 20 oder weniger Topics öffnet sich der Baum vollständig; darüber hinaus werden nur Wurzelknoten aufgeklappt, und der Pfeil schaltet jeweils eine Ebene um.

Klicken Sie auf ein Blatt, um den Nachrichtenstrom auf genau dieses Topic zu filtern, oder auf einen Zweig, um alles unter diesem Präfix zu filtern (die Filterleiste zeigt es als `path/#`). Klicken Sie erneut auf denselben Knoten oder auf **Alle Themen**, um den Filter aufzuheben. Wenn das ausgewählte Topic aus der Nachrichtenkapazität herausfällt, wird der Filter automatisch zurückgesetzt. Der Baum spiegelt wider, was die aktuelle Sitzung empfangen und veröffentlicht hat – keinen vollständigen Scan der retained Topics des Brokers.

### Nachrichtenansicht und Verwaltung

Jede Nachricht zeigt ein Topic-Tag mit einer Markierung für retained Nachrichten. Doppelklicken Sie auf ein Topic-Tag, um das rohe Topic zu kopieren. Suchtreffer werden in jeder Blase zusätzlich zur Hervorhebung der aktuellen Zeile markiert. Das vorhandene Nachrichtenprotokoll, die Suche, der Export, die JSON-Formatierung und die Antwortregeln funktionieren auch im MQTT-Modus.

### Automatische Antwort und periodisches Senden

Die automatische Antwort veröffentlicht die Antwort zurück auf das Topic, auf dem die Nachricht eingegangen ist. Das periodische Senden nutzt ebenfalls das aktuelle Veröffentlichungs-Topic – praktisch für Heartbeats oder simulierte Plattformbefehle.

## Schnellstart

1. Erstellen Sie eine Verbindung und wählen Sie **MQTT**
2. Geben Sie Broker-Adresse, Port, Client-ID und Zugangsdaten ein
3. Fügen Sie nach dem Verbinden ein Abonnement wie `device/+/status` hinzu
4. Füllen Sie Topic, QoS, retain und Payload aus und veröffentlichen Sie
5. Prüfen Sie eingehende Nachrichten; nutzen Sie beim Debuggen die Suche oder den Export

## NetAssistant vs. MQTTX

| Kriterium | NetAssistant | MQTTX |
| ---- | ---- | ---- |
| Technologie | Rust + GPUI native | Electron + Vue |
| Speicher | Rund 20 MB | Mehrere hundert MB |
| MQTT-Version | MQTT 3.1.1 / 5.0 (Grundlagen) | MQTT 3.1.1 / 5.0 (umfassender) |
| TLS / WebSocket | TLS ja (drei Prüfmodi, gegenseitige Authentifizierung); MQTT over WebSocket ja (ws:// / wss://, Pfad standardmäßig /mqtt) | Beides ja |
| Scripting | Nein | Ja |
| Verbindungsverwaltung | Einfache Mehrfachverbindungen | Fortgeschrittener |
| TCP/UDP-Debugging integriert | Dieselbe App | Getrennte App |
| Preis | Kostenlos und quelloffen | Kostenlos |

Fazit: **NetAssistant für grundlegendes MQTT-Debugging, MQTTX für Scripting oder einen volleren 5.0-Funktionsumfang**. Details im [MQTTX-Vergleich](/de/comparison-mqttx).

## FAQ

### Unterstützt NetAssistant MQTT 5.0?

Ja. NetAssistant bietet MQTT 3.1.1 und 5.0 als auswählbare Protokollversionen. Der 5.0-Modus umfasst Versionsauswahl, Sitzungsablauf, Empfangsmaximum und Reason Codes; erweiterte Funktionen wie User Properties und Subscription Identifiers werden nicht bereitgestellt.

### Unterstützt es MQTT über TLS oder WebSocket?

Beides wird unterstützt. TLS funktioniert für mqtts:// (8883) und wss:// (8084); MQTT over WebSocket läuft über ws:// (8083) und wss:// (8084) mit konfigurierbarem WebSocket-Pfad (Standard /mqtt). Wählen Sie Systemstammzertifikate, eine benutzerdefinierte CA oder eine übersprungene Prüfung, optional mit Client-Zertifikat und privatem Schlüssel für gegenseitige Authentifizierung; dies gilt für 3.1.1 und 5.0.

### Kann NetAssistant MQTTX ersetzen?

Für leichtes Debugging ja: alltägliches Abonnieren, Veröffentlichen und TLS funktionieren, ebenso Umgebungen mit wenig Speicher, Windows-Feldgeräte oder das Debuggen von MQTT zusammen mit TCP/UDP. Für Scripting, Wertediagramme oder umfassendere 5.0-Funktionen bleibt MQTTX die bessere Wahl.

### Werden QoS 2 und retain unterstützt?

Ja. Das Veröffentlichen unterstützt QoS 0/1/2 und retain. Abonnements lassen sich zur Laufzeit hinzufügen, bearbeiten oder entfernen und werden nach dem erneuten Verbinden wiederhergestellt.

### Ist es kostenlos?

Ja. NetAssistant ist unter Apache-2.0 quelloffen, und alle Funktionen stehen zur Verfügung.

## Verwandte Seiten

- [MQTT-Anleitung: verbinden, abonnieren und veröffentlichen](/de/guide/mqtt)
- [MQTT-Fehlersuche](/de/mqtt-troubleshooting)
- [MQTT-TLS-Konfiguration](/de/mqtt-tls)
- [MQTT-5.0-Client](/de/mqtt-5)
- [MQTT-Testszenarien](/de/mqtt-testing)
- [MQTTX-Vergleich](/de/comparison-mqttx)
- [MQTT-Explorer-Vergleich](/de/compare/mqtt-explorer)
- [MQTT.fx-Vergleich](/de/compare/mqtt-fx)
- [MQTT-FAQ](/de/mqtt-faq)
- Plattforminstallation: [Windows](/de/download), [macOS](/de/download), [Linux](/de/download)
- [TCP/UDP-Lasttests](/de/)
- [Alle Funktionen](/de/)
- [NetAssistant herunterladen](/de/download)
