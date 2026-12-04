---
title: MQTT-Anleitung – Broker verbinden, abonnieren, veröffentlichen
description: "Schritt-für-Schritt-Anleitung für den MQTT-Client: Verbindung anlegen, Broker verbinden, Topics abonnieren, Nachrichten veröffentlichen und TLS einrichten – mit lokalem Mosquitto-Beispiel und Tipps zur Fehlersuche. MQTT 3.1.1 / 5.0."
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
            "name": "Was ist der Standardport für MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Einfaches MQTT nutzt standardmäßig Port 1883, TLS nutzt 8883, und MQTT over WebSocket verwendet üblicherweise 8083 (ws) oder 8084 (wss). Wählen Sie für TLS mqtts:// (8883) oder wss:// (8084), sonst schlägt der Handshake fehl; ws/wss verwenden außerdem einen konfigurierbaren Pfad (Standard /mqtt)."
            }
          },
          {
            "@type": "Question",
            "name": "Kann ich eine beliebige Client-ID verwenden?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Client-IDs müssen auf demselben Broker eindeutig sein. Wenn zwei Clients dieselbe ID verwenden, verdrängt die neuere Verbindung die ältere; beim Duplizieren einer Verbindung in NetAssistant wird automatisch eine neue Client-ID erzeugt."
            }
          },
          {
            "@type": "Question",
            "name": "Warum erhalte ich nach dem Abonnieren keine Nachrichten?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Prüfen Sie, ob der Schalter des Abonnements aktiv ist, ob das Veröffentlichungs-Topic zum Topic-Filter passt und ob retain-, QoS-, ACL- und Sitzungseinstellungen korrekt sind. Die vollständige Checkliste finden Sie auf der Seite zur MQTT-Fehlersuche."
            }
          },
          {
            "@type": "Question",
            "name": "Unterstützt NetAssistant MQTT over WebSocket?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ja. Wählen Sie die Übertragung ws:// (8083) oder wss:// (8084) und legen Sie den WebSocket-Pfad fest (Standard /mqtt), zum Beispiel ws://broker.emqx.io:8083/mqtt. TLS und Client-Zertifikate funktionieren genauso wie bei mqtts://."
            }
          },
          {
            "@type": "Question",
            "name": "Sollte ich MQTT 5.0 wählen?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Die meisten Broker funktionieren für Abonnieren und Veröffentlichen problemlos mit 3.1.1. Wählen Sie 5.0, wenn Sie Sitzungsablauf, Empfangsmaximum oder genauere Reason Codes benötigen; User Properties, Will Delay und Shared Subscriptions werden nicht bereitgestellt."
            }
          }
        ]
      }
---

# MQTT-Anleitung: von der Verbindung zur ersten Nachricht

Der schnellste Weg zu prüfen, ob ein Gerät veröffentlicht oder ein Plattformbefehl ankommt, ist ein MQTT-Client am Broker, der das Topic abonniert und den Datenverkehr beobachtet. Diese Anleitung führt mit NetAssistant durch den gesamten Ablauf: Verbindung anlegen, verbinden, abonnieren, veröffentlichen und prüfen – gefolgt von TLS und einem Test mit lokalem Broker.

> Bereits verbunden, aber es kommen keine Nachrichten an? Springen Sie zur [MQTT-Fehlersuche](/de/mqtt-troubleshooting).

## Bevor Sie beginnen

1. Installieren Sie NetAssistant: Führen Sie unter Windows `winget install SunJary.NetAssistant` aus, oder nutzen Sie für andere Plattformen die [Download-Seite](/de/download).
2. Halten Sie einen Broker bereit: lokalen Mosquitto, EMQX oder eine Cloud-IoT-Plattform mit Adresse, Port und Zugangsdaten.
3. Kennen Sie das Topic, das Sie abonnieren oder auf dem Sie veröffentlichen möchten; lesen Sie in der Geräte- oder Plattformdokumentation nach, statt zu raten.

## Schritt 1: MQTT-Verbindung anlegen

Klicken Sie links auf **Neue Verbindung**, wählen Sie **MQTT** als Protokoll und füllen Sie aus:

