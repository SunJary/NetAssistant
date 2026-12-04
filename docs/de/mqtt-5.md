---
title: "MQTT-5.0-Client: Sitzungsablauf, Reason Codes, 3.1.1"
description: "Was NetAssistant in MQTT 5.0 abdeckt: Clean Start, Sitzungsablauf, Empfangsmaximum und Reason Codes, die Unterschiede zu 3.1.1 und welche Funktionen fehlen."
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
            "name": "Unterstützt NetAssistant die vollständige MQTT-5.0-Spezifikation?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Es deckt die Grundlagen ab: Umschalten der Protokollversion, Clean Start, Sitzungsablauf, Empfangsmaximum sowie Reason Codes beim Verbinden, Abonnieren, Veröffentlichen und Trennen. Erweiterte Funktionen wie User Properties, Will Delay, Subscription Identifiers und Shared Subscriptions werden nicht bereitgestellt."
            }
          },
          {
            "@type": "Question",
            "name": "Sollte ich 5.0 oder 3.1.1 wählen?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Wählen Sie 5.0, wenn der Broker es unterstützt und Sie Sitzungsablauf oder genauere Reason Codes benötigen; wählen Sie 3.1.1 für ältere Geräte und Broker oder für einfaches Veröffentlichen und Abonnieren, wo das Verhalten schlichter ist."
            }
          },
          {
            "@type": "Question",
            "name": "Welchen Wert sollte der Sitzungsablauf haben?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "0 beendet die Sitzung beim Trennen; eine positive Sekundenzahl lässt den Broker die Sitzung und Offline-Nachrichten so lange behalten. Für Offline-Nachrichtentests deaktivieren Sie Clean Start und setzen einen positiven Ablauf."
            }
          },
          {
            "@type": "Question",
            "name": "Wofür ist das Empfangsmaximum?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Es begrenzt, wie viele QoS-1/2-Nachrichten der Broker gleichzeitig zustellen darf, damit Geräte oder Clients nicht von laufenden Nachrichten überlastet werden. Lassen Sie das Feld leer, um die Eigenschaft auszulassen und dem Broker seinen Standard zu überlassen."
            }
          },
          {
            "@type": "Question",
            "name": "Wo sehe ich den Reason Code für ein fehlgeschlagenes MQTT-5.0-Abonnement?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Der Schalter des Abonnements wartet auf die Bestätigung des Brokers; bei einem Fehler zeigen Benachrichtigungen und Protokolle den SUBACK-Reason-Code, etwa 0x87 not authorized, 0x8F invalid filter oder 0x97 quota exceeded."
            }
          }
        ]
      }
---

# MQTT-5.0-Client: Sitzungen, Reason Codes und Unterschiede zu 3.1.1

MQTT 5.0 ist nicht nur eine größere Versionsnummer: Es schreibt die Gründe für abgelehnte Verbindungen, fehlgeschlagene Abonnements und zurückgewiesene Veröffentlichungen direkt ins Protokoll und ergänzt Sitzungsablauf sowie Flusskontrolle. Die 5.0-Implementierung von NetAssistant konzentriert sich auf das, was beim Debuggen am meisten hilft – lesbare Fehlergründe und kontrollierbare Offline-Sitzungen –, ohne den schlanken Fußabdruck aufzugeben.

## Was 5.0 löst

- **Lesbare Fehlergründe**: Der Broker liefert einen konkreten Reason Code, wenn er eine Verbindung, ein Abonnement oder eine Veröffentlichung ablehnt, statt nur eines nackten „failed“
- **Kontrollierbare Sitzungen**: Der Sitzungsablauf bestimmt, wie lange der Broker die Sitzung und Offline-Nachrichten nach einer Trennung behält
- **Einstellbare Flusskontrolle**: Das Empfangsmaximum begrenzt, wie viele QoS-1/2-Nachrichten gleichzeitig unterwegs sein dürfen
- **Umschaltbare Versionen**: Dieselbe Verbindungskonfiguration lässt sich zwischen 3.1.1 und 5.0 umstellen, um das Verhalten des Brokers zu vergleichen

## Unterstützte Funktionen

