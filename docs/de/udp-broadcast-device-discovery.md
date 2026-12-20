---
title: "Leitfaden zur UDP-Broadcast-Geräteerkennung"
description: "Geräte im LAN per UDP-Broadcast erkennen: Erkennungs-Payload senden, jede Antwort empfangen und unerwartete Quelladressen hervorheben, plus Fehlerbehebung."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@graph": [
          {
            "@type": "Article",
            "headline": "UDP-Broadcast-Geräteerkennung: Leitfaden für LAN-Debugging",
            "description": "Wie UDP-Broadcast-Geräteerkennung funktioniert, welche Broadcast-Adresse zu verwenden ist, wie man sie debuggt und wie NetAssistant jede Antwort sichtbar hält.",
            "inLanguage": "de",
            "datePublished": "2026-11-11",
            "dateModified": "2026-11-11",
            "author": { "@type": "Organization", "name": "NetAssistant" },
            "publisher": { "@type": "Organization", "name": "NetAssistant" },
            "mainEntityOfPage": "https://netassistant.trydo.top/de/udp-broadcast-device-discovery"
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Welche UDP-Broadcast-Adresse sollte ich verwenden?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Verwenden Sie die subnetzgerichtete Broadcast-Adresse wie 192.168.1.255 für 192.168.1.0/24 oder 255.255.255.255. Broadcast überschreitet standardmäßig keine Router."
                }
              },
              {
                "@type": "Question",
                "name": "Warum erhalte ich nach dem Senden eines Broadcasts keine Antworten?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Prüfen Sie Broadcast-Adresse und Port, ob das Gerät nur auf Multicast lauscht, die lokale Firewall, das Subnetz und das Format des Erkennungs-Payloads. Bestätigen Sie mit einem Paketmitschnitt, dass der Broadcast gesendet wurde."
                }
              },
              {
                "@type": "Question",
                "name": "Sollte ich Broadcast oder Multicast verwenden?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Broadcast ist einfacher, aber auf ein LAN beschränkt; Multicast spart Bandbreite und kann Subnetze überschreiten, was für größere oder komplexere Netzwerke geeignet ist."
                }
              },
              {
                "@type": "Question",
                "name": "Filtert NetAssistant Antworten von unerwarteten Adressen?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Nein. Jede Antwort wird angezeigt, und unerwartete Quellen werden hellrot mit einem Tooltip hervorgehoben."
                }
              },
              {
                "@type": "Question",
                "name": "Kann ich an mehrere Geräte gleichzeitig senden?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Broadcast erreicht jedes Gerät im selben Subnetz. Für gezielte Sendungen fügen Sie im UDP-Server-Modus manuell Client-Adressen hinzu."
                }
              }
            ]
          }
        ]
      }
---

# UDP-Broadcast-Geräteerkennung: Leitfaden für LAN-Debugging

Beim Bau von HMIs, IoT-Produkten oder Embedded-Geräten müssen Sie oft zunächst herausfinden, was im LAN vorhanden ist. Geräte haben möglicherweise keinen Bildschirm, beziehen ihre IP per DHCP und unterstützen kein mDNS. **UDP-Broadcast-Erkennung** ist die übliche Lösung: einen Erkennungs-Payload an die Broadcast-Adresse senden, und jedes Gerät antwortet mit seiner IP, seinem Port und seinen Fähigkeiten.

Den Broadcast zu senden ist einfach. Jede Antwort zu empfangen ist der schwierige Teil. Viele Debugging-Tools filtern Antworten nach der Zieladresse, sodass Antworten anderer Geräte verschwinden. NetAssistant zeigt alle an und markiert die unerwarteten Quellen.

> [NetAssistant herunterladen](/de/download) · [TCP/UDP-Anleitung](/de/guide/tcp-udp) · [Alle Funktionen](/de/features)

![UDP-Broadcast-Antworten mehrerer Geräte](../../assets/screenshots/en/screenshot_udp_broadcast.png)

## So funktioniert UDP-Broadcast-Erkennung

UDP ist verbindungslos. Ein Broadcast sendet ein Datagramm an jeden Host im selben Subnetz. Die Erkennung hat üblicherweise drei Schritte:

1. Der Host sendet einen Erkennungs-Payload an die Broadcast-Adresse und den vereinbarten Port
2. Geräte antworten mit ihrer IP, ihrem Port, ihrer Geräte-ID und ihren Fähigkeiten
3. Der Host sammelt die Antworten in einer Geräteliste

Häufige Broadcast-Adressen:

| Adresse | Bedeutung | Hinweise |
| ---- | ---- | ---- |
| `255.255.255.255` | Begrenzter Broadcast | Bleibt im lokalen Subnetz; am häufigsten |
| `192.168.1.255` | Subnetzgerichteter Broadcast | Verwenden Sie Ihr tatsächliches Subnetz, z. B. `192.168.1.x/24` |
| `224.0.0.1` usw. | Multicast-Adresse | Kein Broadcast; Geräte müssen der Gruppe beitreten |

Broadcast überschreitet standardmäßig **keine Router**. Wenn sich Geräte in einem anderen Subnetz befinden, konfigurieren Sie gerichteten Broadcast, verwenden Sie Multicast oder weichen Sie auf Unicast-Probing aus.