| Feld | Beschreibung |
| ----- | ----- |
| Übertragung | `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) oder `wss://` (8084); ws/wss zeigen ein Feld für den WebSocket-Pfad (Standard `/mqtt`) |
| Host / Port | Hostname und Port des Brokers; 1883 für mqtt, 8883 für mqtts, 8083 für ws und 8084 für wss |
| Client-ID | Muss pro Broker eindeutig sein; bei leerem Feld erzwingt 5.0 einen Clean Start |
| Benutzername / Passwort | Erforderlich, wenn der Broker Authentifizierung verlangt; für anonymen Zugriff leer lassen |
| Keep-Alive-Intervall | Heartbeat-Intervall, standardmäßig 60 Sekunden; in instabilen Netzen erhöhen |
| Protokollversion | 5.0 (Standard) oder 3.1.1, je nachdem, was der Broker unterstützt |

Unter **Weitere Einstellungen** finden Sie Clean Session und Last-Will-Nachrichten (Topic / Payload / QoS / retain). Der Verbindungsname ist optional; wenn er gesetzt ist, zeigen Liste und Tab-Titel ihn an, was die Trennung von Umgebungen erleichtert.

![Neue MQTT-Verbindung](../../../assets/screenshots/en/screenshot_mqtt_new_client.png)

## Schritt 2: Mit dem Broker verbinden

Klicken Sie auf `Verbinden`. Bei Erfolg zeigt die Detailseite Broker, Protokollversion und Verbindungsstatus; bei einem Fehler erscheint oben rechts eine lesbare Begründung:

- 3.1.1 liefert einen CONNACK-Fehlercode (nicht unterstützte Protokollversion, Kennung abgelehnt, Authentifizierung fehlgeschlagen und so weiter)
- 5.0 zeigt einen konkreten Reason Code, etwa `0x86` für falschen Benutzernamen oder falsches Passwort und `0x87` für „nicht autorisiert“
- TLS-Probleme wie ein abgelaufenes Zertifikat, ein Hostnamen-Konflikt oder eine nicht vertrauenswürdige Kette werden gesondert gemeldet

Wenn die Verbindung gar nicht zustande kommt, beginnen Sie mit den [Schnellprüfungen](/de/mqtt-troubleshooting).

![MQTT-Client-Oberfläche](../../../assets/screenshots/en/screenshot_mqtt_client.png)

## Schritt 3: Ein Topic abonnieren

Klicken Sie im Bereich **Abonnements** links auf `＋` und geben Sie Topic und QoS ein. Häufige Wildcard-Formen:

- `device/+/status`: `+` entspricht genau einer Ebene und passt daher auf `device/1/status`, aber nicht auf `device/1/2/status`
- `device/#`: `#` entspricht mehreren Ebenen und muss der letzte Abschnitt sein
- `$SYS/#`: System-Topics, die mit `$` beginnen, müssen ausdrücklich abonniert werden; `#` passt nicht auf sie

Jedes Abonnement hat einen eigenen Schalter: Er leuchtet erst, nachdem der Broker es bestätigt hat (SUBACK); ein Fehler oder ein Timeout nach 10 Sekunden schaltet ihn mit einer Begründung aus. Abonnieren Sie zum ersten Test `test/#` und grenzen Sie dann auf die echten Topics ein.

## Schritt 4: Eine Nachricht veröffentlichen

Geben Sie im Sendebereich ein Topic ein, wählen Sie QoS und retain, tippen Sie die Payload ein und veröffentlichen Sie:

- **QoS 0**: höchstens einmal, am schnellsten, Nachrichten können verloren gehen
- **QoS 1**: mindestens einmal, Duplikate möglich, die übliche Wahl für Gerätetelemetrie
- **QoS 2**: genau einmal, höchster Aufwand, für Befehle, die sich nicht wiederholen dürfen
- **retain**: Der Broker behält die letzte Nachricht und stellt sie neuen Abonnenten sofort zu

Abonnieren Sie vor dem Veröffentlichen, damit die Nachricht in Ihrer eigenen Nachrichtenansicht erscheint. Das Dropdown rechts neben dem Topic-Feld merkt sich aktuelle Topics zusammen mit QoS und retain.

## Schritt 5: Prüfen und speichern

Die Nachrichtenansicht kennzeichnet jeden Eintrag mit seinem Topic und markiert retained Nachrichten; ein Doppelklick auf ein Topic-Label kopiert das rohe Topic. Wechseln Sie die Seitenleiste auf **Themen**, um die in dieser Sitzung gesehenen Topics anzuzeigen, und klicken Sie dann auf ein Blatt, um den Strom auf genau dieses Topic zu filtern, oder auf einen Zweig, um nach Präfix zu filtern; **Alle Themen** hebt den Filter auf. Suchtreffer werden auch in jeder Blase hervorgehoben. Verbindungskonfigurationen werden automatisch gespeichert und stehen beim nächsten Start bereit.

