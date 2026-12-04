---
title: "TCP/UDP-Lasttests – QPS und p99-Latenz"
description: "TCP/UDP-Lasttests mit Ping-Pong- und Durchsatzmodus, Kurz-/Langverbindungen, Payload-Vorlagen, Live-QPS, p50/p95/p99-Latenz und CSV-Export."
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
            "description": "Ein Netzwerk-Debugging-Tool mit integrierter TCP/UDP-Last-Engine, Ping-Pong- und Durchsatzmodus, Live-QPS, p50/p95/p99-Latenz und CSV-Export.",
            "url": "https://netassistant.trydo.top/de/tcp-stress-test",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Wie führe ich einen Lasttest für einen TCP-Server durch?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Öffnen Sie die Lasttest-Seite, geben Sie Ziel, Parallelität, Senderate und Payload ein, wählen Sie Modus und Verbindungstyp und starten Sie."
                }
              },
              {
                "@type": "Question",
                "name": "Sollte ich QPS oder p99-Latenz betrachten?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Beides. QPS zeigt den Durchsatz; p99 zeigt die Tail-Latenz. Nur eines zu betrachten kann zu falschen Schlüssen führen."
                }
              },
              {
                "@type": "Question",
                "name": "Werden UDP-Lasttests unterstützt?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja, sowohl TCP als auch UDP unterstützen Ping-Pong- und Durchsatzmodus."
                }
              },
              {
                "@type": "Question",
                "name": "Werden Kurzverbindungen unterstützt?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja. Kurzverbindungen erstellen eine neue Verbindung pro Anfrage; Langverbindungen verwenden sie wieder."
                }
              },
              {
                "@type": "Question",
                "name": "Kann ich einen Bericht exportieren?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja, exportieren Sie eine CSV mit QPS, Latenz-Perzentilen und Fehlerursachen."
                }
              },
              {
                "@type": "Question",
                "name": "Worin unterscheidet es sich von JMeter oder wrk?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "JMeter und wrk sind besser für Skripting, verteilte Tests und CI. NetAssistant ist besser für GUI-basierte Validierung roher TCP/UDP-Verbindungen."
                }
              }
            ]
          }
        ]
      }
---

# TCP/UDP-Lasttests: QPS, p99-Latenz und Fehleraufschlüsselung

Ob ein Server Parallelität bewältigt, lässt sich nicht nach Gefühl beurteilen. NetAssistant enthält eine integrierte TCP/UDP-Last-Engine: Geben Sie Ziel, Parallelität und Payload ein und beobachten Sie QPS, p50/p95/p99-Latenz und Fehlerursachen, ohne JMeter oder wrk zu installieren oder ein Skript zu schreiben.

Die Engine läuft eigenständig, verwendet einen Token-Bucket zur Steuerung der Senderate und unterstützt Ping-Pong- und Durchsatzmodus mit Kurz- oder Langverbindungen.

> [NetAssistant herunterladen](/de/download) · [Lasttest-Anleitung](/de/guide/stress) · [Alle Funktionen](/de/features)

![Lasttest-Konfiguration](../../assets/screenshots/en/screenshot_udp_stress_dark.png)

## Wann es sinnvoll ist

- **Ihr eigener TCP/UDP-Server**: Durchsatz und Latenz unter Parallelität validieren
- **Geräteparallelität**: viele Clients simulieren, die sich verbinden, Heartbeats senden und sich wiederverbinden
- **Soak-Tests**: über lange Zeit Verkehr senden und Fehler, Trennungen und Ressourcenverbrauch beobachten
- **Vorher-/Nachher-Vergleich**: QPS und p99 mit gleicher Konfiguration vergleichen

## Zwei Modi

| Modus | Verhalten | Metriken | Am besten für |
| ---- | ---- | ---- | ---- |
| Ping-Pong | Senden und auf eine Antwort warten | RTT, p50/p95/p99, durchschnittliche/maximale Latenz | Request-Response-Protokolle und API-Performance |
| Durchsatz | Senden ohne Warten | QPS, Erfolgsrate, Verkehr | Maximaler Durchsatz und unidirektionales Push |

Verbindungen können **kurzlebig** (neue Verbindung pro Anfrage) oder **langlebig** (Verbindungen wiederverwenden) sein. Kurzverbindungen erfassen die Verbindungsaufbaukosten; Langverbindungen eignen sich besser für anhaltenden Durchsatz.

## Konfigurationsschritte

1. Öffnen Sie den Tab **Lasttest**
2. Geben Sie Zieladresse, Port, parallele Clients, Senderate und Payload ein
3. Verwenden Sie Payload-Vorlagen, damit nicht alle Anfragen identisch sind
4. Legen Sie optional ein Zeilenende fest (erben / keines / LF / CRLF)
5. Wählen Sie den Lasttest-Modus und den Verbindungsmodus
6. Starten Sie den Test; die Einstellungen werden gespeichert und beim nächsten Mal wiederhergestellt

