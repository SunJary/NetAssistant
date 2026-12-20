---
title: "MQTT TLS einrichten: Prüfung, selbstsignierte Zertifikate und mTLS"
description: "MQTT-TLS in NetAssistant: Systemstammzertifikate, benutzerdefinierte CA oder übersprungene Prüfung, selbstsignierte Zertifikate, gegenseitige Authentifizierung und ALPN – plus Lösungen für TLS-Handshake-Fehler."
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
            "name": "Welchen Port verwendet MQTT TLS?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "TLS verwendet üblicherweise 8883 (mqtts) und 8084 (wss), während einfaches MQTT 1883 (mqtt) und 8083 (ws) nutzt. Übertragung und Port müssen zusammenpassen, sonst schlägt die Verbindung während des Handshakes fehl."
            }
          },
          {
            "@type": "Question",
            "name": "Erfordern selbstsignierte Zertifikate immer das Überspringen der Prüfung?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Nein. Sicherer ist es, das PEM der privaten CA unter Benutzerdefinierte CA einzutragen, damit der Client die Zertifikatskette des Brokers prüft; überspringen Sie die Prüfung nur zur temporären Fehlersuche, wenn keine CA-Datei verfügbar ist."
            }
          },
          {
            "@type": "Question",
            "name": "Ist das Überspringen der Zertifikatsprüfung sicher?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Der Datenverkehr bleibt verschlüsselt, aber die Identität des Brokers wird nicht geprüft, sodass Man-in-the-Middle-Angriffe möglich sind. Nutzen Sie dies nur in lokalen oder Testumgebungen, niemals in der Produktion."
            }
          },
          {
            "@type": "Question",
            "name": "Unterstützt NetAssistant gegenseitige Authentifizierung?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ja. Stellen Sie ein Client-Zertifikat und einen privaten Schlüssel bereit (PEM, PKCS#8, PKCS#1 oder SEC1, als Paar), um mTLS abzuschließen; der Broker muss die passende Einstellung wie require_certificate aktivieren."
            }
          },
          {
            "@type": "Question",
            "name": "Wird der Zertifikatsinhalt in der Konfiguration gespeichert?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Nein. Die Verbindungskonfiguration speichert nur Zertifikatsdateipfade, nicht den PEM-Inhalt, und der private Schlüssel wird niemals in die Konfigurationsdatei geschrieben."
            }
          }
        ]
      }
---

# MQTT TLS: Zertifikatsprüfung, selbstsignierte Zertifikate und gegenseitige Authentifizierung

Öffentliche Netze, Cloud-IoT-Plattformen und die meisten Produktions-Broker verlangen verschlüsselte Verbindungen. Der MQTT-Client von NetAssistant nutzt unter 3.1.1 und 5.0 dieselben TLS-Einstellungen: Port festlegen, einen Prüfmodus wählen und bei Bedarf ein Client-Zertifikat ergänzen. Abgelaufene Zertifikate, Hostnamen-Konflikte und nicht vertrauenswürdige Ketten erscheinen als lesbare Handshake-Fehler.

![MQTT-TLS-Einstellungen: Zertifikatsprüfmodi und Client-Zertifikat](../../assets/screenshots/en/screenshot_mqtt_advanced.png)

## Wann Sie TLS benötigen

- Der Broker lauscht auf 8883 (`mqtts`) oder 8084 (`wss`), oder die Cloud-Plattform verlangt ausdrücklich TLS
- Der Datenverkehr verläuft über das öffentliche Internet, ein externes Firmennetz oder unsicheres WLAN
- Die Plattform verlangt gegenseitige Authentifizierung, sodass der Client ein Zertifikat vorlegen muss
- Beim lokalen Debuggen dürfen Sie Klartext auf 1883 nutzen; sobald es funktioniert, stellen Sie die Übertragung auf `mqtts://` oder `wss://` um und testen erneut, bevor Sie live gehen

> MQTT over WebSocket wird ebenfalls unterstützt: `wss://` verwendet dieselben drei Prüfmodi und dieselbe gegenseitige Authentifizierung wie `mqtts://`, und der WebSocket-Pfad ist standardmäßig `/mqtt`. Ein eigenständiger WebSocket-Protokoll-Client wird weiterhin nicht bereitgestellt.