Wenn das Veröffentlichen fehlschlägt, nennt die Benachrichtigung oben rechts das Ziel-Topic und den Grund (MQTT 5 unterscheidet Fälle wie „nicht autorisiert“); identische Benachrichtigungen werden einmal pro 3 Sekunden angezeigt, während das Protokoll weiterhin jeden Eintrag erfasst.

## Über TLS verbinden (optional)

Wenn der Broker Verschlüsselung verlangt, wählen Sie `mqtts://` (8883) oder `wss://` (8084) und legen Sie fest, wie das Zertifikat geprüft wird:

- **Systemstammzertifikate**: Der Broker verwendet ein Zertifikat einer öffentlichen CA
- **Benutzerdefinierte CA**: selbst aufgebaute CA oder private Kette als PEM-Datei
- **Prüfung überspringen**: nur für selbstsignierte Entwicklungszertifikate; der Datenverkehr bleibt verschlüsselt, die Identität wird aber nicht geprüft

Für gegenseitige Authentifizierung geben Sie zusätzlich ein Client-Zertifikat und einen privaten Schlüssel an (PEM, als Paar). Details finden Sie unter [MQTT-TLS-Konfiguration](/de/mqtt-tls) und [MQTT über TLS](/de/mqtt-client).

## Einen lokalen Broker starten

Wenn Sie noch keinen Broker haben, genügt Mosquitto, um den Ablauf zu prüfen. Erstellen Sie `mosquitto.conf`:

```ini
listener 1883
allow_anonymous true
```

Starten Sie ihn:

```bash
mosquitto -c mosquitto.conf -v
```

Verbinden Sie sich dann in NetAssistant mit `127.0.0.1:1883`, abonnieren Sie `test/#` und veröffentlichen Sie auf `test/hello`. Diese Konfiguration dient nur lokalen Tests; aktivieren Sie in der Produktion Authentifizierung und TLS.

## FAQ

### Was ist der Standardport für MQTT?

Einfaches MQTT nutzt standardmäßig Port 1883, TLS nutzt 8883, und MQTT over WebSocket verwendet üblicherweise 8083 (ws) oder 8084 (wss). Wählen Sie für TLS mqtts:// (8883) oder wss:// (8084), sonst schlägt der Handshake fehl; ws/wss verwenden außerdem einen konfigurierbaren Pfad (Standard /mqtt).

### Kann ich eine beliebige Client-ID verwenden?

Client-IDs müssen auf demselben Broker eindeutig sein. Wenn zwei Clients dieselbe ID verwenden, verdrängt die neuere Verbindung die ältere; beim Duplizieren einer Verbindung in NetAssistant wird automatisch eine neue Client-ID erzeugt.

### Warum erhalte ich nach dem Abonnieren keine Nachrichten?

Prüfen Sie, ob der Schalter des Abonnements aktiv ist, ob das Veröffentlichungs-Topic zum Topic-Filter passt und ob retain-, QoS-, ACL- und Sitzungseinstellungen korrekt sind. Die vollständige Checkliste finden Sie auf der Seite zur MQTT-Fehlersuche.

### Unterstützt NetAssistant MQTT over WebSocket?

Ja. Wählen Sie die Übertragung ws:// (8083) oder wss:// (8084) und legen Sie den WebSocket-Pfad fest (Standard /mqtt), zum Beispiel ws://broker.emqx.io:8083/mqtt. TLS und Client-Zertifikate funktionieren genauso wie bei mqtts://.

### Sollte ich MQTT 5.0 wählen?

Die meisten Broker funktionieren für Abonnieren und Veröffentlichen problemlos mit 3.1.1. Wählen Sie 5.0, wenn Sie Sitzungsablauf, Empfangsmaximum oder genauere Reason Codes benötigen; User Properties, Will Delay und Shared Subscriptions werden nicht bereitgestellt.

## Nächste Schritte

- Probleme mit Verbindung oder Abonnement: [MQTT-Fehlersuche](/de/mqtt-troubleshooting)
- Vollständige Funktionen und Einstellungen: [MQTT-Client](/de/mqtt-client)
- Unterschiede zu MQTTX: [MQTTX-Alternative im Vergleich](/de/comparison-mqttx)
- [NetAssistant herunterladen](/de/download)