| Funktion | NetAssistant 5.0 | Hinweise |
| ---- | ---- | ---- |
| Clean Start | Unterstützt | Nutzt den Schalter Sitzung bereinigen (Clean Session) im Verbindungsformular; Clean Start wird erzwungen, wenn die Client-ID leer ist |
| Sitzungsablauf | Unterstützt | In Sekunden; bei leerem Feld ausgelassen; 0 beendet beim Trennen |
| Empfangsmaximum | Unterstützt | 1–65535; bei leerem Feld ausgelassen |
| Connect-Reason-Codes | Unterstützt | Zeigt Reason Code und Reason-String des Brokers, wenn CONNACK abgelehnt wird |
| Subscribe-Reason-Codes | Unterstützt | Zeigt den genauen Reason Code, wenn SUBACK fehlschlägt |
| Publish-Reason-Codes | Unterstützt | Fehlergründe in PUBACK / PUBREC für QoS 1/2 |
| Disconnect-Gründe | Unterstützt | Zeigt den Grund, wenn der Broker DISCONNECT sendet |
| QoS / retain / Last Will | Unterstützt | Gleiches Verhalten wie 3.1.1 |

## Erweiterte Funktionen, die nicht bereitgestellt werden

Die aktuelle Version bietet Folgendes nicht; nutzen Sie MQTTX oder eine andere vollständige Implementierung, wenn Sie es benötigen:

- User Properties
- Will Delay
- Subscription Identifiers
- Shared Subscriptions (`$share/...`)
- Weitere erweiterte 5.0-Funktionen wie Topic Aliases

## Unterschiede zu 3.1.1

| Kriterium | MQTT 3.1.1 | MQTT 5.0 |
| ---- | ---- | ---- |
| Verbindung abgelehnt | CONNACK-Rückgabecode 1–5 | Reason Code, z. B. `0x86` falsche Zugangsdaten, `0x87` nicht autorisiert |
| Abonnement fehlgeschlagen | Nur Ablehnung | SUBACK-Reason-Code, der Berechtigungen, Filter und Kontingent unterscheidet |
| Veröffentlichung fehlgeschlagen | PUBACK trägt keinen Reason Code | Kann einen Reason Code tragen, um ACL- und Topic-Probleme einzugrenzen |
| Sitzungsablauf | Nicht verfügbar | 0 oder eine positive Sekundenzahl |
| Empfangsmaximum | Nicht verfügbar | 1–65535, optional |
| Vom Broker ausgelöste Trennung | Meist eine einfache Trennung | Kann Reason Code und Reason-String tragen |

## Clean Start und Sitzungsablauf

- **Clean Start an**: Jede Verbindung erzeugt eine neue Sitzung, und der Broker verwirft die alte Sitzung samt Offline-Nachrichten
- **Clean Start aus + Sitzungsablauf 0**: Der Zustand bleibt während der Verbindung erhalten und wird beim Trennen gelöscht
- **Clean Start aus + Sitzungsablauf > 0**: Der Broker behält Abonnements und Offline-Nachrichten bis zum Ablauf, sodass eine Wiederverbindung die Zustellung fortsetzt

Um Offline-Nachrichten zu testen, schalten Sie zuerst Clean Session (also Clean Start) aus, setzen den Sitzungsablauf auf 300 Sekunden, abonnieren mit QoS 1 und trennen die Verbindung; veröffentlichen Sie dann auf dieses Topic und verbinden Sie sich erneut, um zu sehen, ob die Nachrichten zugestellt werden. Broker implementieren Offline-Warteschlangen unterschiedlich und begrenzen sie unterschiedlich – maßgeblich ist das Verhalten Ihres Brokers.

Wenn die Client-ID leer ist, erzwingt 5.0 einen Clean Start, und der Sitzungsablauf hat keine Wirkung; für eine persistente Sitzung tragen Sie eine feste, eindeutige Client-ID ein.

## Empfangsmaximum einstellen

Das Empfangsmaximum teilt dem Broker mit, „wie viele laufende QoS-1/2-Nachrichten ich gleichzeitig verarbeiten kann“. Leer lassen ist der Standard; setzen Sie es auf leistungsschwachen Geräten, in schwachen Netzen oder wenn Sie Bursts begrenzen möchten:

- Wenig Gerätespeicher: 10–50 setzen, um das gleichzeitige Zustellvolumen zu senken
- Normales Desktop-Debugging: leer lassen und den Broker-Standard nutzen
- Untersuchung von Nachrichtenstaustaus: vorübergehend einen kleinen Wert setzen und beobachten, ob der Broker innerhalb dieses Fensters zustellt

## Reason-Code-Kurzreferenz

