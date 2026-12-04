---
title: MQTT-Testtool – QoS, retain, Last Will und Wildcards
description: Ein MQTT-Testtool für QoS 0/1/2, retain und Löschen, Last Will, Wildcard-Abonnements, ACL-Prüfungen und automatische Antwort – mit dem klaren Hinweis, dass MQTT-Lasttests nicht unterstützt werden.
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
            "name": "Wie teste ich eine MQTT-Last-Will-Nachricht?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Konfigurieren Sie Will-Topic, Payload, QoS und retain unter Weitere Einstellungen, verbinden Sie sich, abonnieren Sie das Topic mit einem anderen Client und beenden Sie den Prozess hart oder trennen Sie das Netzwerk, um die Verbindung abnormal zu unterbrechen. Ein Klick auf Trennen ist eine normale Trennung und löst den Last Will nicht aus."
            }
          },
          {
            "@type": "Question",
            "name": "Wie lösche ich eine retained Nachricht?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Veröffentlichen Sie eine leere Payload mit aktiviertem retain auf dasselbe Topic; der Broker entfernt die retained Nachricht für dieses Topic, und neue Abonnenten erhalten sie nicht mehr."
            }
          },
          {
            "@type": "Question",
            "name": "Warum liefert QoS 1 doppelte Nachrichten?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "QoS 1 bedeutet mindestens einmal, daher können erneute Übertragungen oder Wiederverbindungen eine Nachricht zweimal zustellen. Deduplizieren Sie in der Anwendung anhand der Nachrichten-ID oder eines fachlichen Schlüssels; nur QoS 2 garantiert genau eine Zustellung."
            }
          },
          {
            "@type": "Question",
            "name": "Warum erhalte ich mit einem Wildcard-Abonnement keine Nachrichten?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Häufige Ursachen sind ein Topic, das nicht zu den Ebenen des Filters passt, ein nicht an letzter Stelle stehendes #, ein +, das keine ganze Ebene ausfüllt, oder ein Abonnement eines $-System-Topics ohne ausdrückliches Topic-Abonnement."
            }
          },
          {
            "@type": "Question",
            "name": "Kann ich MQTT-Lasttests durchführen?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Die Lasttests von NetAssistant gelten nur für TCP/UDP und bieten keine MQTT-Lasttests. Für MQTT-Nebenläufigkeits- und Durchsatztests verwenden Sie spezialisierte Tools wie MQTTX Bench oder emqtt_bench."
            }
          }
        ]
      }
---

# MQTT-Testtool: QoS, retain, Last Will und Wildcards prüfen

Was Sie bei der Integration wirklich bestätigen müssen, ist selten „kann es sich verbinden“, sondern „gehen Nachrichten verloren, werden sie doppelt zugestellt, lassen sie sich nach einer Offline-Phase wiederherstellen, und werden Berechtigungen durchgesetzt“. Die folgenden Szenarien lassen sich alle mit zwei NetAssistant-Verbindungen durchführen (eine abonniert, eine veröffentlicht) – ohne zusätzliche Skripte.

## Bevor Sie beginnen

- Ein funktionierender Broker; lokales Mosquitto genügt. Zur Einrichtung siehe [die MQTT-Anleitung](/de/guide/mqtt)
- Zwei MQTT-Verbindungen: eine abonniert das Ziel-Topic, eine veröffentlicht
- Für die Beobachtung von Offline-Verhalten nutzen Sie eine feste Client-ID und achten auf Clean Session / Clean Start

## QoS 0/1/2 prüfen

| QoS | Semantik | Worauf achten |
| ---- | ---- | ---- |
| 0 | Höchstens einmal | Am schnellsten gesendet; bei instabilem Netz können Nachrichten verloren gehen, ohne Broker-Bestätigung |
| 1 | Mindestens einmal | Duplikate möglich; Trennen und Wiederverbinden ist ein guter Weg, erneute Zustellung und Duplikate zu beobachten |
| 2 | Genau einmal | Höchster Aufwand; sollte unter normalen Bedingungen nicht duplizieren |

