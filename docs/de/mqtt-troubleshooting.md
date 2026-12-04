---
title: MQTT-Fehlersuche – Verbindung, Abonnement und TLS
description: "MQTT-Probleme nach Symptom diagnostizieren: Verbindung abgelehnt, Authentifizierung fehlgeschlagen, keine Nachrichten nach dem Abonnieren, TLS-Handshake-Fehler, Zeichensalat, doppelte QoS-1-Nachrichten und Wiederverbindungsprobleme – mit Reason Codes und Lösungen."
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
            "name": "Was ist der häufigste Grund für eine abgelehnte MQTT-Verbindung?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Falscher Host oder Port, eine Nichtübereinstimmung von Übertragung und Port, eine doppelte Client-ID, falsche Zugangsdaten und fehlende ACL-Berechtigungen sind die üblichen Ursachen. CONNACK-Rückgabecodes aus 3.1.1 und Reason Codes aus 5.0 unterscheiden diese Fälle."
            }
          },
          {
            "@type": "Question",
            "name": "Warum erhalte ich nach dem Abonnieren keine Nachrichten?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Prüfen Sie, ob der Schalter des Abonnements aktiv ist, ob das Veröffentlichungs-Topic zum Topic-Filter passt und ob retain, QoS, die Veröffentlichungs-ACL und die Sitzungseinstellungen korrekt sind. Gleichen Sie mit einem anderen Client oder mosquitto_sub ab."
            }
          },
          {
            "@type": "Question",
            "name": "Wie behebe ich MQTT-TLS-Zertifikatsfehler?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Verwenden Sie eine benutzerdefinierte CA, wenn die Kette nicht vertrauenswürdig ist, verbinden Sie sich mit einem Hostnamen aus dem SAN des Zertifikats bei einer Nichtübereinstimmung, erneuern Sie abgelaufene Zertifikate und ergänzen Sie Client-Zertifikat und Schlüssel, wenn der Broker gegenseitige Authentifizierung verlangt. Das Überspringen der Prüfung ist nur für lokale Tests gedacht."
            }
          },
          {
            "@type": "Question",
            "name": "Wo sehe ich MQTT-5.0-Reason-Codes?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Abgelehnte Verbindungen, fehlgeschlagene Abonnements und vom Broker ausgelöste Trennungen zeigen den Reason Code und den Text des Brokers im Verbindungsstatus oder in der Benachrichtigung oben rechts. 3.1.1 liefert nur CONNACK-Rückgabecodes."
            }
          },
          {
            "@type": "Question",
            "name": "Warum liefert QoS 1 doppelte Nachrichten?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "QoS 1 bedeutet mindestens einmal: Erneute Übertragungen oder Wiederverbindungen können eine Nachricht zweimal zustellen, was das Protokoll erlaubt. Deduplizieren Sie in der Anwendung anhand der Nachrichten-ID oder eines fachlichen Schlüssels; nur QoS 2 garantiert genau eine Zustellung."
            }
          }
        ]
      }
---

# MQTT-Fehlersuche: Verbindungen, fehlende Nachrichten und TLS-Fehler

Die meisten MQTT-Fehler fallen in wenige Kategorien: Das Netzwerk ist nicht erreichbar, Zugangsdaten oder Berechtigungen sind falsch, das Topic passt nicht, oder die TLS-Einstellungen stimmen nicht überein. Arbeiten Sie die folgenden Symptome durch – jeder Abschnitt nennt Ursache und Maßnahme. Wenn Sie nicht wissen, wo Sie anfangen sollen, führen Sie zuerst die drei Prüfungen aus.

## Drei Schnellprüfungen

1. **Ist der Port erreichbar?** Führen Sie unter Windows `Test-NetConnection broker.example.com -Port 1883` aus; unter macOS oder Linux `nc -vz broker.example.com 1883`. Timeouts deuten meist auf Netzwerk-, VPN-, Firewall- oder Cloud-Sicherheitsgruppen-Probleme hin.
2. **Passen Host, Port und Übertragung zusammen?** 1883 ist mqtt://, 8883 ist mqtts://, 8083 ist ws:// und 8084 ist wss://. mqtt:// oder ws:// auf 8883/8084 sowie mqtts:// oder wss:// auf 1883/8083 lassen den Handshake scheitern. Prüfen Sie bei `ws://` und `wss://` außerdem, ob der WebSocket-Pfad zum Broker passt (Standard `/mqtt`). Ein eigenständiger WebSocket-Protokoll-Client wird weiterhin nicht bereitgestellt.
3. **Sind Client-ID und Zugangsdaten korrekt?** Client-IDs müssen pro Broker eindeutig sein; eine wiederverwendete ID verdrängt die vorherige Verbindung. Falsche Zugangsdaten oder eine ACL-Ablehnung zeigen sich im CONNACK-Rückgabecode.

