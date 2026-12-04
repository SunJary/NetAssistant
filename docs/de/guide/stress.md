---
title: "Lasttests – QPS und Latenz-Perzentile"
description: "Anleitung für TCP/UDP-Lasttests mit NetAssistant: Ping-Pong- und Durchsatzmodus, Variablenvorlagen, Live-QPS, p50/p95/p99-Latenz und CSV-Berichtsexport."
---

# Lasttests

NetAssistant bringt eine integrierte TCP/UDP-Hochlast-Engine mit, um Parallelitätsdurchsatz, Latenzverteilung und Stabilität eines Servers zu bewerten. Die Engine ist eine eigenständige Logikebene ohne GPUI-Abhängigkeit und verwendet einen Token-Bucket für präzise Sendegeschwindigkeitskontrolle.

Für die Gesamtfähigkeit, den Unterschied zu JMeter/wrk und den passenden Einsatz siehe [TCP/UDP-Lasttests](/de/tcp-stress-test).

## Test konfigurieren

1. Wechseln Sie über den Eintrag „Lasttest“ in der Tab-Leiste zur Lasttest-Seite
2. Füllen Sie Zieladresse, Port, Anzahl der parallelen Clients, Senderate und Nachrichteninhalt aus
3. Der Nachrichteninhalt unterstützt Variablenvorlagen (siehe unten)
4. Legen Sie optional den „Trailer“ fest (Erben / Keine / LF / CRLF), der beim Senden an jedes Paket angehängt wird; „Erben“ folgt der Suffix-Einstellung des Nachrichtenpanels
5. Wählen Sie Testmodus und Verbindungsmodus
6. Klicken Sie auf Start; die Lasttest-Konfiguration wird automatisch gespeichert und beim nächsten Öffnen wiederhergestellt

![Lasttest konfigurieren (Dark Mode)](../../../assets/screenshots/en/screenshot_udp_stress_dark.png)

## Testmodi

| Modus | Beschreibung | Anwendungsfall |
| ---- | ----------- | -------- |
| Ping-Pong (Roundtrip) | Nach jedem Senden auf eine Antwort warten und RTT-Latenz erfassen (p50/p95/p99/Durchschnitt/Maximum) | Performance-Tests von APIs |
| Durchsatz | Nur senden, nicht auf Antworten warten, keine Latenzstatistik | Test des maximalen Durchsatzes |

Verbindungsmodi: **Kurzverbindung** (eine neue Verbindung pro Anfrage) und **Langverbindung**.

## Variablenvorlagen

Der Nachrichteninhalt unterstützt die folgenden Variablenvorlagen, die bei jedem Senden dynamisch ersetzt werden:

| Vorlage | Bedeutung |
| -------- | ------- |
| `${seq}` | Globale Sequenznummer |
| `${worker_id}` | ID des Worker-Threads |
| `${counter}` | Lokaler Zähler |
| `${timestamp}` | Zeitstempel |
| `${uuid}` | Zufällige UUID |
| `${random:min:max}` | Zufällige Ganzzahl |

## Echtzeit-Metriken

Während der Test läuft, zeigt das Lasttest-Panel in Echtzeit:

- **QPS**: aktueller Wert und Spitzenwert
- **Sendestatistik**: gesamt gesendet / erfolgreich / fehlgeschlagen
- **Verbindungsstatistik**: aktive Verbindungen (aktuell/Spitze), Trennungen/Wiederverbindungen
- **Verkehrsstatistik**: gesendete und empfangene Bytes
- **Latenz-Perzentile**: p50 / p95 / p99 / Durchschnitt / Maximum (nur Ping-Pong-Modus)
- **Fehleraufschlüsselung**: Verbindungsfehler / Sendefehler / Empfangs-Timeout / von der Gegenstelle geschlossen / Prüfsummenfehler, um Engpässe schnell zu lokalisieren

![Lasttestergebnisse](../../../assets/screenshots/en/screenshot_stress.png)

## Berichtsexport

Nach Abschluss des Tests können Sie einen detaillierten Statistikbericht im CSV-Format exportieren; klicken Sie jederzeit auf die Stopp-Schaltfläche, um einen laufenden Test zu beenden.

## Verwandte Seiten

- [TCP/UDP-Lasttests: Fähigkeiten und Modi](/de/tcp-stress-test)
- [TCP/UDP-Debugging-Anleitung](/de/guide/tcp-udp)
- [Erste Schritte](/de/guide/)
- [Alle Funktionen](/de/features)
