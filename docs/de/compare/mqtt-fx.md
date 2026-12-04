---
title: MQTT.fx-Alternative – kostenloser, schlanker Client
description: MQTT.fx 5.x ist ein kommerzieller Java-Client von Softblade mit kostenloser Testphase; NetAssistant ist eine kostenlose, quelloffene MQTT-3.1.1-/5.0-Alternative mit TLS und TCP/UDP.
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
            "name": "Ist MQTT.fx kostenlos?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "MQTT.fx 5.x ist derzeit ein kommerzielles Produkt von Softblade mit kostenloser Testphase und Demo-Sitzungen; die ältere, online zu findende kostenlose Version 1.x ist ein Legacy-Release mit anderem Lizenzmodell. Preise und Testbedingungen finden Sie auf der offiziellen Website."
            }
          },
          {
            "@type": "Question",
            "name": "Kann NetAssistant MQTT.fx ersetzen?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Für kostenloses, schlankes Debugging sowie gemischte TCP/UDP- und MQTT-Arbeit ja; wenn Sie auf die vollständige MQTT-5-Toolchain von MQTT.fx, Scripting oder eine bereits gekaufte Lizenz angewiesen sind, ist der Verbleib die bessere Wahl."
            }
          },
          {
            "@type": "Question",
            "name": "Was ist der größte Unterschied zwischen beiden?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Lizenzierung und Technologie: MQTT.fx 5.x ist ein kommerzieller Java-Client, während NetAssistant eine native Rust-App ist, die unter Apache-2.0 quelloffen ist, etwa 20 MB Speicher nutzt und TCP/UDP-Debugging in derselben App enthält."
            }
          },
          {
            "@type": "Question",
            "name": "Unterstützt NetAssistant MQTT 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Es unterstützt die Grundlagen: Clean Start, Sitzungsablauf, Empfangsmaximum und Reason Codes für Verbinden, Abonnieren und Veröffentlichen; erweiterte Funktionen wie User Properties, Will Delay und Shared Subscriptions werden nicht bereitgestellt."
            }
          },
          {
            "@type": "Question",
            "name": "Ist die Migration von MQTT.fx schwierig?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Nein. Erstellen Sie eine MQTT-Verbindung, geben Sie denselben Broker, Port und dasselbe Konto ein, konfigurieren Sie TLS je nach Herkunft des Zertifikats und abonnieren Sie Ihre bisherigen Topics; wenn beide Clients gleichzeitig verbinden, müssen sich ihre Client-IDs unterscheiden."
            }
          }
        ]
      }
---

# MQTT.fx-Alternative: kostenlos, quelloffen oder kommerziell

MQTT.fx gehört zu den ersten grafischen MQTT-Clients, die viele IoT-Entwickler ausprobiert haben; Version 5.x wird inzwischen von Softblade kommerziell mit kostenloser Testphase angeboten. NetAssistant versucht nicht, ihn Funktion für Funktion zu erreichen. Es geht als kostenlose, quelloffene MQTT.fx-Alternative einen anderen Weg: rund 20 MB Speicher, eine native Desktop-App und TCP/UDP-Debugging zusammen mit MQTT an einem Ort.

## Was MQTT.fx heute ist

- **Kommerzielles Produkt**: MQTT.fx 5.x erfordert eine Lizenz, und die offizielle Website bietet eine kostenlose Testphase und Demo-Sitzungen; Laufzeit und Preise legt die offizielle Website fest
- **Java-Desktop-Client**: plattformübergreifend, mit Verbindungsprofilen, Topic-Durchsicht, Nachrichteneditor, QoS, retain und TLS
- **MQTT-5-Funktionen**: Die offizielle Dokumentation beschreibt MQTT-5-Fähigkeiten; die Vollständigkeit hängt von offizieller Dokumentation und Version ab
- **Ältere Tutorials**: Viele 1.x-Tutorials im Netz beziehen sich auf das ältere kostenlose Release, dessen Lizenzmodell sich vom heutigen 5.x unterscheidet

## Wie sich NetAssistant unterscheidet

- **Kostenlos und quelloffen**: Apache-2.0, alle Funktionen verfügbar, ohne Testphase und ohne Lizenzverwaltung
- **Rust native**: kein Java- oder Electron-Wrapper, rund 20 MB Speicher, leichter auf leistungsschwachen Feldrechnern und Remote-Desktops
- **Breiterer Protokollumfang**: TCP/UDP-Client und -Server plus MQTT 3.1.1 / 5.0 über TCP, TLS und WebSocket
- **Feinere TLS-Kontrolle**: Systemstammzertifikate / benutzerdefinierte CA / übersprungene Prüfung, mit Client-Zertifikat für gegenseitige Authentifizierung
- **Klare Grenzen**: kein Scripting, kein eigenständiger WebSocket-Protokoll-Client und keine erweiterten 5.0-Funktionen; gebaut, um Funktionen zu prüfen, nicht als voll ausgestattete Workbench

## Vergleichstabelle

