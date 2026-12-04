---
title: "Socket-Debug-Tool – TCP/UDP-Porttests"
description: "Erstellen Sie TCP/UDP-Client- und -Server-Sockets, binden Sie lokale Adressen, lauschen Sie auf Ports und tauschen Sie rohe Bytes mit IPv4/IPv6 und Hex-Unterstützung aus. Kostenlos, plattformübergreifend."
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
            "description": "Ein Socket-Debug-Tool für TCP/UDP-Client- und -Server-Endpunkte, lokales Adressbinden, Port-Listening, IPv4/IPv6 und Hex-Payloads.",
            "url": "https://netassistant.trydo.top/de/socket-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Wofür ist ein Socket-Debug-Tool gedacht?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Für die direkte Arbeit mit TCP/UDP-Endpunkten: verbinden, lauschen, rohe Bytes austauschen und den Verbindungszustand prüfen."
                }
              },
              {
                "@type": "Question",
                "name": "Können damit serielle Schnittstellen oder Unix-Domain-Sockets debuggt werden?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Nein. Es werden nur TCP/UDP/MQTT-Netzwerkverbindungen unterstützt."
                }
              },
              {
                "@type": "Question",
                "name": "Was tun, wenn das Lauschen auf einem Port fehlschlägt?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Prüfen Sie Port-Belegung, Berechtigungen, gebundene Adresse und Firewall-Regeln; ein hoher Port schließt Berechtigungsprobleme schnell aus."
                }
              },
              {
                "@type": "Question",
                "name": "Kann getestet werden, ob ein Port erreichbar ist?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ja. Eine erfolgreiche TCP-Verbindung bedeutet, dass der Port erreichbar ist; „refused“ deutet meist auf keinen Listener hin, ein Timeout auf ein Firewall- oder Routing-Problem."
                }
              }
            ]
          }
        ]
      }
---

# Socket-Debug-Tool: vom Port zu den rohen Bytes

Socket-Debugging bedeutet, direkt mit TCP/UDP-Endpunkten zu arbeiten: sich mit einem Port verbinden oder selbst auf einem lauschen und dann prüfen, ob die Verbindung steht und ob Bytes fließen. Genau das bietet NetAssistant – TCP/UDP-Client und -Server, lokales Adressbinden, IPv4/IPv6 und Hex-Payloads.

> [NetAssistant herunterladen](/de/download) · [TCP/UDP-Debugging-Anleitung](/de/guide/tcp-udp) · [Alle Funktionen](/de/features)

![TCP-Server, der auf mehrere Clients wartet](../../assets/screenshots/en/screenshot_server.png)

## Für wen es gedacht ist

- **Erreichbarkeitsprüfungen**: bestätigen, dass ein Dienst lauscht und eine Firewall ihn zulässt
- **Client-/Server-Simulation**: den Pfad prüfen, bevor echte Geräte oder Dienste existieren
- **Multi-NIC-Hosts**: eine lokale Adresse binden und die verwendete Quell-IP prüfen
- **Protokollintegration**: rohe Bytes ohne Framework-Rauschen austauschen

## Was das Tool abdeckt

| Fähigkeit | Beschreibung |
| ---- | ---- |
| TCP-Client | Mit `ip:port` verbinden und Handshake sowie Verkehr prüfen |
| TCP-Server | Auf einem lokalen Port lauschen und mehrere Verbindungen verwalten |
| UDP-Client | Datagramme an ein Ziel senden, ohne zu verbinden |
| UDP-Server | Lokal lauschen und die Quelladresse jedes Datagramms anzeigen |
| Lokales Binden | Quell- oder Listening-Adresse für Multi-NIC-Hosts wählen |
| IPv4 / IPv6 | Beide Adressfamilien werden unterstützt |

## Häufige Fehlerbehebungsabläufe

### Der Port verbindet nicht

1. Verbinden Sie sich mit einem TCP-Client mit dem Ziel-`ip:port`
2. Verbindung abgelehnt: Der Host ist erreichbar, aber nichts lauscht
3. Timeout: eher ein Firewall-Drop, ein Routing-Problem oder eine falsche Adresse
4. Starten Sie einen lokalen TCP-Server auf demselben Port, um das Tool selbst auszuschließen

### Das Lauschen schlägt fehl

- Ein anderer Prozess belegt den Port bereits; testen Sie mit einem hohen Port
- Ports unter 1024 erfordern auf manchen Systemen erhöhte Rechte
- Die gebundene Adresse gehört zu keiner lokalen Schnittstelle
- Sicherheitssoftware blockiert den Lauschvorgang

### Daten kommen an, sind aber unlesbar

Wechseln Sie in den Hex-Modus, um rohe Bytes zu prüfen. Bei eingehenden Push-Daten beachten Sie, dass TCP ein Byte-Stream ist und ggf. [Framing-Decoder](/de/tcp-sticky-packet) benötigt.

![Erstellen einer Socket-Verbindung](../../assets/screenshots/en/screenshot_new_client.png)

## Kein Tool für serielle Schnittstellen

Ein Socket-Debug-Tool arbeitet mit Netzwerkendpunkten; ein serieller Assistent arbeitet mit COM-Ports, Baudraten und seriellen Frames. Sie lösen Probleme auf unterschiedlichen Ebenen. NetAssistant debuggt **nicht** serielle Schnittstellen oder Unix-Domain-Sockets. Für RS-232/RS-485, AT-Befehle über serielle Schnittstellen oder lokale Interprozess-Sockets verwenden Sie ein serielles Tool oder die Bordwerkzeuge des Betriebssystems.

## Schnellstart

1. Legen Sie eine Verbindung an und wählen Sie TCP oder UDP, Client oder Server
2. Geben Sie Zieladresse und Port oder den Listening-Port ein
3. Binden Sie auf Multi-NIC-Hosts optional eine lokale Adresse
4. Geben Sie nach dem Verbinden oder Lauschen eine Payload ein und wählen Sie Text oder Hex
5. Beobachten Sie Nachrichten und Verbindungszustand und exportieren Sie bei Bedarf das Log

## FAQ

### Wofür ist ein Socket-Debug-Tool gedacht?

Für die direkte Arbeit mit TCP/UDP-Endpunkten: verbinden, lauschen, rohe Bytes austauschen und den Verbindungszustand prüfen.

### Können damit serielle Schnittstellen oder Unix-Domain-Sockets debuggt werden?

Nein. Es werden nur TCP/UDP/MQTT-Netzwerkverbindungen unterstützt.

### Was tun, wenn das Lauschen auf einem Port fehlschlägt?

Prüfen Sie Port-Belegung, Berechtigungen, gebundene Adresse und Firewall-Regeln; ein hoher Port schließt Berechtigungsprobleme schnell aus.

### Kann getestet werden, ob ein Port erreichbar ist?

Ja. Eine erfolgreiche TCP-Verbindung bedeutet, dass der Port erreichbar ist; „refused“ deutet meist auf keinen Listener hin, ein Timeout auf ein Firewall- oder Routing-Problem.

## Verwandte Seiten

- [TCP-Debug-Tool](/de/tcp-debug-tool)
- [UDP-Debug-Tool](/de/udp-debug-tool)
- [TCP-Sticky-Packets](/de/tcp-sticky-packet)
- [Windows-Netzwerk-Debugging-Tool](/de/windows-network-debug-tool)
- [Alle Funktionen](/de/features)
- [NetAssistant herunterladen](/de/download)