## Drei Modi der Zertifikatsprüfung

| Modus | Einsatz | Verhalten |
| ---- | ---- | ---- |
| Systemstammzertifikate (Standard) | Das Broker-Zertifikat stammt von einer öffentlichen CA | Prüfung gegen die Vertrauenskette des Betriebssystems |
| Benutzerdefinierte CA | Private CA, private Zertifikatskette, interne Unternehmens-CA | Liest die angegebene PEM-Datei zur Prüfung der Kette |
| Prüfung überspringen | Temporäre Fehlersuche, selbstsigniertes Zertifikat ohne CA-Datei | Keine Identitätsprüfung; der Datenverkehr bleibt verschlüsselt |

Die benutzerdefinierte CA ist sicherer als das Überspringen der Prüfung: Sie behält die Verschlüsselung bei und bestätigt zugleich, dass Sie den richtigen Broker erreicht haben. Nach der Auswahl klicken Sie auf „Datei wählen“, um den PEM-Pfad einzutragen.

## Konfigurationsschritte

1. Setzen Sie den Port auf den TLS-Port des Brokers, üblicherweise `8883` für `mqtts` oder `8084` für `wss`.
2. Stellen Sie die **Übertragung** auf **mqtts://** oder **wss://** um.
3. Wählen Sie einen Prüfmodus für die Zertifikatsquelle; bei einer privaten CA verweisen Sie auf deren PEM-Datei.
4. Wenn der Broker gegenseitige Authentifizierung verlangt, tragen Sie Client-Zertifikat und privaten Schlüssel ein (PEM, als Paar).
5. Wenn der Broker ALPN verlangt, geben Sie die Protokollnamen kommagetrennt ein, zum Beispiel `mqtt`; lassen Sie das Feld leer, um sie auszulassen.
6. Klicken Sie auf Verbinden; schlägt der Handshake fehl, prüfen Sie wie angezeigt Port, Zertifikatskette und Hostname.

Zertifikatspfade werden mit der Verbindungskonfiguration gespeichert, der PEM-Inhalt und der private Schlüssel jedoch nicht.

## Test mit einem selbstsignierten Zertifikat

Um TLS lokal zu prüfen, erzeugen Sie ein Zertifikat mit SAN, um einen Hostnamen-Konflikt zu vermeiden:

```bash
openssl req -x509 -newkey rsa:2048 -nodes -days 365 \
  -keyout server.key -out server.crt \
  -subj "/CN=broker.local" \
  -addext "subjectAltName=DNS:broker.local,IP:127.0.0.1"
```

Eine minimale TLS-Konfiguration für Mosquitto:

```ini
listener 8883
cafile ca.crt
certfile server.crt
keyfile server.key
```

Verbinden Sie den Client mit `broker.local:8883` (oder `127.0.0.1:8883`), wählen Sie Benutzerdefinierte CA und verweisen Sie auf die CA-Datei. Wenn Sie ein einzelnes selbstsigniertes Zertifikat verwenden, können Sie auch direkt auf `server.crt` als CA-Datei verweisen. Verwenden Sie „Prüfung überspringen (unsicher)“ nur, wenn keine Zertifikatsdatei beschafft werden kann.

## Gegenseitige Authentifizierung (mTLS)

Nachdem der Broker `require_certificate true` aktiviert hat, muss der Client ein Zertifikat vorlegen, das von einer vertrauenswürdigen CA signiert wurde:

1. Bereiten Sie das Client-Zertifikat, den privaten Schlüssel und die ausstellende CA vor.
2. Tragen Sie in den Verbindungseinstellungen die Pfade für Client-Zertifikat und privaten Schlüssel ein; beide müssen als Paar angegeben werden.
3. Privatschlüssel im Format PKCS#8, PKCS#1 und SEC1 werden unterstützt; verschlüsselte Schlüssel müssen zuerst entschlüsselt oder in einer unverschlüsselten Fassung bereitgestellt werden.
4. Wählen Sie den CA-Prüfmodus entsprechend der Herkunft des Broker-Zertifikats; Client- und Broker-Zertifikat können von derselben CA stammen.

## ALPN

Einige Broker oder Gateways verlangen eine TLS-ALPN-Aushandlung. Geben Sie die Protokollnamen im ALPN-Feld kommagetrennt ein; wenn Sie unsicher sind, lassen Sie das Feld leer, damit der Client kein ALPN sendet und die Aushandlung nicht fehlschlagen kann.