| Reason Code | Bedeutung | Typisches Szenario |
| ---- | ---- | ---- |
| `0x84` | Nicht unterstützte Protokollversion | Der Broker unterstützt 5.0 nicht |
| `0x85` | Client-ID ungültig | Leer, zu lang oder mit ungültigen Zeichen |
| `0x86` | Falscher Benutzername oder falsches Passwort | Falsche Zugangsdaten |
| `0x87` | Nicht autorisiert | Die ACL erlaubt Verbinden, Abonnieren oder Veröffentlichen nicht |
| `0x88` | Server nicht verfügbar | Wartung oder Überlastung |
| `0x89` | Server ausgelastet | Erneut versuchen oder drosseln |
| `0x8A` | Gesperrt | Administrator kontaktieren |
| `0x8F` | Topic-Filter ungültig | Fehlerhafte Wildcard-Syntax |
| `0x90` | Topic-Name ungültig | Das Veröffentlichungs-Topic ist leer oder enthält Wildcards |
| `0x97` | Kontingent überschritten | Zu viele Abonnements oder laufende Nachrichten |
| `0x99` | Payload-Format ungültig | Der Broker hat eine Payload-Validierung deklariert |
| `0x9F` | Verbindungsrate überschritten | Zu schnelles Wiederverbinden |

Vollständige Fehlersuche-Schritte finden Sie unter [MQTT-Fehlersuche](/de/mqtt-troubleshooting).

## Wann 5.0 wählen

- Sie müssen Autorisierungsfehler, ungültige Topics, Kontingentgrenzen und andere konkrete Ursachen unterscheiden
- Sie möchten Offline-Nachrichten und Sitzungsablauf testen
- Sie möchten das gleichzeitige Zustellvolumen des Brokers begrenzen
- Broker und Cloud-Plattform unterstützen 5.0 ausdrücklich

Für grundlegendes Debugging von Abonnieren, Veröffentlichen und TLS reicht 3.1.1 vollkommen aus, mit einfacheren Protokollen und breiterer Kompatibilität.

## FAQ

### Unterstützt NetAssistant die vollständige MQTT-5.0-Spezifikation?

Es deckt die Grundlagen ab: Umschalten der Protokollversion, Clean Start, Sitzungsablauf, Empfangsmaximum sowie Reason Codes beim Verbinden, Abonnieren, Veröffentlichen und Trennen. Erweiterte Funktionen wie User Properties, Will Delay, Subscription Identifiers und Shared Subscriptions werden nicht bereitgestellt.

### Sollte ich 5.0 oder 3.1.1 wählen?

Wählen Sie 5.0, wenn der Broker es unterstützt und Sie Sitzungsablauf oder genauere Reason Codes benötigen; wählen Sie 3.1.1 für ältere Geräte und Broker oder für einfaches Veröffentlichen und Abonnieren, wo das Verhalten schlichter ist.

### Welchen Wert sollte der Sitzungsablauf haben?

0 beendet die Sitzung beim Trennen; eine positive Sekundenzahl lässt den Broker die Sitzung und Offline-Nachrichten so lange behalten. Für Offline-Nachrichtentests deaktivieren Sie Clean Start und setzen einen positiven Ablauf.

### Wofür ist das Empfangsmaximum?

Es begrenzt, wie viele QoS-1/2-Nachrichten der Broker gleichzeitig zustellen darf, damit Geräte oder Clients nicht von laufenden Nachrichten überlastet werden. Lassen Sie das Feld leer, um die Eigenschaft auszulassen und dem Broker seinen Standard zu überlassen.

### Wo sehe ich den Reason Code für ein fehlgeschlagenes MQTT-5.0-Abonnement?

Der Schalter des Abonnements wartet auf die Bestätigung des Brokers; bei einem Fehler zeigen Benachrichtigungen und Protokolle den SUBACK-Reason-Code, etwa 0x87 not authorized, 0x8F invalid filter oder 0x97 quota exceeded.

## Verwandte Seiten

- Verbindungs- und Abonnementeinstellungen: [MQTT-Client](/de/mqtt-client)
- Fehlgeschlagene Abonnements und abgelehnte Verbindungen: [MQTT-Fehlersuche](/de/mqtt-troubleshooting)
- Von Grund auf verbinden: [MQTT-Anleitung](/de/guide/mqtt)
- [NetAssistant herunterladen](/de/download)