> Wenn nur Ihr Rechner keine Verbindung bekommt, prüfen Sie zuerst Firmennetze, Proxys, VPNs und IP-Allowlists der Cloud.

## Verbindung abgelehnt oder kommt nie zustande

| Symptom / Code | Wahrscheinliche Ursache | Maßnahme |
| ---- | ---- | ---- |
| Connection refused | Broker läuft nicht, falscher Port, Firewall | Broker-Prozess und Listening-Port prüfen; 127.0.0.1 oder eine interne Adresse testen |
| Timeout | Netzwerk, VPN, Sicherheitsgruppe, IP-Allowlist | Führen Sie die Portprüfung oben aus und prüfen Sie dann die Cloud-Zugriffsregeln |
| 3.1.1 Code 1 / 5.0 `0x84` | Der Broker unterstützt die gewählte Protokollversion nicht | Wechseln Sie von 5.0 zu 3.1.1 oder aktualisieren Sie den Broker |
| 3.1.1 Code 2 / 5.0 `0x85` | Client-ID leer, zu lang, ungültig oder doppelt | Verwenden Sie eine eindeutige Client-ID; das Duplizieren einer Verbindung sollte eine neue erzeugen |
| 3.1.1 Code 3 / 5.0 `0x88` | Broker nicht verfügbar, überlastet oder in Wartung | Broker-Protokolle und Ressourcen prüfen, später erneut versuchen |
| 3.1.1 Code 4 / 5.0 `0x86` | Falscher Benutzername oder falsches Passwort | Zugangsdaten erneut prüfen, einschließlich Leerzeichen und Sonderzeichen |
| 3.1.1 Code 5 / 5.0 `0x87` | Nicht autorisiert; die ACL blockiert diesen Benutzer | Fügen Sie die erforderliche ACL oder Berechtigungsrichtlinie im Broker oder in der Cloud-Plattform hinzu |
| 5.0 `0x89` / `0x8A` / `0x9F` | Server ausgelastet, Client gesperrt, Verbindungsrate überschritten | Verlangsamen Sie Wiederverbindungen und bitten Sie den Broker-Administrator, den Client zu entsperren |

Reason Codes aus 5.0 erscheinen im Verbindungsstatus oder in der Benachrichtigung. 3.1.1 ist weniger genau, prüfen Sie daher die Broker-Protokolle. Vermeiden Sie schnelle Wiederverbindungsschleifen; manche Broker sperren Clients, die die Verbindungsrate überschreiten.

## TLS-Handshake-Fehler

| Meldung | Ursache | Maßnahme |
| ---- | ---- | ---- |
| certificate verify failed / unknown CA | Nicht vertrauenswürdige Kette, häufig bei privater CA | Wählen Sie **Benutzerdefinierte CA** und verweisen Sie auf die CA-PEM-Datei |
| hostname mismatch | Der verbundene Host steht nicht im SAN des Zertifikats | Verbinden Sie sich mit einem Namen aus dem Zertifikat, oder stellen Sie es für diese Adresse neu aus |
| certificate expired | Abgelaufenes Zertifikat | Erneuern Sie das Broker-Zertifikat; überspringen Sie die Prüfung für lokale Tests vorübergehend |
| Broker requires a client certificate | Gegenseitige Authentifizierung ist aktiviert | Stellen Sie Client-Zertifikat und privaten Schlüssel (PEM) als Paar bereit |
| handshake failure / no response | Übertragung und Port passen nicht, falscher WebSocket-Pfad oder ALPN-Anforderungen | Nutzen Sie mqtts:// (8883) oder wss:// (8084) für TLS und mqtt:// (1883) oder ws:// (8083) für Klartext; passen Sie den WebSocket-Pfad an; tragen Sie ALPN ein, wenn der Broker es verlangt |

**Prüfung überspringen** überspringt nur die Identitätsprüfung; der Datenverkehr bleibt verschlüsselt. Gedacht ist dies für selbstsignierte Entwicklungszertifikate, nicht für die Produktion.

## Fehlgeschlagene Abonnements

Nachdem Sie den Schalter eines Abonnements aktiviert haben, wartet NetAssistant auf die Bestätigung des Brokers (SUBACK). Ein Fehler oder ein Timeout nach 10 Sekunden schaltet den Eintrag mit einer Begründung aus:

- **5.0 `0x87` not authorized**: Die ACL erlaubt dieses Topic nicht; prüfen Sie die Berechtigungsrichtlinie des Brokers oder der Cloud
- **5.0 `0x8F` invalid topic filter**: Die Wildcard-Syntax ist falsch; `#` muss am Ende stehen und `+` eine ganze Ebene ausfüllen
- **5.0 `0x97` quota exceeded**: Zu viele Abonnements; entfernen Sie ungenutzte Einträge
- **3.1.1 abgelehnt**: Meist nur ein Fehlerergebnis; prüfen Sie die Broker-Protokolle für die ACL-Entscheidung
- **Keine Antwort nach 10 Sekunden**: Broker blockiert, Netzwerk unterbrochen oder Verbindung verloren; prüfen Sie zuerst den Verbindungsstatus