Testmethode: Abonnieren Sie `test/qos/#`, veröffentlichen Sie dieselbe Payload mit QoS 0/1/2 und vergleichen Sie Nachrichtenzahl und Zeitpunkt. Duplikate bei QoS 1 sind vom Protokoll erlaubtes Verhalten und kein Client-Fehler; deduplizieren Sie bei Bedarf auf der fachlichen Seite.

Unter 5.0 zeigt eine abgelehnte Veröffentlichung den Reason Code in der Benachrichtigung, etwa `0x87` not authorized oder `0x97` quota exceeded; unter 3.1.1 sehen Sie nur einen lokalen Sendefehler und müssen die Broker-Protokolle prüfen.

## retain testen

1. Veröffentlichen Sie eine Nachricht auf `test/retain` mit aktiviertem **retain**
2. Öffnen Sie eine neue Verbindung und abonnieren Sie `test/retain`; die letzte retained Nachricht sollte sofort ankommen
3. Veröffentlichen Sie eine leere Payload mit aktiviertem retain, um die retained Nachricht für dieses Topic zu löschen
4. Abonnieren Sie erneut aus einer neuen Verbindung und bestätigen Sie, dass nichts ankommt

Hinweis: retain ist Broker-Verhalten. Manche Broker oder Cloud-Plattformen deaktivieren es, und eine Veröffentlichung kann `0x9A` (retain nicht unterstützt) zurückgeben.

## Last Will testen

1. Aktivieren Sie in **Weitere Einstellungen** der Verbindung den Last Will und tragen Sie Topic, Payload, QoS und retain ein
2. Abonnieren Sie das Will-Topic aus einer anderen Verbindung
3. Beenden Sie nach dem Verbinden den NetAssistant-Prozess hart, oder trennen Sie das Netzwerk und warten Sie auf den Keep-Alive-Timeout
4. Der Abonnent sollte die Last-Will-Nachricht erhalten

Ein Klick auf „Trennen“ ist eine normale Trennung und löst den Last Will nicht aus. NetAssistant unterstützt 5.0 Will Delay nicht; der Last Will wird veröffentlicht, sobald der Broker die abnormale Trennung erkennt. Kommt er nicht an, prüfen Sie die Veröffentlichungsberechtigung für das Will-Topic und den Abonnementfilter.

## Wildcards und System-Topics

| Filter | Passt auf | Passt nicht auf |
| ---- | ---- | ---- |
| `device/+/status` | `device/1/status` | `device/1/2/status`, `device/status` |
| `device/#` | `device`, `device/1/status` | System-Topics, die mit `$` beginnen |
| `$SYS/#` | `$SYS/broker/uptime` und ähnliche | Normale fachliche Topics |

`#` muss am Ende stehen, und `+` muss eine ganze Ebene ausfüllen. Shared Subscriptions `$share/group/topic` werden nicht unterstützt, und das Abonnieren schlägt fehl.

## ACL- und Berechtigungstests

Prüfen Sie mit einem eingeschränkten Konto Verbinden, Abonnieren und Veröffentlichen getrennt:

- Verbindung abgelehnt: 5.0 liefert `0x87`, 3.1.1 Code 5
- Abonnement abgelehnt: 5.0 SUBACK `0x87`; der Schalter des Abonnements schaltet sich mit einer Meldung automatisch aus
- Veröffentlichung abgelehnt: 5.0 PUBACK `0x87`; die Benachrichtigung oben rechts zeigt Topic und Grund

Eine ACL, die Abonnieren erlaubt, aber Veröffentlichen nicht, lässt den Abonnenten nichts empfangen; prüfen Sie bei der Fehlersuche zuerst, ob das Veröffentlichen gelingt.

## Offline-Nachrichten und Sitzungen

