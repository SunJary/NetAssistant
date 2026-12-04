---
title: MQTT-FAQ – Client, Ports, TLS und Abonnements
description: "Antworten rund um den MQTT-Client: Client-Auswahl, MQTT-Standardport (1883 oder 8883), Client-IDs, TLS, retain, QoS und warum nach dem Abonnieren keine Nachrichten ankommen."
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
            "name": "Welcher MQTT-Client ist der beste?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Wählen Sie MQTTX, wenn Sie Scripting, Datenvisualisierung und den vollen 5.0-Funktionsumfang benötigen; MQTT Explorer, wenn Sie einen brokerweiten Topic-Baum mit retained Werten und Aufräumfunktionen brauchen; MQTT.fx, wenn Sie bereits eine kommerzielle Lizenz besitzen; NetAssistant, wenn Sie einen kostenlosen, schlanken Client möchten, der TCP/UDP- und MQTT-Debugging in einer App vereint."
            }
          },
          {
            "@type": "Question",
            "name": "Was ist der MQTT-Standardport?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Einfaches MQTT nutzt standardmäßig 1883, TLS nutzt 8883 und WebSocket üblicherweise 8083/8084. NetAssistant unterstützt alle vier über mqtt://, mqtts://, ws:// und wss://, mit konfigurierbarem WebSocket-Pfad (Standard /mqtt)."
            }
          },
          {
            "@type": "Question",
            "name": "Kann eine Client-ID wiederverwendet werden?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Eine Client-ID muss auf demselben Broker eindeutig sein. Bei Wiederverwendung verdrängt die neuere Verbindung den bisherigen Client; beim Duplizieren einer Verbindung in NetAssistant wird automatisch eine neue Client-ID erzeugt."
            }
          },
          {
            "@type": "Question",
            "name": "MQTT 3.1.1 oder 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Nutzen Sie 3.1.1 für ältere Geräte, ältere Broker oder einfaches Veröffentlichen und Abonnieren; nutzen Sie 5.0, wenn Sie Sitzungsablauf, Empfangsmaximum oder genauere Reason Codes bei Fehlern benötigen. NetAssistant verwendet standardmäßig 5.0."
            }
          },
          {
            "@type": "Question",
            "name": "Wie konfiguriere ich TLS für MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Wählen Sie mqtts:// (8883) oder wss:// (8084) und dann Systemstammzertifikate für eine öffentliche CA, eine benutzerdefinierte CA für eine private CA oder eine übersprungene Prüfung nur für temporäre Tests mit selbstsignierten Zertifikaten; bei gegenseitiger Authentifizierung ergänzen Sie Client-Zertifikat und privaten Schlüssel."
            }
          },
          {
            "@type": "Question",
            "name": "Warum erhalte ich nach dem Abonnieren keine Nachrichten?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Prüfen Sie den Schalter des Abonnements, ob das Topic zum Filter passt, retain, QoS, die ACL auf der Veröffentlichungsseite und die Sitzungseinstellungen – und gleichen Sie das Ergebnis mit mosquitto_sub oder einem anderen Client ab."
            }
          },
          {
            "@type": "Question",
            "name": "Wie lösche ich eine retained Nachricht?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Veröffentlichen Sie eine leere Payload mit aktiviertem retain auf dasselbe Topic; der Broker löscht dann die retained Nachricht."
            }
          },
          {
            "@type": "Question",
            "name": "Warum werden QoS-1-Nachrichten doppelt zugestellt?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "QoS 1 bedeutet mindestens einmal, daher können erneute Übertragungen oder Wiederverbindungen Duplikate erzeugen; die Anwendung muss deduplizieren. Nur QoS 2 garantiert genau eine Zustellung."
            }
          },
          {
            "@type": "Question",
            "name": "Wann wird die Last-Will-Nachricht gesendet?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Nur bei einer abnormalen Trennung wie einem Netzausfall oder einem Keep-Alive-Timeout veröffentlicht der Broker sie; eine bewusste Trennung löst sie nicht aus."
            }
          },
          {
            "@type": "Question",
            "name": "Unterstützt NetAssistant MQTT-Lasttests?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "MQTT-Lasttests werden noch nicht unterstützt; die Lasttest-Engine deckt nur TCP/UDP ab. Nutzen Sie MQTTX Bench oder emqtt_bench für MQTT-Lasttests."
            }
          },
          {
            "@type": "Question",
            "name": "Was ist ein MQTT-Client?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ein MQTT-Client ist ein Werkzeug, das sich mit einem Broker verbindet, Topics abonniert, Nachrichten veröffentlicht und den Datenverkehr anzeigt. Nutzen Sie ihn, um bei der Geräteintegration Gerätemeldungen und Plattformbefehle zu prüfen oder während der Plattformentwicklung ein Problem nachzustellen."
            }
          },
          {
            "@type": "Question",
            "name": "Ist NetAssistant kostenlos?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ja, kostenlos und quelloffen unter Apache-2.0, ohne Testphase und ohne Lizenzverwaltung."
            }
          },
          {
            "@type": "Question",
            "name": "Welche Plattformen werden unterstützt?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Windows 10/11, Ubuntu 22.04 und neuer sowie macOS 10.15 und neuer, jeweils für x64 und ARM64."
            }
          },
          {
            "@type": "Question",
            "name": "Was, wenn die Verbindung abgelehnt wird?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Bestätigen Sie zuerst, dass der Port erreichbar ist, Adresse, Übertragung und Port zusammenpassen, die Client-ID eindeutig ist und das Konto Berechtigungen besitzt; grenzen Sie die Ursache dann über den CONNACK-Rückgabecode oder den 5.0-Reason-Code ein. Siehe [MQTT-Fehlersuche](/de/mqtt-troubleshooting)."
            }
          },
          {
            "@type": "Question",
            "name": "Wie empfange ich Offline-Nachrichten?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Nutzen Sie eine feste Client-ID und eine persistente Sitzung: Schalten Sie für 3.1.1 Clean Session aus oder für 5.0 Clean Start aus mit einem Sitzungsablauf größer als 0, dann behält der Broker die Offline-Nachrichten."
            }
          }
        ]
      }