## Payload-Vorlagen

| Vorlage | Bedeutung |
| ---- | ---- |
| `${seq}` | Globale Sequenznummer |
| `${worker_id}` | Worker-ID |
| `${counter}` | Lokaler Zähler |
| `${timestamp}` | Zeitstempel |
| `${uuid}` | Zufällige UUID |
| `${random:min:max}` | Zufällige Ganzzahl |

Vorlagen helfen, serverseitige Deduplizierung, Caching oder Zusammenfassung zu vermeiden, die die Ergebnisse verfälschen könnten.

## Live-Metriken

- **QPS**: aktuell und Spitze
- **Sendestatistik**: gesamt / erfolgreich / fehlgeschlagen
- **Verbindungsstatistik**: aktiv (aktuell/Spitze), Trennungen/Wiederverbindungen
- **Verkehr**: gesendete und empfangene Bytes
- **Latenz-Perzentile**: p50 / p95 / p99 / Durchschnitt / Maximum (nur Ping-Pong)
- **Fehleraufschlüsselung**: Verbindungsfehler / Sendefehler / Empfangs-Timeout / von der Gegenstelle geschlossen / Prüfsummenfehler

![Lasttestergebnisse](../../assets/screenshots/en/screenshot_stress.png)

Die Fehleraufschlüsselung ist nützlicher als eine einzelne Fehleranzahl: Verbindungsfehler deuten oft auf Port-, Firewall- oder Backlog-Probleme hin; Empfangs-Timeouts auf einen langsamen Server; Fehler „von der Gegenstelle geschlossen“ auf serverseitige Trennungen.

## CSV-Berichte

Exportieren Sie nach dem Test einen CSV-Bericht mit QPS, Latenz-Perzentilen, Erfolgs-/Fehlerzahlen und Fehlerursachen. Sie können einen laufenden Test jederzeit stoppen.

## NetAssistant vs. JMeter und wrk

| Dimension | NetAssistant | JMeter / wrk |
| ---- | ---- | ---- |
| Form | GUI, sofort einsatzbereit | Skript-/Konfigurationsgetrieben |
| Protokoll | Rohes TCP/UDP | Meist HTTP; TCP über Plugins oder Skripte |
| Lernkurve | Niedrig, Parameter ausfüllen | Höher, erfordert Szenarien und Skripte |
| Verteiltes Testen | Nein | Ja |
| CI-Integration | Nicht geeignet | Geeignet |
| Beste Phase | Entwicklung, schnelle Validierung | Vollständige Lasttestprogramme und Regressionen |

NetAssistant dient **schnellen Lasttests während der Entwicklung**, nicht als Ersatz für JMeter oder wrk. Verwenden Sie eine dedizierte Lasttestplattform für verteiltes, skriptgesteuertes und langfristiges Regressionstesten.

## Praktische Tipps

- Führen Sie mit niedriger Last ein Warm-up durch, bevor Sie die Parallelität erhöhen
- Halten Sie Lastgenerator und Ziel möglichst im selben Netzsegment
- Beobachten Sie während des Tests CPU, Speicher, Verbindungsanzahl und Fehlerlogs des Servers
- Verwenden Sie Langverbindungen für Durchsatz und Kurzverbindungen für Aufbaukosten
- Testen Sie niemals Dienste, für deren Test Sie keine Berechtigung haben

## FAQ

### Wie führe ich einen Lasttest für einen TCP-Server durch?

Öffnen Sie die Lasttest-Seite, geben Sie Ziel, Parallelität, Senderate und Payload ein, wählen Sie Modus und Verbindungstyp und starten Sie.

### Sollte ich QPS oder p99-Latenz betrachten?

Beides. QPS zeigt den Durchsatz; p99 zeigt die Tail-Latenz. Nur eines zu betrachten kann zu falschen Schlüssen führen.

### Werden UDP-Lasttests unterstützt?

Ja, sowohl TCP als auch UDP unterstützen Ping-Pong- und Durchsatzmodus.

### Werden Kurzverbindungen unterstützt?

Ja. Kurzverbindungen erstellen eine neue Verbindung pro Anfrage; Langverbindungen verwenden sie wieder.

### Kann ich einen Bericht exportieren?

Ja, exportieren Sie eine CSV mit QPS, Latenz-Perzentilen und Fehlerursachen.

### Worin unterscheidet es sich von JMeter oder wrk?

JMeter und wrk sind besser für Skripting, verteilte Tests und CI. NetAssistant ist besser für GUI-basierte Validierung roher TCP/UDP-Verbindungen.

## Verwandte Seiten

- [Lasttest-Anleitung](/de/guide/stress)
- [TCP-Debug-Tool](/de/tcp-debug-tool)
- [TCP-Sticky-Packets](/de/tcp-sticky-packet)
- [Alle Funktionen](/de/features)
- [NetAssistant herunterladen](/de/download)
