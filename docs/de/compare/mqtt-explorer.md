---
title: MQTT-Explorer-Alternative – Topic-Baum vs. Strom
description: Eine MQTT-Explorer-Alternative mit zeitlich geordnetem Nachrichtenstrom, Sitzungs-Topic-Baum, Suche, Export und rund 20 MB Speicher – während MQTT Explorer den brokerweiten Topic-Baum, retained Werte und Diagramme behält.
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
            "name": "Kann NetAssistant MQTT Explorer ersetzen?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Für Senden/Empfangen von Nachrichten, Fehlersuche bei Abonnements, Suche/Export und gemischtes TCP/UDP-Debugging ja; wenn Sie hauptsächlich auf einen brokerweiten Topic-Baum mit retained Werten, numerischen Diagrammen und Massenbereinigung retained Nachrichten angewiesen sind, bleibt MQTT Explorer die bessere Wahl."
            }
          },
          {
            "@type": "Question",
            "name": "Hat NetAssistant eine Topic-Baum-Ansicht?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ja. Die MQTT-Seitenleiste enthält eine Themen-Ansicht, die aus den in der aktuellen Sitzung gesehenen Topics mit Nachrichtenzählern aufgebaut wird; klicken Sie auf ein Blatt, um nach exaktem Topic zu filtern, oder auf einen Zweig, um nach Präfix zu filtern. Sie durchsucht nicht wie MQTT Explorer retained Werte im gesamten Broker."
            }
          },
          {
            "@type": "Question",
            "name": "Wie lösche ich retained Nachrichten?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Veröffentlichen Sie eine leere Payload mit aktiviertem retain auf dasselbe Topic; der Broker löscht dann die retained Nachricht für dieses Topic. NetAssistant bietet keine Massenlöschung für den Topic-Baum."
            }
          },
          {
            "@type": "Question",
            "name": "Sind beide kostenlos?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "NetAssistant ist unter Apache-2.0 quelloffen und alle Funktionen sind kostenlos; MQTT Explorer ist ebenfalls ein quelloffener Client. Die genaue Lizenz und Version finden Sie auf der jeweiligen Projektseite."
            }
          },
          {
            "@type": "Question",
            "name": "Kann ich mich gleichzeitig mit mehreren Brokern verbinden?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "NetAssistant verwaltet mehrere Verbindungen über Tabs, sodass Sie verschiedene Broker oder Konten gleichzeitig öffnen können; MQTT Explorer bietet ebenfalls mehrere Verbindungsprofile, Details gemäß der offiziellen Version."
            }
          }
        ]
      }
---

# MQTT-Explorer-Alternative: Topic-Baum vs. Nachrichtenstrom

MQTT Explorer zeichnet jedes Topic eines Brokers als Baum mit retained Werten – ideal, um einen gesamten Namensraum von oben nach unten zu durchsuchen. NetAssistant behält den Nachrichtenstrom als Hauptansicht und ergänzt einen Topic-Baum aus der aktuellen Sitzung – ideal, um zwischen genau den Topics zu springen, die Sie gerade debuggen. Beide sind kostenlose, quelloffene Clients; der Unterschied liegt nicht darin, „welcher stärker ist“, sondern ob Sie **die retained Struktur eines Brokers durchsuchen** oder **den Live-Datenverkehr eingrenzen** möchten.

## Was MQTT Explorer gut macht

- **Hierarchischer Topic-Baum**: Auf einen Blick sehen, welche Geräte und Unter-Topics auf dem Broker existieren
- **Verwaltung retained Nachrichten**: retained Nachrichten anzeigen und löschen, um „Zombie-Topics“ aufzuräumen
- **Werte und Vergleich**: Numerische Topics als Diagramme darstellen und sehen, wie sich die aktuelle Nachricht von der vorherigen unterscheidet
- **Home-Assistant- / IoT-Durchsicht**: In der Community verbreitet, um Topic-Strukturen zu prüfen

Wenn Ihre Aufgabe lautet „alles auf diesem Broker erfassen, bevor ich Datenverkehr anfasse“, ist der brokerweite Baum von MQTT Explorer weiterhin direkter.

## Wie sich NetAssistant unterscheidet

- **Sitzungs-Topic-Baum + Filterung**: Die Themen-Ansicht gruppiert die in dieser Sitzung gesehenen Topics nach Hierarchie und Nachrichtenzahl; klicken Sie auf ein Blatt für einen exakten Topic-Filter, auf einen Zweig für einen Präfixfilter und setzen Sie mit „Alle Themen“ zurück
- **Nachrichtenstrom + Topic-Tags**: Jede Nachricht trägt ihr Topic, und ein Doppelklick kopiert das rohe Topic – praktisch, um Filter wie `device/+/status` zu beobachten
- **Suche und Export**: Nachrichten lassen sich durchsuchen und mit Sternen markieren sowie nach TXT / JSON / CSV exportieren, sodass Felddaten zur Auswertung zurückgehen können
- **TCP/UDP und MQTT in einer App**: kein Toolwechsel, wenn Gateways, private Protokolle und MQTT zusammen debuggt werden
- **Rust native, rund 20 MB Speicher**: leichter auf leistungsschwachen Windows-Feldrechnern, Remote-Desktops und in lang laufenden Sitzungen
- **Feinere TLS-Kontrolle**: Systemstammzertifikate / benutzerdefinierte CA / übersprungene Prüfung, mit Client-Zertifikat und privatem Schlüssel für gegenseitige Authentifizierung
- **MQTT-5.0-Grundlagen**: Sitzungsablauf, Empfangsmaximum und Reason Codes für Verbinden / Abonnieren / Veröffentlichen