---

# MQTT-FAQ: Client-Auswahl, Verbindungen und Abonnements

Diese Seite sammelt die Fragen, die bei der Auswahl eines Clients, beim Verbinden sowie beim Abonnieren und Veröffentlichen am häufigsten auftauchen – jeweils mit einer kurzen Antwort und einem Verweis auf die Seite, die das Thema ausführlich behandelt. Schritt-für-Schritt-Anleitungen stehen auf den Themenseiten; lange Tutorials werden hier nicht wiederholt.

## Einen Client auswählen

### Was ist ein MQTT-Client?

Ein MQTT-Client ist ein Werkzeug, das sich mit einem Broker verbindet, Topics abonniert, Nachrichten veröffentlicht und den Datenverkehr anzeigt. Nutzen Sie ihn, um bei der Geräteintegration Gerätemeldungen und Plattformbefehle zu prüfen oder während der Plattformentwicklung ein Problem nachzustellen.

### Welcher MQTT-Client ist der beste?

Wählen Sie MQTTX, wenn Sie Scripting, Datenvisualisierung und den vollen 5.0-Funktionsumfang benötigen; MQTT Explorer, wenn Sie einen brokerweiten Topic-Baum mit retained Werten und Aufräumfunktionen brauchen; MQTT.fx, wenn Sie bereits eine kommerzielle Lizenz besitzen; NetAssistant, wenn Sie einen kostenlosen, schlanken Client möchten, der TCP/UDP- und MQTT-Debugging in einer App vereint.

| Anforderung | Empfehlung |
| ---- | ---- |
| Scripting, Datenvisualisierung, volles 5.0 | MQTTX |
| Brokerweiter Topic-Baum, Bereinigung retained Nachrichten, numerische Diagramme | MQTT Explorer |
| Bereits gekaufte kommerzielle Lizenz, vollständige 5.0-Toolchain | MQTT.fx |
| Kostenlos und quelloffen, schlank, Nachrichtenstrom + Sitzungs-Topic-Baum, TCP/UDP und MQTT in einer App | NetAssistant |

Kein einzelnes Tool deckt jeden Fall ab. Für alltägliches Veröffentlichen und Abonnieren spart ein schlanker Client Ressourcen; die Themen-Ansicht von NetAssistant filtert den Strom nach exaktem Topic oder Präfix, während sich die retained Struktur eines Brokers in MQTT Explorer weiterhin direkter erfassen lässt.

### Ist NetAssistant kostenlos?

Ja, kostenlos und quelloffen unter Apache-2.0, ohne Testphase und ohne Lizenzverwaltung.

### Welche Plattformen werden unterstützt?

Windows 10/11, Ubuntu 22.04 und neuer sowie macOS 10.15 und neuer, jeweils für x64 und ARM64.

## Verbindungsfragen

### Was ist der MQTT-Standardport?