| Kriterium | NetAssistant | MQTT.fx 5.x |
| ---- | ---- | ---- |
| Lizenz und Kosten | Apache-2.0, kostenlos | Kommerzielle Lizenz mit Testphase |
| Stack | Rust native | Java-Desktop-Client |
| Ressourcenverbrauch | Rund 20 MB Speicher | Abhängig von der laufenden Instanz |
| Protokollumfang | TCP/UDP + MQTT | MQTT |
| MQTT-Version | 3.1.1 / 5.0 (5.0-Grundlagen) | 3.1.1 / 5.0 (gemäß offizieller Dokumentation) |
| TLS / gegenseitige Authentifizierung | Unterstützt | Unterstützt |
| Topic-Durchsicht | Nachrichtenstrom + Topic-Tags + Suche | Topic-Browser + Nachrichteneditor |
| Scripting und erweitertes 5.0 | Nicht unterstützt | Gemäß offizieller Version |
| MQTT-Lasttests | Nicht unterstützt | Außerhalb des Umfangs dieser Seite |

## Wann Sie bei MQTT.fx bleiben

- Sie haben bereits eine Lizenz gekauft, und der Team-Workflow ist darauf aufgebaut
- Sie benötigen eine vollständigere Bearbeitung von MQTT-5-Eigenschaften und erweiterte Werkzeuge
- Sie benötigen Scripting oder komplexere Nachrichtenverarbeitung
- Sie sind an Topic-Browser und Nachrichteneditor stärker gewöhnt

## Wann Sie zu NetAssistant wechseln

- Sie möchten für gelegentliches Debugging keine Lizenz kaufen oder benötigen ein quelloffenes Tool, das Sie frei weitergeben können
- Der Rechner hat wenig Speicher, oder der Client bleibt über Remote-Desktop lange geöffnet
- Am selben Standort gibt es sowohl private TCP/UDP-Protokolle als auch MQTT
- Sie benötigen mTLS, eine benutzerdefinierte CA oder MQTT-5-Reason-Codes für grundlegende Fehlersuche
- Sie müssen nur Verbindungen, Abonnements, Veröffentlichungen und Nachrichteninhalte prüfen

## Von MQTT.fx migrieren

1. Legen Sie in NetAssistant eine MQTT-Verbindung an und tragen Sie denselben Broker, Port und dasselbe Konto ein
2. Konfigurieren Sie TLS passend zur Herkunft des Zertifikats; wenn der Broker 8883 nutzt, wählen Sie mqtts:// (8883)
3. Abonnieren Sie die Topics oder Wildcards, die Sie in MQTT.fx verwendet haben
4. Stellen Sie im Sendebereich eine Veröffentlichung nach, suchen Sie Schlüsselwörter in der Nachrichtenansicht und exportieren Sie bei Bedarf JSON
5. Wenn beide Clients gleichzeitig verbinden, müssen sich ihre Client-IDs unterscheiden

MQTT.fx ist eine Marke der Softblade GmbH. Diese Seite vergleicht nur Produkte und steht in keiner Verbindung zu Softblade.

## FAQ

### Ist MQTT.fx kostenlos?

MQTT.fx 5.x ist derzeit ein kommerzielles Produkt von Softblade mit kostenloser Testphase und Demo-Sitzungen; die ältere, online zu findende kostenlose Version 1.x ist ein Legacy-Release mit anderem Lizenzmodell. Preise und Testbedingungen finden Sie auf der offiziellen Website.

### Kann NetAssistant MQTT.fx ersetzen?

Für kostenloses, schlankes Debugging sowie gemischte TCP/UDP- und MQTT-Arbeit ja; wenn Sie auf die vollständige MQTT-5-Toolchain von MQTT.fx, Scripting oder eine bereits gekaufte Lizenz angewiesen sind, ist der Verbleib die bessere Wahl.

### Was ist der größte Unterschied zwischen beiden?

Lizenzierung und Technologie: MQTT.fx 5.x ist ein kommerzieller Java-Client, während NetAssistant eine native Rust-App ist, die unter Apache-2.0 quelloffen ist, etwa 20 MB Speicher nutzt und TCP/UDP-Debugging in derselben App enthält.

### Unterstützt NetAssistant MQTT 5.0?

Es unterstützt die Grundlagen: Clean Start, Sitzungsablauf, Empfangsmaximum und Reason Codes für Verbinden, Abonnieren und Veröffentlichen; erweiterte Funktionen wie User Properties, Will Delay und Shared Subscriptions werden nicht bereitgestellt.

### Ist die Migration von MQTT.fx schwierig?

Nein. Erstellen Sie eine MQTT-Verbindung, geben Sie denselben Broker, Port und dasselbe Konto ein, konfigurieren Sie TLS je nach Herkunft des Zertifikats und abonnieren Sie Ihre bisherigen Topics; wenn beide Clients gleichzeitig verbinden, müssen sich ihre Client-IDs unterscheiden.

## Verwandte Seiten

- Unterschiede zu MQTTX: [MQTTX-Alternative im Vergleich](/de/comparison-mqttx)
- Unterschiede zu MQTT Explorer: [MQTT-Explorer-Vergleich](/de/compare/mqtt-explorer)
- Funktionen und Parameter: [MQTT-Client](/de/mqtt-client)
- FAQ-Sammlung: [MQTT-FAQ](/de/mqtt-faq)
- [NetAssistant herunterladen](/de/download)