- 3.1.1: Clean Session ausschalten, feste Client-ID verwenden, mit QoS 1 abonnieren, trennen, veröffentlichen und erneut verbinden, um die erneute Zustellung zu beobachten
- 5.0: Clean Start ausschalten, den Sitzungsablauf auf einen positiven Wert setzen (zum Beispiel 300 Sekunden) und denselben Ablauf verfolgen
- Bei aktivem Clean Session / Clean Start wird die Sitzung beim Trennen gelöscht, und Offline-Nachrichten werden nicht erneut zugestellt

Broker haben eigene Grenzen für Länge und Ablauf Offline-Warteschlangen; das Ergebnis hängt von der Broker-Konfiguration ab.

## Automatische Antwort und periodisches Senden

- **Automatische Antwort**: Die Antwort wird zurück auf das Topic veröffentlicht, auf dem die Nachricht eingegangen ist – praktisch, um ein Gerät zu simulieren, das Plattformbefehle beantwortet
- **Periodisches Senden**: Sendet im Intervall auf dem aktuellen Veröffentlichungs-Topic – praktisch, um Heartbeats oder periodische Meldungen zu simulieren

Beides nutzt die vorhandenen Debugging-Funktionen und fügt kein Scripting hinzu. Vermeiden Sie beim Testen der automatischen Antwort eine Schleife, in der die Antwort erneut zur Regel passt; verengen Sie die Regel oder senken Sie die Frequenz.

## Lasttests werden nicht unterstützt

MQTT-Lasttests werden nicht unterstützt: Die Lasttest-Engine gilt nur für TCP/UDP, und der MQTT-Modus bietet keine Lasttests für Verbindungsanzahl, Durchsatz oder Latenz. Nutzen Sie für MQTT-Lasttests MQTTX Bench, emqtt_bench oder ähnliche Tools; dieses Tool eignet sich besser für funktionale Prüfungen und die Beobachtung des Verhaltens einer einzelnen Verbindung.

## FAQ

### Wie teste ich eine MQTT-Last-Will-Nachricht?

Konfigurieren Sie Will-Topic, Payload, QoS und retain unter Weitere Einstellungen, verbinden Sie sich, abonnieren Sie das Topic mit einem anderen Client und beenden Sie den Prozess hart oder trennen Sie das Netzwerk, um die Verbindung abnormal zu unterbrechen. Ein Klick auf Trennen ist eine normale Trennung und löst den Last Will nicht aus.

### Wie lösche ich eine retained Nachricht?

Veröffentlichen Sie eine leere Payload mit aktiviertem retain auf dasselbe Topic; der Broker entfernt die retained Nachricht für dieses Topic, und neue Abonnenten erhalten sie nicht mehr.

### Warum liefert QoS 1 doppelte Nachrichten?

QoS 1 bedeutet mindestens einmal, daher können erneute Übertragungen oder Wiederverbindungen eine Nachricht zweimal zustellen. Deduplizieren Sie in der Anwendung anhand der Nachrichten-ID oder eines fachlichen Schlüssels; nur QoS 2 garantiert genau eine Zustellung.

### Warum erhalte ich mit einem Wildcard-Abonnement keine Nachrichten?

Häufige Ursachen sind ein Topic, das nicht zu den Ebenen des Filters passt, ein nicht an letzter Stelle stehendes #, ein +, das keine ganze Ebene ausfüllt, oder ein Abonnement eines $-System-Topics ohne ausdrückliches Topic-Abonnement.

### Kann ich MQTT-Lasttests durchführen?

Die Lasttests von NetAssistant gelten nur für TCP/UDP und bieten keine MQTT-Lasttests. Für MQTT-Nebenläufigkeits- und Durchsatztests verwenden Sie spezialisierte Tools wie MQTTX Bench oder emqtt_bench.

## Verwandte Seiten

- Parameter und Oberfläche: [MQTT-Client](/de/mqtt-client)
- Fehlerursachen und Reason Codes: [MQTT-Fehlersuche](/de/mqtt-troubleshooting)
- 5.0-Sitzungen und Reason Codes: [MQTT-5.0-Client](/de/mqtt-5)
- [NetAssistant herunterladen](/de/download)