## Häufige Handshake-Fehler

| Meldung | Ursache | Behebung |
| ---- | ---- | ---- |
| certificate verify failed / unknown CA | Die Zertifikatskette ist nicht vertrauenswürdig | Wechseln Sie zu Benutzerdefinierte CA und verweisen Sie auf die richtige CA-Datei |
| hostname mismatch | Die Verbindungsadresse steht nicht im SAN des Zertifikats | Verbinden Sie sich über die Domain im Zertifikat, oder stellen Sie das Zertifikat neu aus |
| certificate expired | Das Zertifikat ist abgelaufen | Erneuern Sie es; überspringen Sie die Prüfung während der Fehlersuche vorübergehend |
| Broker requires a client certificate | Gegenseitige Authentifizierung ist aktiviert | Ergänzen Sie Client-Zertifikat und privaten Schlüssel |
| handshake failure | Übertragung und Port passen nicht, der WebSocket-Pfad ist falsch oder ALPN weicht ab | Nutzen Sie mqtts:// (8883) oder wss:// (8084) für TLS und mqtt:// (1883) oder ws:// (8083) für Klartext; passen Sie den WebSocket-Pfad an; setzen Sie ALPN wie vom Broker verlangt |

Weitere Verbindungs- und Abonnementprobleme finden Sie unter [MQTT-Fehlersuche](/de/mqtt-troubleshooting).

## Sicherheitsempfehlungen

- Verwenden Sie „Prüfung überspringen“ nicht in der Produktion
- Bewahren Sie private Schlüssel getrennt mit eingeschränkten Dateiberechtigungen auf und checken Sie sie niemals in ein Repository ein
- Rotieren Sie Zertifikate vor dem Ablauf; der Client benötigt nur die aktualisierten Dateipfade
- Bevorzugen Sie Zertifikate mit SAN, statt sich auf den Common Name zu verlassen
- Stellen Sie bei gegenseitiger Authentifizierung für jedes Gerät und jeden Entwickler ein eigenes Client-Zertifikat aus

## FAQ

### Welchen Port verwendet MQTT TLS?

TLS verwendet üblicherweise 8883 (mqtts) und 8084 (wss), während einfaches MQTT 1883 (mqtt) und 8083 (ws) nutzt. Übertragung und Port müssen zusammenpassen, sonst schlägt die Verbindung während des Handshakes fehl.

### Erfordern selbstsignierte Zertifikate immer das Überspringen der Prüfung?

Nein. Sicherer ist es, das PEM der privaten CA unter Benutzerdefinierte CA einzutragen, damit der Client die Zertifikatskette des Brokers prüft; überspringen Sie die Prüfung nur zur temporären Fehlersuche, wenn keine CA-Datei verfügbar ist.

### Ist das Überspringen der Zertifikatsprüfung sicher?

Der Datenverkehr bleibt verschlüsselt, aber die Identität des Brokers wird nicht geprüft, sodass Man-in-the-Middle-Angriffe möglich sind. Nutzen Sie dies nur in lokalen oder Testumgebungen, niemals in der Produktion.

### Unterstützt NetAssistant gegenseitige Authentifizierung?

Ja. Stellen Sie ein Client-Zertifikat und einen privaten Schlüssel bereit (PEM, PKCS#8, PKCS#1 oder SEC1, als Paar), um mTLS abzuschließen; der Broker muss die passende Einstellung wie require_certificate aktivieren.

### Wird der Zertifikatsinhalt in der Konfiguration gespeichert?

Nein. Die Verbindungskonfiguration speichert nur Zertifikatsdateipfade, nicht den PEM-Inhalt, und der private Schlüssel wird niemals in die Konfigurationsdatei geschrieben.

## Verwandte Seiten

- TLS-Einstellungen und Oberflächenreferenz: [MQTT-Client](/de/mqtt-client)
- Fehlersuche bei Handshake-Fehlern: [MQTT-Fehlersuche](/de/mqtt-troubleshooting)
- Vom Verbinden zur ersten Nachricht: [MQTT-Anleitung](/de/guide/mqtt)
- [NetAssistant herunterladen](/de/download)