Shared Subscriptions (`$share/...`) und Subscription Identifiers aus 5.0 werden nicht unterstützt, daher schlagen solche Topics beim Abonnieren fehl. System-Topics, die mit `$` beginnen, müssen ausdrücklich abonniert werden; `#` passt nicht auf sie.

## Abonniert, aber es kommen keine Nachrichten

Prüfen Sie in dieser Reihenfolge:

1. **Ist der Schalter des Abonnements aktiv?** Der Aus-Zustand wird gespeichert und übersteht Neustarts und Wiederverbindungen.
2. **Passt das Topic tatsächlich?** `sensor/1/temp` passt auf `sensor/+/temp`, aber nicht auf `sensor/temp`; nutzen Sie `sensor/#` für mehrere Ebenen.
3. **Wurde die Nachricht veröffentlicht, bevor Sie abonniert haben?** Normale Nachrichten werden nicht erneut zugestellt; nur eine retained Veröffentlichung erreicht neue Abonnenten.
4. **Entspricht retain Ihren Erwartungen?** Ohne retain behält der Broker nichts; eine leere Payload löscht eine retained Nachricht.
5. **QoS und Sitzungen**: QoS 0 kann bei Netzwerkstörungen verloren gehen; Offline-Nachrichten erfordern eine persistente Sitzung (Clean Session aus in 3.1.1 oder Clean Start aus mit positivem Sitzungsablauf in 5.0).
6. **Erlaubt die ACL nur das Abonnieren?** Manche Broker beschränken Veröffentlichen und Abonnieren getrennt, sodass eine abgelehnte Veröffentlichung nichts bei Abonnenten ankommen lässt.
7. **Regeln auf Brokerseite**: Bridging, Topic-Umschreibung und Modelltransformationen der Cloud-Plattform können das Topic ändern.

Gleichen Sie mit einem anderen Client oder mit `mosquitto_sub -h <broker> -t 'test/#' -v` ab, während Sie aus NetAssistant veröffentlichen. Empfängt die CLI die Nachricht, liegt das Problem in den lokalen Abonnementeinstellungen; andernfalls prüfen Sie Broker, Publisher oder ACL.

## Fehlgeschlagene Veröffentlichungen

Unter MQTT 5 meldet eine vom Broker abgelehnte QoS-1/2-Veröffentlichung einen Reason Code:

- `0x87` not authorized: Die Veröffentlichungs-ACL blockiert dieses Topic
- `0x90` invalid topic: Leer, enthält Wildcards oder ist zu lang
- `0x97` quota exceeded: Limit für laufende Nachrichten oder Warteschlange erreicht
- `0x99` payload format invalid: Der Broker hat ein Payload-Format deklariert und der Inhalt passt nicht
- `0x9A` / `0x9B`: Der Broker unterstützt retain oder diese QoS nicht

PUBACK in 3.1.1 trägt keinen Reason Code, daher werden nur lokale Sendefehler gemeldet; prüfen Sie die Broker-Protokolle. QoS 0 hat überhaupt keine Bestätigung, sodass nur lokale Zustellfehler gemeldet werden. Beim häufigen Veröffentlichen auf dasselbe Topic werden identische Benachrichtigungen einmal pro 3 Sekunden angezeigt, das Nachrichtenprotokoll erfasst jedoch jeden Eintrag – nutzen Sie beim Debuggen das Protokoll.

## Fehlerhafter Nicht-ASCII-Text

MQTT-Payloads sind Byteströme. Der Textmodus von NetAssistant dekodiert als UTF-8, daher erscheint Text, der in GBK oder einer anderen Kodierung gesendet wurde, als Zeichensalat:

- Wechseln Sie die Empfangsansicht auf Hex und dekodieren Sie die Bytes mit der Kodierung des Senders
- Legen Sie beim Sender UTF-8 einheitlich fest und prüfen Sie die Kodierung der JSON-Serialisierung
- Topics müssen laut Protokoll UTF-8 sein; ein fehlerhaftes Topic bedeutet, dass der Publisher bereits falsch arbeitet

## Doppelte QoS-1-Nachrichten

QoS 1 bedeutet mindestens einmal: Erneute Übertragungen oder Wiederverbindungen können eine Nachricht zweimal zustellen, was das Protokoll erlaubt. Deduplizieren Sie in der Anwendung anhand der Nachrichten-ID, Zeitstempel plus fachlichem Schlüssel oder einer Idempotenz-Tabelle. Wenn Duplikate unzumutbar sind, nutzen Sie QoS 2 – zu höheren Kosten.