Der Topic-Baum deckt nur Topics ab, die in der aktuellen Sitzung gesehen wurden (keine retained Werte aus dem gesamten Broker), und es gibt keine numerischen Diagramme oder Massenlöschung retained Nachrichten über den Baum.

## Vergleichstabelle

| Kriterium | NetAssistant | MQTT Explorer |
| ---- | ---- | ---- |
| Hauptansicht | Zeitlich geordneter Nachrichtenstrom + Sitzungs-Topic-Baum | Brokerweiter Topic-Baum mit retained Werten |
| Am besten für | Live-Topics beobachten, filtern, Fehlersuche, Daten exportieren | Broker-Struktur erfassen, retained Nachrichten bereinigen, numerische Diagramme |
| Protokollumfang | TCP/UDP-Client und -Server + MQTT 3.1.1 / 5.0 | MQTT |
| Mehrere Verbindungen | Parallele Tab-Verwaltung | Mehrere Verbindungsprofile (gemäß offizieller Dokumentation) |
| TLS | Drei Prüfmodi + gegenseitige Authentifizierung | TLS unterstützt |
| Nachrichtensuche / -export | Ja, TXT / JSON / CSV | In erster Linie Durchsicht in der Oberfläche |
| Stack und Footprint | Rust native, rund 20 MB Speicher | Grafischer Desktop-Client |
| Preis | Kostenlos und quelloffen (Apache-2.0) | Quelloffen und kostenlos |

## Wann Sie bei MQTT Explorer bleiben

- Sie übernehmen einen unbekannten Broker und müssen vor jeglichem Live-Datenverkehr dessen Topic-Struktur und retained Werte erfassen
- Sie möchten retained Nachrichten massenweise bereinigen und verlassene Topics entfernen
- Sie möchten numerische Topics als Diagramme darstellen, um Trends zu beobachten
- Das Team hat bereits Prüfgewohnheiten rund um den Topic-Baum aufgebaut

## Wann Sie zu NetAssistant wechseln

- Sie kennen das Topic bereits und empfangen hauptsächlich Nachrichten, prüfen Felder und stellen Probleme nach
- Sie müssen Nachrichten für das Backend oder einen Bericht exportieren
- Der Feldeinsatz umfasst sowohl private TCP/UDP-Protokolle als auch MQTT
- Der Rechner hat wenig Speicher, oder der Client bleibt über Remote-Desktop geöffnet
- Sie benötigen mTLS, eine benutzerdefinierte CA oder MQTT-5.0-Reason-Codes für die Fehlersuche

## Von MQTT Explorer migrieren

1. Legen Sie in NetAssistant eine MQTT-Verbindung an und tragen Sie denselben Broker, Port, dieselbe Client-ID und dieselben Zugangsdaten ein
2. Wählen Sie den TLS-Prüfmodus passend zur Herkunft des Zertifikats; wenn Sie zuvor MQTTS verwendet haben, ändern Sie den Port auf 8883
3. Abonnieren Sie dieselben Wildcards, die Sie in MQTT Explorer beobachtet haben, etwa `home/#` oder `device/+/status`
4. Stellen Sie das Problem im Veröffentlichungsbereich nach, suchen Sie Schlüsselwörter in der Nachrichtenansicht und exportieren Sie bei Bedarf JSON
5. Nutzen Sie die Themen-Ansicht, um den Strom beim Debuggen einzugrenzen; wechseln Sie zurück zu MQTT Explorer, wenn Sie die brokerweite retained Struktur benötigen. Beide können sich mit demselben Broker verbinden, aber die Client-IDs müssen sich unterscheiden

## FAQ

### Kann NetAssistant MQTT Explorer ersetzen?

Für Senden/Empfangen von Nachrichten, Fehlersuche bei Abonnements, Suche/Export und gemischtes TCP/UDP-Debugging ja; wenn Sie hauptsächlich auf einen brokerweiten Topic-Baum mit retained Werten, numerischen Diagrammen und Massenbereinigung retained Nachrichten angewiesen sind, bleibt MQTT Explorer die bessere Wahl.

### Hat NetAssistant eine Topic-Baum-Ansicht?

Ja. Die MQTT-Seitenleiste enthält eine Themen-Ansicht, die aus den in der aktuellen Sitzung gesehenen Topics mit Nachrichtenzählern aufgebaut wird; klicken Sie auf ein Blatt, um nach exaktem Topic zu filtern, oder auf einen Zweig, um nach Präfix zu filtern. Sie durchsucht nicht wie MQTT Explorer retained Werte im gesamten Broker.

### Wie lösche ich retained Nachrichten?

Veröffentlichen Sie eine leere Payload mit aktiviertem retain auf dasselbe Topic; der Broker löscht dann die retained Nachricht für dieses Topic. NetAssistant bietet keine Massenlöschung für den Topic-Baum.

### Sind beide kostenlos?

NetAssistant ist unter Apache-2.0 quelloffen und alle Funktionen sind kostenlos; MQTT Explorer ist ebenfalls ein quelloffener Client. Die genaue Lizenz und Version finden Sie auf der jeweiligen Projektseite.

### Kann ich mich gleichzeitig mit mehreren Brokern verbinden?

NetAssistant verwaltet mehrere Verbindungen über Tabs, sodass Sie verschiedene Broker oder Konten gleichzeitig öffnen können; MQTT Explorer bietet ebenfalls mehrere Verbindungsprofile, Details gemäß der offiziellen Version.

## Verwandte Seiten

- Unterschiede zu MQTTX: [MQTTX-Alternative im Vergleich](/de/comparison-mqttx)
- Funktionen und Parameter: [MQTT-Client](/de/mqtt-client)
- Von der Verbindung zur ersten Nachricht: [MQTT-Anleitung](/de/guide/mqtt)
- [NetAssistant herunterladen](/de/download)