Einfaches MQTT nutzt standardmäßig 1883, TLS nutzt 8883 und WebSocket üblicherweise 8083/8084. NetAssistant unterstützt alle vier über mqtt://, mqtts://, ws:// und wss://, mit konfigurierbarem WebSocket-Pfad (Standard /mqtt).

### Kann eine Client-ID wiederverwendet werden?

Eine Client-ID muss auf demselben Broker eindeutig sein. Bei Wiederverwendung verdrängt die neuere Verbindung den bisherigen Client; beim Duplizieren einer Verbindung in NetAssistant wird automatisch eine neue Client-ID erzeugt.

### MQTT 3.1.1 oder 5.0?

Nutzen Sie 3.1.1 für ältere Geräte, ältere Broker oder einfaches Veröffentlichen und Abonnieren; nutzen Sie 5.0, wenn Sie Sitzungsablauf, Empfangsmaximum oder genauere Reason Codes bei Fehlern benötigen. NetAssistant verwendet standardmäßig 5.0.

### Wie konfiguriere ich TLS für MQTT?

Wählen Sie mqtts:// (8883) oder wss:// (8084) und dann Systemstammzertifikate für eine öffentliche CA, eine benutzerdefinierte CA für eine private CA oder eine übersprungene Prüfung nur für temporäre Tests mit selbstsignierten Zertifikaten; bei gegenseitiger Authentifizierung ergänzen Sie Client-Zertifikat und privaten Schlüssel.

### Was, wenn die Verbindung abgelehnt wird?

Bestätigen Sie zuerst, dass der Port erreichbar ist, Adresse, Übertragung und Port zusammenpassen, die Client-ID eindeutig ist und das Konto Berechtigungen besitzt; grenzen Sie die Ursache dann über den CONNACK-Rückgabecode oder den 5.0-Reason-Code ein. Siehe [MQTT-Fehlersuche](/de/mqtt-troubleshooting).

## Abonnieren und Veröffentlichen

### Warum erhalte ich nach dem Abonnieren keine Nachrichten?

Prüfen Sie den Schalter des Abonnements, ob das Topic zum Filter passt, retain, QoS, die ACL auf der Veröffentlichungsseite und die Sitzungseinstellungen – und gleichen Sie das Ergebnis mit mosquitto_sub oder einem anderen Client ab.

### Wie lösche ich eine retained Nachricht?

Veröffentlichen Sie eine leere Payload mit aktiviertem retain auf dasselbe Topic; der Broker löscht dann die retained Nachricht.

### Warum werden QoS-1-Nachrichten doppelt zugestellt?

QoS 1 bedeutet mindestens einmal, daher können erneute Übertragungen oder Wiederverbindungen Duplikate erzeugen; die Anwendung muss deduplizieren. Nur QoS 2 garantiert genau eine Zustellung.

### Wann wird die Last-Will-Nachricht gesendet?

Nur bei einer abnormalen Trennung wie einem Netzausfall oder einem Keep-Alive-Timeout veröffentlicht der Broker sie; eine bewusste Trennung löst sie nicht aus.

### Wie empfange ich Offline-Nachrichten?

Nutzen Sie eine feste Client-ID und eine persistente Sitzung: Schalten Sie für 3.1.1 Clean Session aus oder für 5.0 Clean Start aus mit einem Sitzungsablauf größer als 0, dann behält der Broker die Offline-Nachrichten.

### Unterstützt NetAssistant MQTT-Lasttests?

MQTT-Lasttests werden noch nicht unterstützt; die Lasttest-Engine deckt nur TCP/UDP ab. Nutzen Sie MQTTX Bench oder emqtt_bench für MQTT-Lasttests.

## Nächste Schritte

- Von Grund auf mit einem Broker verbinden: [MQTT-Anleitung](/de/guide/mqtt)
- Vollständige Funktionen und Einstellungen: [MQTT-Client](/de/mqtt-client)
- TLS und gegenseitige Authentifizierung: [MQTT TLS](/de/mqtt-tls)
- 5.0-Sitzungen und Reason Codes: [MQTT 5.0](/de/mqtt-5)
- Testszenarien: [QoS, retain und Last Will prüfen](/de/mqtt-testing)
- Plattforminstallation: [Windows](/de/download), [macOS](/de/download), [Linux](/de/download)
- Unterschiede zu MQTT.fx: [MQTT.fx-Vergleich](/de/compare/mqtt-fx)
- Alle Optionen: [Übersicht MQTT-Client-Vergleich](/de/compare/)
- [NetAssistant herunterladen](/de/download)