## Abonnements verschwinden oder sehen nach Wiederverbindung falsch aus

- Nur Abonnements, die aktiviert waren, werden wiederhergestellt; manuell deaktivierte Einträge bleiben aus
- Bei einer persistenten Sitzung hält der Broker das Abonnement weiterhin, daher werden Sie bei einem Offline-Abbestellen aufgefordert, sich zuerst zu verbinden
- Clean Session / Clean Start auf true löscht die Sitzung und Offline-Nachrichten
- Das Duplizieren einer Verbindung erzeugt eine neue Client-ID, sodass der vorherige Sitzungszustand nicht übernommen wird

## Last-Will-Nachricht kommt nicht an

Der Last Will wird vom Broker nur bei einer abnormalen Trennung veröffentlicht, etwa einem Netzausfall oder einem Keep-Alive-Timeout. Ein Klick auf Trennen ist eine saubere Trennung und löst ihn nicht aus. Prüfen Sie außerdem die Veröffentlichungsberechtigung für das Will-Topic und ob ein Abonnementfilter darauf passt. MQTT 5.0 Will Delay wird nicht unterstützt.

## Wenn es weiterhin klemmt

Sammeln Sie vor einer Support-Anfrage Folgendes:

- Broker-Host, Port, Protokollversion und Übertragung (mqtt://, mqtts://, ws:// oder wss://)
- Die vollständige Fehlermeldung oder den Reason Code (ein Screenshot genügt)
- Client-ID, Benutzername (niemals das Passwort), Abonnement-Topic und Veröffentlichungs-Topic
- QoS und retain, die beim Veröffentlichen verwendet wurden
- Broker-Protokolle und einen Abgleich mit `mosquitto_sub` oder einem anderen Client

Eröffnen Sie ein Issue auf [GitHub Issues](https://github.com/SunJary/NetAssistant/issues) und schwärzen Sie Passwörter, private Schlüssel und interne Adressen.

## FAQ

### Was ist der häufigste Grund für eine abgelehnte MQTT-Verbindung?

Falscher Host oder Port, eine Nichtübereinstimmung von Übertragung und Port, eine doppelte Client-ID, falsche Zugangsdaten und fehlende ACL-Berechtigungen sind die üblichen Ursachen. CONNACK-Rückgabecodes aus 3.1.1 und Reason Codes aus 5.0 unterscheiden diese Fälle.

### Warum erhalte ich nach dem Abonnieren keine Nachrichten?

Prüfen Sie, ob der Schalter des Abonnements aktiv ist, ob das Veröffentlichungs-Topic zum Topic-Filter passt und ob retain, QoS, die Veröffentlichungs-ACL und die Sitzungseinstellungen korrekt sind. Gleichen Sie mit einem anderen Client oder mosquitto_sub ab.

### Wie behebe ich MQTT-TLS-Zertifikatsfehler?

Verwenden Sie eine benutzerdefinierte CA, wenn die Kette nicht vertrauenswürdig ist, verbinden Sie sich mit einem Hostnamen aus dem SAN des Zertifikats bei einer Nichtübereinstimmung, erneuern Sie abgelaufene Zertifikate und ergänzen Sie Client-Zertifikat und Schlüssel, wenn der Broker gegenseitige Authentifizierung verlangt. Das Überspringen der Prüfung ist nur für lokale Tests gedacht.

### Wo sehe ich MQTT-5.0-Reason-Codes?

Abgelehnte Verbindungen, fehlgeschlagene Abonnements und vom Broker ausgelöste Trennungen zeigen den Reason Code und den Text des Brokers im Verbindungsstatus oder in der Benachrichtigung oben rechts. 3.1.1 liefert nur CONNACK-Rückgabecodes.

### Warum liefert QoS 1 doppelte Nachrichten?

QoS 1 bedeutet mindestens einmal: Erneute Übertragungen oder Wiederverbindungen können eine Nachricht zweimal zustellen, was das Protokoll erlaubt. Deduplizieren Sie in der Anwendung anhand der Nachrichten-ID oder eines fachlichen Schlüssels; nur QoS 2 garantiert genau eine Zustellung.

## Verwandte Seiten

- Von Anfang an beginnen: [MQTT-Anleitung](/de/guide/mqtt)
- Funktionen und Einstellungen: [MQTT-Client](/de/mqtt-client)
- Unterschiede zu MQTTX: [MQTTX-Alternative im Vergleich](/de/comparison-mqttx)
- QoS, retain und Last Will prüfen: [MQTT-Testszenarien](/de/mqtt-testing)
- [NetAssistant herunterladen](/de/download)