## Geräteerkennung mit NetAssistant

### 1. Einen UDP-Client anlegen

Legen Sie eine Verbindung an, wählen Sie UDP und die Client-Rolle. Setzen Sie die Remote-Adresse auf die Broadcast-Adresse (zum Beispiel `192.168.1.255`) und den Port, den das Geräteerkennungsprotokoll verwendet.

### 2. Den Erkennungs-Payload senden

Geben Sie den vom Gerät erwarteten Payload im Text- oder Hex-Modus ein und senden Sie ihn. Warten Sie dann auf Antworten.

### 3. Jede Geräteantwort sehen

NetAssistant filtert Antworten nicht nach Zieladresse: Jede Geräteantwort erscheint in der Empfangsansicht. Antworten von unerwarteten Quelladressen werden **hellrot** hervorgehoben, mit einem Tooltip „Antwort von unerwarteter Adresse“ beim Überfahren.

So verlieren Sie weder die Antworten anderer Geräte noch verwechseln Sie sie mit der eingegebenen Zieladresse.

### 4. Geräteadressen kopieren

Doppelklicken Sie auf die Quelle einer Nachricht, um `ip:port` zu kopieren, was das Einfügen von Gerätedetails in eine Konfiguration oder ein Ticket erleichtert.

### 5. Clients im UDP-Server-Modus manuell hinzufügen

UDP ist verbindungslos, daher kann ein UDP-Server Clients nicht automatisch erkennen. Klicken Sie im Server-Modus auf `[+ Client hinzufügen]`, geben Sie die Ziel-IP und den Port ein und senden Sie proaktiv an dieses Gerät.

![Einen UDP-Client im Server-Modus manuell hinzufügen](../../assets/screenshots/en/screenshot_udp_add_client.png)

## Fehlerbehebung bei fehlenden Antworten

- **Falsche Broadcast-Adresse**: Bestätigen Sie Ihr Subnetz; `192.168.1.0/24` bedeutet üblicherweise `192.168.1.255`
- **Falscher Port**: Der Erkennungsport kann vom Dienstport abweichen; prüfen Sie die Gerätedokumentation
- **Gerät verwendet Multicast**: Ein Broadcast erreicht keinen Listener, der nur auf Multicast hört
- **Firewall**: Erlauben Sie den UDP-Port auf dem Host
- **Anderes Subnetz**: Broadcast überschreitet keine Router
- **Falsches Payload-Format**: Manche Geräte erfordern einen Magic-Wert, eine Länge oder eine Prüfsumme
- **Falsche Schnittstelle**: Stellen Sie auf Multi-NIC-Hosts sicher, dass der Broadcast die richtige Schnittstelle verlässt

## Broadcast vs. Multicast

| Dimension | UDP-Broadcast | UDP-Multicast |
| ---- | ---- | ---- |
| Komplexität | Niedrig | Mittel; Geräte müssen einer Gruppe beitreten |
| Reichweite | Ein Subnetz | Kann Subnetze mit IGMP-Unterstützung überschreiten |
| Auswirkung auf die Bandbreite | Jeder Host im LAN empfängt ihn | Nur Gruppenmitglieder verarbeiten ihn |
| Skalierung | Kleine, einfache Netzwerke | Viele Geräte oder komplexe Netzwerke |
| Typischer Einsatz | LAN-Erkennung, DHCP | Streaming, Gerätecluster, Dienstermittlung |

Für ein kleines, einfaches LAN reicht Broadcast. Bei vielen Geräten oder gerouteten Netzwerken bevorzugen Sie Multicast.

## FAQ

### Welche UDP-Broadcast-Adresse sollte ich verwenden?

Verwenden Sie die subnetzgerichtete Broadcast-Adresse wie `192.168.1.255` für `192.168.1.0/24` oder `255.255.255.255`. Broadcast überschreitet standardmäßig keine Router.

### Warum erhalte ich nach dem Senden eines Broadcasts keine Antworten?

Prüfen Sie Broadcast-Adresse und Port, ob das Gerät nur auf Multicast lauscht, die lokale Firewall, das Subnetz und das Format des Erkennungs-Payloads. Bestätigen Sie mit einem Paketmitschnitt, dass der Broadcast gesendet wurde.

### Sollte ich Broadcast oder Multicast verwenden?

Broadcast ist einfacher, aber auf ein LAN beschränkt; Multicast spart Bandbreite und kann Subnetze überschreiten, was für größere oder komplexere Netzwerke geeignet ist.

### Filtert NetAssistant Antworten von unerwarteten Adressen?

Nein. Jede Antwort wird angezeigt, und unerwartete Quellen werden hellrot mit einem Tooltip hervorgehoben.

### Kann ich an mehrere Geräte gleichzeitig senden?

Broadcast erreicht jedes Gerät im selben Subnetz. Für gezielte Sendungen fügen Sie im UDP-Server-Modus manuell Client-Adressen hinzu.

## Verwandte Seiten

- [TCP/UDP-Debugging-Anleitung](/de/guide/tcp-udp)
- [UDP-Debug-Tool](/de/udp-debug-tool)
- [TCP/UDP-Lasttests](/de/tcp-stress-test)
- [NetAssist-Alternative im Vergleich](/de/compare/netassist)
- [NetAssistant herunterladen](/de/download)
