---
title: "Changelog – alle Versionen und Updates"
description: "NetAssistant-Changelog: TCP-Decoder, UDP-Broadcast-Geräteerkennung, Lasttests, mehrsprachige Oberfläche und Hex-Editor für Windows, Linux und macOS."
---

# Changelog

Alle offiziellen Versionshinweise werden auf der Seite [GitHub Releases](https://github.com/sunjary/netassistant/releases) veröffentlicht.

## v1.6.2 <Badge type="tip" text="2026-12-26" />

Fehlerbehebungen und Verbesserungen:

- Behoben: Die Scrollleiste der Nachrichtenliste verdeckte rechtsbündige gesendete Nachrichtenblasen; die Liste reserviert jetzt einen eigenen Rand für die Scrollleiste, und der Abstand rechts ist ausgewogen

## v1.6.1 <Badge type="tip" text="2026-12-25" />

Fehlerbehebungen und Verbesserungen:

- Behoben: Die Popups für Feldauswahl und Variablenauswahl in Dialogen wurden von der Dialogebene verdeckt und ignorierten Klicks; sie erscheinen jetzt über dem Dialog

## v1.6.0 <Badge type="tip" text="2026-12-21" />

- **Nachrichtenanzeige-Pipeline**: Jede Empfangsverbindung kann eine kleine Pipeline ausführen, die den Rohframe in lesbaren Text umwandelt
  - Zeilenbasierte Schritte mit implizitem Hauptwert, `let`-Bindungen, benannten Argumenten und `|>`-Pipes; die Pipeline wirkt nur auf die Anzeige – die Bytes auf der Leitung und die Hex-Ansicht bleiben unverändert
  - 114 eingebaute Funktionen: Base64-, Hex-, URL-, GBK- und UTF-8-Codecs; SM4 / AES / DES3 / ChaCha20 / RC4 in ECB / CBC / CTR / CFB / OFB / GCM mit PKCS#7-, Null- und ohne Padding; SM3 / SHA-1 / SHA-256 / SHA-512 / MD5 / HMAC / CRC16 / CRC32; zlib-Komprimierung und -Dekomprimierung; JSON-Pfade lesen, schreiben und zusammenführen; Zeitparsing und -formatierung; Regex-Erfassung; Bedingungen und Typprüfungen
  - Die Prüfung beim Speichern meldet unbekannte Funktionen, falsche Argumentnamen oder -anzahlen, undefinierte Variablen und nicht hinterlegte Schlüssel mit Schritt und Spalte; der Editor zeigt vor dem Speichern Wert und Typ jedes Schritts
- **Pipeline-Editor**: zweigeteilter Editor mit durchsuchbarer Funktionsliste (Tag-Filter, Doppelklick zum Einfügen, Inline-Dokumentation), einem Schlüssel-Tab, einer Schrittvorschau für die ausgewählte Nachricht und einem integrierten Sprachhilfe-Fenster
- **Schlüsselverwaltung**: benannte Schlüssel als `secret.name`
  - Schlüssel werden als Rohtext gespeichert und nie in die Pipeline geschrieben; genutzt werden die Windows-Anmeldeinformationsverwaltung und der macOS-Schlüsselbund, sonst eine lokale Datei mit Warnung vor fehlender Verschlüsselung
  - Vorschauen zeigen `***`, und eine Pipeline kann keinen Schlüssel selbst ausgeben
- **Anzeigemodi und Pipeline-Status**: Die Nachrichtenliste wechselt zwischen Rohframe und Pipeline-Ergebnis; jede Nachricht trägt ein Erfolgs- oder Fehler-Badge, ein Fehler nennt den betroffenen Schritt und den Grund
- **Diagramme**: Pipeline-Werte als Live-Zeitreihe
  - **Diagrammdialog**: x und y über Pipeline-Ausdrücke festlegen und vor dem Speichern mit der zuletzt empfangenen Nachricht prüfen; ein Fehler wird gegen Achse und Spalte gemeldet, nicht gegen einen Pipeline-Schritt
  - **Feldauswahl und Vorlagen**: die Felder der zuletzt empfangenen Nachricht werden aufgelistet (JSON-Blätter bis drei Ebenen tief, höchstens 20 pro Achse) und mit einem Klick als `float(json_parse["a"]["b"])` eingefügt; vier Vorlagen und eine Live-Prüfung ersparen das Tippen beider Achsen
  - **Aus einer Nachricht zeichnen**: Das Kontextmenü der Nachrichtenblase setzt jedes Feld dieser Nachricht direkt als y-Achse
  - **Diagramm-Dock**: bleibt unter der Nachrichtenliste (standardmäßig 240px), lässt sich über die Oberkante in der Höhe ziehen, per Doppelklick zurücksetzen und auf eine 36px hohe Zeile einklappen, die Sparkline, Verkehrsstatistik und Fehler-Badge behält; die x-Achse zeigt die letzten 50 (Standard), 100, 500 oder 2000 Punkte
- **Verbindungs-Seitenleiste**: neu aufgebaut mit durchsuchbarer Liste und einklappbarer Info-Leiste
  - **Suche**: filtert Verbindungen nach Name, Adresse oder Port, mit Protokoll-Chips (Alle plus jede Protokollart mit Anzahl) und einem ausdrücklichen Zustand „Keine passenden Verbindungen“
  - **Eingeklappte Leiste**: das Infofenster klappt auf eine 28px breite Icon-Leiste zusammen, die Protokoll-Badge, einen dreistufigen Statuspunkt, Log- und Autoantwort-Schalter, Bearbeiten, Client-Liste und Abonnements behält; beim Überfahren erklärt ein Tooltip den Zustand, und der eingeklappte Zustand wird gemerkt
  - **Infofenster**: Eigenschaften, Verkehr und Funktionen sind in beschriftete Zeilen getrennt; gesendet / empfangen / gesamt erscheinen als große Zahlen, eine aktive Verbindung zeigt zusätzlich Laufzeit und Wiederverbindungen, und die letzten drei Fehler bleiben sichtbar
- **Changelog-Link**: Der Hinweis auf eine neue Version öffnet die Release-Notes in der aktuellen UI-Sprache, bevor installiert wird
- **Vollständige Abdeckung in sieben Sprachen**: Validierungs- und Laufzeitfehler der Pipeline, Netzwerkfehler beim Binden und Senden/Empfangen, Beschriftungen beim TXT/CSV-Export, Zusammenfassung und Kopfzeilen des Lasttest-CSV-Berichts sowie Antwortregel-Zusammenfassungen und Inline-Statustexte folgen jetzt der UI-Sprache
  - Beim Wechsel der UI-Sprache wird auch der Platzhalter des Verbindungssuchfelds in der Seitenleiste aktualisiert, statt die alte Sprache zu behalten
  - Bei nicht-chinesischer UI nutzt das Pipeline-Hilfefenster die englische Dokumentation, und Funktionsbeschreibungen sowie die Suche im Funktionspanel unterstützen Englisch
- **Dokumentation**: [Sprachreferenz](/de/pipeline-language) und ein [Kochbuch](/de/pipeline-cookbook) mit 8 Rezepten und einem Fünf-Minuten-Einstieg, alle durch Tests abgesichert
  - Auch englische Ausgaben der [Sprachreferenz](/pipeline-language) und des [Kochbuchs](/pipeline-cookbook) sind enthalten; die integrierte Hilfe nutzt sie bei nicht-chinesischer UI

Fehlerbehebungen und Verbesserungen:

- Die Changelog-Schaltfläche im Update-Dialog verschwindet nicht mehr, während ein manueller Download läuft
- Behoben: Die MQTT-Themenfilter-Schaltfläche und die Pipeline-Ansichts-Chips wurden in schmalen Fenstern oder bei langen Namen abgeschnitten; die Kopfzeile bricht jetzt um, Chips werden mit Auslassungspunkten gekürzt und zeigen den vollständigen Namen im Tooltip
- Das Rendering wurde auf gpui-kit 1.1 aktualisiert und das gpui-fast-Backend wiederhergestellt, wodurch Bildaussetzer unter Windows behoben werden

## v1.5.2 <Badge type="tip" text="2026-12-05" />

- **MQTT über WebSocket und Verbindungsschema**: MQTT-Verbindungen können nun über WebSocket laufen, ausgewählt über ein neues Verbindungsschema im Verbindungsdialog
  - **Vier Schemata**: `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) und `wss://` (8084); beim Wechsel wird der jeweilige Standardport eingetragen
  - **WebSocket-Pfad**: `ws://` und `wss://` zeigen ein Pfadfeld (Standard `/mqtt`); ein fehlender führender `/` wird ergänzt, Query-Strings bleiben erhalten
  - **TLS unverändert**: `wss://` nutzt dieselben Modi Systemwurzeln / eigene CA / Prüfung überspringen sowie gegenseitige Authentifizierung wie `mqtts://`
  - Gespeicherte Verbindungen bleiben auf TCP und benötigen keine Migration
- **MQTT-Themenbaum und Filter**: Die MQTT-Seitenleiste wechselt zwischen Abonnements und Themen, jeweils mit Anzahl
  - In der aktuellen Sitzung gesehene Topics werden nach `/`-Hierarchie gruppiert, jeder Knoten zeigt die Nachrichtenanzahl
  - Bei höchstens 20 Topics wird der Baum vollständig geöffnet, darüber nur die Wurzelknoten; der Pfeil klappt eine Ebene auf
  - Klick auf ein Blatt filtert exakt auf dieses Topic, Klick auf einen Zweig auf das Präfix (`path/#`); erneuter Klick oder Alle Themen hebt den Filter auf, bei aus dem Nachrichtenlimit gefallenen Topics wird er automatisch zurückgesetzt
  - Der Baum zeigt die in dieser Sitzung empfangenen und gesendeten Topics, keinen vollständigen Retained-Scan des Brokers
- **Trefferhervorhebung in Sprechblasen**: Zusätzlich zur Zeilenhervorhebung werden Suchtreffer im Text jeder Nachricht markiert, bis zu 200 Treffer pro Nachricht
- **Automatische Updates in der App**
  - Beim Start wird das Update-Manifest geprüft (Entwicklungsbuilds überspringen dies), das Paket wird im Hintergrund mit Fortschritt geladen
  - Downloads werden gegen die SHA-256 aus dem Manifest geprüft und nur von https-Adressen unter github.com, objects.githubusercontent.com, release-assets.githubusercontent.com und codeload.github.com akzeptiert
  - Das Update wird beim Beenden installiert, alternativ sofort über Neu starten und aktualisieren
  - Unterstützt Windows x64, macOS universal und Linux x86_64 AppImage; andere Plattformen fallen auf den manuellen Download zurück
  - Ein vor der Installation geschriebener Beleg meldet beim nächsten Start „Auf vX aktualisiert“ oder „Das letzte Update wurde nicht abgeschlossen“
- **Sieben Oberflächensprachen**: 日本語, Deutsch, Русский, Português (Brasil) und Español kommen zu Chinesisch und Englisch hinzu; die Auswahl im Sprachmenü wird gespeichert

## v1.5.1 <Badge type="tip" text="2026-11-23" />

- **Zufallsdatengenerierung**: Die Toolbox erhält eine Gruppe Zufall für UUIDs, Zufallszeichenketten und chinesische nationale Krypto-Schlüssel
  - **UUID / Zeichenketten**: UUID v4 in der standardmäßigen 36-Zeichen-Form oder als 32-Zeichen-Variante ohne Bindestriche; Hex-Zeichenketten (Großbuchstaben optional) und Dezimalziffern von 1 bis 1024 Zeichen; ein benutzerdefinierter Zeichensatz über Kontrollkästchen (Ziffern / Kleinbuchstaben / Großbuchstaben / Symbole) mit Ausschluss mehrdeutiger Zeichen sowie den Voreinstellungen Zufälliges Passwort / Buchstaben + Ziffern
  - **SM2-/SM4-Schlüssel**: SM2 erzeugt einen privaten Schlüssel (64 Hex-Zeichen) und einen unkomprimierten SEC1-Public-Key (130 Hex-Zeichen, beginnend mit 04); SM4 erzeugt einen 16-Byte-Schlüssel und IV (je 32 Hex-Zeichen)
  - **Stapel und Kopieren**: 1–100 Werte auf einmal erzeugen, dann einzelne Zeilen oder alle auf einmal kopieren; Ergebnisse werden als Momentaufnahme festgehalten und nur beim Klick auf Erzeugen aktualisiert, während eine Parameteränderung das vorherige Ergebnis löscht
  - Alles nutzt den CSPRNG des Betriebssystems mit Rejection Sampling, um Modulo-Bias zu vermeiden; die Erzeugung ist vollständig offline und schreibt nie auf die Festplatte
- **Verbindungsnamen, Umbenennen und Duplizieren**: Die Dialoge Neu/Bearbeiten akzeptieren einen optionalen Namen; Verbindungsliste und Tab-Titel zeigen den Namen (die Liste stellt `name @ host:port [PROTOKOLL]` mit Auslassungspunkten und einen vollständigen Namen als Tooltip dar); das Kontextmenü bietet „Verbindung umbenennen“ (leeren, um nur die Adresse anzuzeigen) und „Verbindung duplizieren“ (übernimmt die Quellkonfiguration in eine neue Verbindung, mit einer neuen Client-ID für MQTT, damit sich zwei Clients nie gegenseitig vom selben Broker verdrängen); das Info-Panel zeigt nun den Benutzernamen
- **Schalter pro Abonnement für MQTT**: Jedes Abonnement lässt sich einzeln umschalten; es leuchtet erst, nachdem der Broker es bestätigt hat (SUBACK), und ein Fehler oder ein Timeout nach 10 Sekunden deaktiviert den Eintrag mit dem Topic in der Meldung; der Aus-Zustand wird gespeichert und nach dem Wiederverbinden werden nur aktivierte Einträge wiederhergestellt; bei einer persistenten Sitzung fordert ein Offline-Abbestellen Sie auf, sich zuerst zu verbinden
- **Hinweise bei fehlgeschlagenem MQTT-Veröffentlichen**: Wird eine QoS-1/2-Veröffentlichung unter MQTT 5 vom Broker abgelehnt oder schlägt ein lokales Senden unter einer beliebigen Protokollversion fehl, nennt eine Benachrichtigung oben rechts das Ziel-Topic und den Reason Code (MQTT 5 unterscheidet Fälle wie „nicht autorisiert“); identische Benachrichtigungen werden einmal pro 3 Sekunden angezeigt, während das Nachrichtenprotokoll weiterhin jeden Eintrag erfasst
- **Neue Verbindungen verwenden standardmäßig MQTT 5.0**: Die Protokollversion ist für neue Verbindungen nun standardmäßig 5.0, während bestehende Konfigurationen ihre gespeicherte Version behalten
- Beim Überfahren eines QoS-Chips wird dessen Semantik angezeigt (höchstens einmal / mindestens einmal / genau einmal), und Verbindungslistenzeilen zeigen beim Überfahren die vollständige Beschriftung

Fehlerbehebungen und Verbesserungen:

- Konfigurationsschreibvorgänge sind nun atomar (Temporärdatei + `sync_all` + `rename`), und die Fenstergeometrie liegt in einer eigenen Datei, sodass ein Absturz weder eine halb geschriebene Konfiguration hinterlassen noch ein Überschreiben zweier In-Memory-Snapshots verursachen kann
- Benachrichtigungen über fehlgeschlagene Abonnements und Veröffentlichungen enthalten nun das Topic und werden dedupliziert, sodass Sendetasks oder ACL-Ablehnungen den Benachrichtigungsbereich nicht mehr überfluten

## v1.5.0 <Badge type="tip" text="2026-11-15" />

- **MQTT über TLS**: MQTT-Verbindungen können nun TLS nutzen (verfügbar für 3.1.1 und 5.0), konfiguriert im MQTT-Bereich des Dialogs für neue/bearbeitete Verbindungen
  - **Drei Prüfmodi**: Systemstammzertifikate (Standard), benutzerdefinierte CA (PEM-Dateipfad, mit Dateiauswahl) oder übersprungene Prüfung (unsicher, nur für selbstsigniertes Debugging – der Datenverkehr bleibt verschlüsselt)
  - **Gegenseitige Authentifizierung (mTLS)**: optionales Client-Zertifikat und privater Schlüssel (PEM, PKCS#8 / PKCS#1 / SEC1), als Paar angegeben
  - **ALPN**: optional und kommagetrennt, bei leerem Feld ausgelassen; die meisten Broker benötigen es nicht, nur bestimmte Gateways oder Load Balancer
  - **Lesbare Handshake-Fehler**: abgelaufene Zertifikate, Hostnamen-Konflikte und nicht vertrauenswürdige Ketten nennen die konkrete Ursache und einen Lösungsvorschlag statt eines rohen Fehlercodes
  - Es werden nur Zertifikatsdateipfade gespeichert, niemals PEM-Inhalte, sodass Konfigurationen sicher exportiert oder geteilt werden können; TLS gilt für 3.1.1 und 5.0
- **MQTT 5.0**: ein neuer MQTT-5.0-Client (auf Basis von rumqttc v5) neben dem 3.1.1-Client, pro Verbindung wählbar
  - **Protokollversion**: ein neuer Selektor bietet 3.1.1 oder 5.0; bestehende Konfigurationen bleiben unverändert bei 3.1.1
  - **5.0-Verbindungseigenschaften**: Sitzungsablauf (Sekunden; leer lassen zum Auslassen, 0 beendet die Sitzung beim Trennen) und Empfangsmaximum (1–65535; leer lassen zum Auslassen)
  - **Clean Start**: folgt dem Schalter Sitzung bereinigen (Clean Session) und wird erzwungen, wenn die Client-ID leer ist, damit Broker eine leere ID mit persistenter Sitzung nicht ablehnen
  - **Lesbare Reason Codes**: CONNACK-Ablehnungen, SUBACK-Fehler und vom Broker ausgelöste DISCONNECTs zeigen den Reason Code samt Reason-String des Brokers
  - Abonnementverwaltung, Veröffentlichen (QoS / retain), Last Will, Nachrichtenprotokoll, automatische Antwort und Wiederherstellung der Abonnements nach dem Wiederverbinden verhalten sich wie bei 3.1.1

Fehlerbehebungen und Verbesserungen:

- Der MQTT-Empfangspfad überspringt eine vollständige Frame-Kopie, was CPU- und Speicherlast bei großen Payloads senkt
- Der Installer setzt nun Windows 10 Version 1709 (Build 16299) oder höher voraus und zeigt auf nicht unterstützten Systemen wie Windows Server 2016 eine klare Meldung, statt eine nicht startfähige App zu installieren

## v1.4.2 <Badge type="tip" text="2026-11-10" />

- **Import/Export von Antwortregeln**: Exportieren Sie die Antwortregeln einer Verbindung als Regelbündel-Datei oder importieren Sie ein Bündel in die aktuelle Verbindung; der Import unterstützt Zusammenführen oder Überschreiben und erleichtert das Verschieben von Regeln zwischen Rechnern
- **Antwortregeln in eine andere Verbindung kopieren**: Kopieren Sie die Regeln der aktuellen Verbindung mit einem Klick in andere Verbindungen, statt sie einzeln neu aufzubauen; nützlich, wenn mehrere Verbindungen dieselbe Antwortlogik teilen

## v1.4.1 <Badge type="tip" text="2026-10-31" />

- **Scrollbar erreicht die neueste Nachricht**: Ein Problem wurde behoben, bei dem das Ziehen der Scrollbar nach unten noch mitten im Verlauf stehen blieb, wenn Blasenhöhen die geschätzte Zeilenhöhe überschritten (mehrzeiliges JSON, lange Payloads), sodass die neuesten Nachrichten unerreichbar blieben – der Griff verankert die neueste Nachricht nun am unteren Ende der Schiene, ohne den Auto-Scroll-Schalter zu ändern
- **MQTT-Abonnementliste**: Die Abonnementübersicht füllt nun die verbleibende Höhe des Seitenpanels (wie die Liste „Client-Verbindungen“ des Servers) und scrollt innerhalb des Kastens, statt das Panel zu vergrößern; beim Überfahren öffnet sich oberhalb der Zeile eine Karte mit dem vollständigen Topic (lange Topics werden inline gekürzt, und der Hinweis wird nicht mehr vom Scrollcontainer abgeschnitten), und ein Doppelklick kopiert das Topic
- **Breitere Nachrichtenblasen**: Blasen nehmen nun bis zu 75 % der Nachrichtenfläche ein statt einer festen Breite, sodass lange Payloads und mehrzeiliges JSON seltener umbrechen
- **Kopier-Feedback**: Ein Doppelklick auf eine Quelladresse `ip:port` oder ein MQTT-Topic zeigt nun oben rechts einen Toast „in die Zwischenablage kopiert“
- **Kontextmenüs bleiben im Sichtbereich**: Die Kontextmenüs von Verbindungs- und Abonnementzeilen nutzen nun die gemeinsame Menükomponente und bleiben im Fenster; das Favoriten-Panel wird an die Fenstergrenzen angepasst und nicht mehr an den Rändern abgeschnitten
- Hinweise zu Wiederverbindung und „nach Wiederverbindung erneut abonniert“ werden nun in einer Erfolgsfarbe dargestellt und verschwinden nach 5 Sekunden, statt in Rot stehen zu bleiben; veraltete Hinweise werden auch beim Aufbau, Schließen, Starten des Listeners oder bei einem Fehler einer Verbindung gelöscht

## v1.4.0 <Badge type="tip" text="2026-10-24" />

- **MQTT-Client**: ein neuer MQTT-3.1.1-Client (auf Basis von rumqttc), der den bestehenden Debugging-Workflow vollständig wiederverwendet
  - **Verbindungseinstellungen**: Verbindungen mit dem MQTT-Protokoll anlegen/bearbeiten, mit Broker-Adresse und Port (Standard 1883), Client-ID, Benutzername/Passwort, Keep-Alive, Clean Session und einer Last-Will-Nachricht (Topic / Payload / QoS / retain)
  - **Abonnementverwaltung**: zur Laufzeit hinzufügen / bearbeiten / abbestellen ohne erneutes Verbinden; Abonnements sind pro Verbindung getrennt und werden nach einer automatischen Wiederverbindung automatisch wiederhergestellt
  - **Veröffentlichen**: Der Sendebereich unterstützt Topic, QoS 0/1/2 und retain, während die Payload weiterhin den Text-/Hex-Modus nutzt; das Dropdown rechts neben der Topic-Eingabe verwendet aktuelle Topics dieser Verbindung wieder (mit QoS / retain), pro Verbindung mit bis zu 20 Einträgen gespeichert
  - **Nachrichten und automatische Antwort**: Nachrichten zeigen einen Topic-Chip (retain wird separat markiert), und ein Doppelklick darauf kopiert das rohe Topic; automatische Antworten werden zurück auf das Topic veröffentlicht, auf dem die Nachricht eingegangen ist; das periodische Senden nutzt das aktuelle Veröffentlichungs-Topic
  - **Protokollbeschränkungen**: Decoder und Suffix-Auswahl sind für MQTT ausgeblendet, und Lasttests, Zeilen-Sendetasks und zeitgesteuerte Tasks werden nicht angeboten; die erste Version unterstützt kein TLS, kein MQTT 5.0 und kein MQTT over WebSocket
- **Integrierte Toolbox**: Öffnen über das Schraubenschlüssel-Symbol rechts in der Tab-Leiste – ein dauerhafter Toolbox-Tab mit den Gruppen Konvertieren / Prüfsumme / Hash / Zeit / JSON / Kodierung; jede Gruppe behält ihre eigene Eingabe, Ergebnisse erscheinen während der Eingabe, und jede Ergebniszeile hat eine Kopierschaltfläche
  - **Konvertieren**: getrennte Blöcke Text → Hex und Hex → Text
  - **Prüfsumme**: XOR, Sum8, LRC, CRC16-Modbus, CRC16-CCITT-FALSE und CRC32
  - **Hash**: MD5 / SHA-1 / SHA-224 / SHA-256 / SHA-384 / SHA-512; Passwort-Hashes mit bcrypt / Argon2id / PBKDF2-SHA256 (zufälliges Salt); Datei-Digests (mehrere Algorithmen, ein Lesedurchgang) und Hash-Vergleich (erkennt den Algorithmus automatisch anhand der Länge und markiert eine Übereinstimmung)
  - **Zeit**: bidirektionale Umwandlung Zeitstempel ⇄ Datum (Sekunden / Millisekunden, lokal / UTC, ISO 8601, Wochentag und relative Zeit)
  - **JSON**: Verschönern / Minimieren mit JSON5-Fallback, wenn die strikte JSON-Analyse fehlschlägt
  - **Kodierung**: Base64- und URL-Kodierung/-Dekodierung
- **Auswählbarer Nachrichtentext mit Kontextwerkzeugen**: Text in einer Blase per Ziehen auswählen, per Doppelklick ein Wort oder per Dreifachklick eine Zeile markieren und mit `Ctrl/Cmd+C` kopieren; das Kontextmenü kopiert die Auswahl oder die vollständige Nachricht und führt Text ⇄ Hex-Konvertierung oder sechs Prüfsummenalgorithmen auf der Auswahl (oder der ganzen Nachricht) aus; die Auswahlhervorhebung folgt der Maus live und ist auf hellen Themes gut lesbar
- **JSON-Feldbedingungen in Antwortregeln**: Ein neues JSON-Feldprädikat unterstützt Pfade wie `data.items[0].temp` mit `== / != / > / >= / < / <= / contains / exists`; Nachrichtenvariablen erhalten `${rx.json:path}`
- **Interaktion mit der Nachrichtenliste**: Nachrichtenblasen werden animiert eingeblendet, die Liste folgt dem Ende flüssiger und der Scrollbar-Griff ist stabiler; ein Doppelklick auf eine Quelladresse kopiert `ip:port` (bei MQTT kopiert ein Doppelklick auf den Topic-Chip das Topic)
- **Performance**: `TCP_NODELAY` ist für TCP-Clients, -Server und Lastverbindungen aktiviert; das Fallback-Flush bei halben Frames sinkt von 50 ms auf 10 ms und reduziert RTT-Spitzen in Roundtrip-Lasttests; gpui-kit auf 0.8 mit aktiviertem gpui-fast aktualisiert

Fehlerbehebungen und Verbesserungen:

- Nicht lesbare Konfigurationsdateien lösen keinen Panic mehr aus, und nicht erkannte Verbindungskonfigurationen bleiben erhalten, um Datenverlust zu vermeiden
- Formulare für neue/bearbeitete Verbindungen geben sofortiges Validierungsfeedback, und die UDP-Adressanalyse wurde korrigiert
- Der UDP-Empfangspuffer wurde auf 64 KiB erhöht, wodurch Datagramme über 1024 Byte nicht mehr abgeschnitten werden oder die Leseschleife beenden; Datagramme über 65507 Byte werden vor dem Senden mit einer klaren Meldung abgelehnt, und Sendefehler zeigen nun explizites Feedback
- Veraltete Schreibvorgänge von Toolbox-Hash-Ergebnissen und eine Blockierung des Hauptthreads durch Passwort-Hashing (KDF) wurden behoben

## v1.3.0 <Badge type="tip" text="2026-10-09" />

- **Benutzerdefinierte Antwortregeln**: Die frühere feste „automatische Antwort“ ist nun eine Regel-Engine – jede Regel besteht aus einer Übereinstimmungsbedingung und einer Antwortaktion, gleicht eingehende Frames ab und antwortet automatisch
  - **Übereinstimmungsbedingungen**: beliebige Verschachtelung von „alle / eines / nicht“ sowie eine Reihe atomarer Prädikate – enthält Bytes, fest exakt, fest maskiert, Präfix + Längenbereich (mit optionalen Positionsbedingungen), Frame-Längenbereich, Byte an Offset, Ganzzahl an Offset, Suffix, Regex, Quelladresse (CIDR erlaubt), Feldwert und Prüfsummenvalidierung
  - **Antwortaktion**: Der Inhalt darf Variablen des empfangenen Frames `${rx.*}` und allgemeine Variablen verwenden; jede Regel kann ihre eigene Kodierung festlegen (Roh / LF anhängen / CRLF anhängen / von der Verbindung erben) – wählen Sie „Roh“ für Binärprotokolle, damit kein Zeilenende angehängt wird und die Prüfsumme gültig bleibt
  - **Pro Verbindung getrennt**: Eine Regel gilt nur für ihre eigene Verbindung, und der Schalter „Automatische Antwort“ auf der Verbindungsseite ist das einzige Hauptgate dieser Verbindung; unterstützt Aktivieren/Deaktivieren, Duplizieren, Ziehen zum Umsortieren (von oben nach unten, erster Treffer gewinnt), Auslösezähler und Zurücksetzen
  - **Inline-Testlauf**: Geben Sie einen Testframe im Editor ein, um sofort zu sehen, ob er trifft, die erste nicht erfüllte Bedingung, die gerenderte Antwort und die verwendeten Variablen des empfangenen Frames
  - Der bisherige feste Inhalt der automatischen Antwort lässt sich mit einem Klick in eine äquivalente Regel überführen
- **Nachrichtenvariablen**: Sendefeld, zeitgesteuerte Tasks und Antwortregeln unterstützen alle Variablen – neben den bestehenden `${seq}` / `${timestamp}` / `${uuid}` / `${random:min:max}` neue Variablen des empfangenen Frames `${rx.*}` (`raw` / `hex` / `ascii` / `base64` und Ganzzahl-Accessoren wie `u8` / `u16be` / `i32le`), beim Senden erzeugte Prüfsummen (`${crc16modbus:off:len}` und andere) sowie `${= Ausdruck }`; im Hex-Modus werden numerische Variablen automatisch in Hexadezimal umgewandelt
- **Sendetasks (zeilenweise)**: Importieren Sie eine Datei oder fügen Sie mehrere Zeilen ein, um sie zeilenweise zu senden, mit Intervall pro Zeile, Schleife und maximaler Rundenzahl; das Task-Panel zeigt den Live-Fortschritt und unterstützt Pause / Fortsetzen / Stopp / Löschen
- **Zeitgesteuerte Tasks (Heartbeat)**: Jede Verbindung unterstützt einen zeitgesteuerten Task, der eine einzelne Nachricht in festem Intervall wiederholt, optional automatisch mit der Verbindung startet; sichtbar im Task-Panel, mit einem Intervall, das sofort bearbeitet und angewendet werden kann
- **Abschlusszeichen (LF / CRLF)**: Ein neuer „Suffix“-Selektor im Sendebereich (Keine / LF / CRLF) gilt für jede ausgehende Nachricht sowie für Zeilen-Sendetasks und die automatische Antwort; die Lasttest-Konfiguration hat ihre eigene „Trailer“-Option (Erben / Keine / LF / CRLF), die beim Senden an jedes Paket angehängt wird, wobei „Erben“ der Suffix-Einstellung des Nachrichtenpanels folgt
- **Kontextmenü der Hex-Eingabe**: Ausschneiden / Kopieren / Einfügen / Alles auswählen sowie Prüfsummenwerkzeuge, die XOR, Sum8, Modbus LRC, CRC16-Modbus, CRC16-CCITT-FALSE und CRC32 direkt auf der Eingabe berechnen
- **Linux-deb-Paket**: neues deb-Paket für x86_64 und ARM64 – Debian/Ubuntu und Derivate installieren mit `sudo apt install ./netassistant-*.deb`, wobei Abhängigkeiten automatisch aufgelöst werden

Fehlerbehebungen und Verbesserungen:

- Abhängigkeiten auf gpui-kit migriert

## v1.2.0 <Badge type="tip" text="2026-09-23" />

- **Tastaturkürzel**: neue anwendungsweite Kürzel – `Ctrl+Enter` zum Senden, `Ctrl+Tab` / `Ctrl+Shift+Tab` und `Ctrl+PageDown/PageUp` zum Wechseln der Tabs, `Ctrl+1..9` zum Springen zu einem Tab, `Ctrl+W` zum Schließen eines Tabs, `Ctrl+N` für eine neue Verbindung, `Ctrl+K` zum Fokussieren der Nachrichteneingabe, `Ctrl+F` für die Nachrichtensuche; sie funktionieren unabhängig davon, ob der Fokus in einer Eingabe oder auf freiem Raum liegt
- **Nachrichtensuche**: Öffnen Sie über das Lupensymbol in der Symbolleiste oder `Ctrl+F` eine nicht modale Suchüberlagerung mit einem Live-Zähler `i/n`; springen Sie ringförmig mit `Enter` / `Shift+Enter` oder den Auf-/Ab-Schaltflächen, wobei die passende Zeile hervorgehoben und in den Sichtbereich gescrollt wird; `Esc` schließt sie, und das Springen schaltet Auto-Scroll aus, um die Position stabil zu halten
- **ASCII ↔ Hex-Konvertierung**: Beim Umschalten zwischen Text- und Hex-Modus wird der Inhalt als UTF-8 konvertiert; das Kontextmenü „In Hex konvertieren / In Text konvertieren“ zeigt das Ergebnis in einem schreibgeschützten Fenster mit Kopierschaltfläche, ohne die Eingabe umzuschreiben; nicht druckbare Bytes werden als `\n` `\r` `\t` `\\` und `\xNN` maskiert, sodass `Hex → Text → Hex` bytegenau zurückläuft; die Hex-Ausgabe ist durchgängig in Großbuchstaben
- **Dateidatenquelle**: Die Schaltfläche „Datei öffnen“ in der Symbolleiste liest eine lokale Datei in das Sendefeld, mit Auswahl der Kodierung UTF-8 / GBK / ANSI und Inhaltsvorschau, lesbarer Dateigröße und einem Limit von 1 MiB; der Hex-Modus importiert rohe Bytes, und zu große Inhalte fallen auf die Textbearbeitung zurück
- **Begrenzung der Nachrichtenzahl (letzte N behalten)**: Ein neues Zähleingabefeld neben Auto-Scroll (Standard 10000, `0` = unbegrenzt) verwirft die ältesten Nachrichten, sobald die Grenze überschritten wird, um den Speicherbedarf zu begrenzen; es ist mit Auto-Scroll verknüpft – das Ausschalten von Auto-Scroll setzt es auf `0` und stoppt das Verwerfen, und das erneute Einschalten stellt den vorherigen Wert wieder her. Bei deaktiviertem Verwerfen (`0` oder Auto-Scroll aus) sammeln sich Nachrichten weiter an, sodass der Speicher bei starkem oder langem Verkehr wächst; das Leeren der Nachrichten oder ein niedrigeres Limit verwirft den Überschuss sofort und senkt den Speicherbedarf
Fehlerbehebungen und Verbesserungen:

- Netzwerkressourcen und Abonnements werden beim Schließen eines Tabs nun bereinigt, um Lecks zu vermeiden
- Ein Fehler wurde behoben, bei dem der Cursor zurückgesetzt und eine überflüssige neue Zeile zurückgelassen wurde, nachdem mit `Ctrl+Enter` in der mehrzeiligen Eingabe gesendet wurde
- Tabs sind nun nach Öffnungszeit sortiert; Abhängigkeits-Upgrades (reqwest 0.13 und andere, TLS-Wurzelzertifikate stammen nun aus dem Systemspeicher)

## v1.1.2 <Badge type="tip" text="2026-09-17" />

- **Windows-Installer**: neuer offizieller Inno-Setup-Installer (`netassistant-windows-x86_64-setup.exe`), der automatisch Startmenü- und Desktop-Verknüpfungen erstellt und winget-Installation sowie Auto-Upgrade unterstützt
- **Lasttest-Performance**: Netzwerkereignisse von UI-Ereignissen getrennt und in Stapeln verarbeitet, sodass die Server-Nachrichtenliste bei starkem Andrang synchron bleibt und zugleich Speicherbedarf und UI-Ruckeln sinken
- **TCP/UDP-Pfadoptimierung**: Sende-/Empfangs- und Decode-Fluss überarbeitet für höheren Durchsatz und mehr Stabilität

## v1.1.1 <Badge type="tip" text="2026-09-13" />

- **Binden lokaler Client-Adresse/-Ports**: Geben Sie beim Erstellen/Bearbeiten einer Verbindung unter „Weitere Einstellungen“ die lokale IP und den lokalen Port an, für Multi-NIC-Setups oder Peers, die nach Quelladresse filtern; der effektive lokale Endpunkt wird nach dem Verbinden im Info-Panel angezeigt
- **TCP-Listen-Refactoring**: Die TCP-Listen-Implementierung wurde überarbeitet und TCP-Nachrichtenempfangsprobleme behoben
- Performance-Verbesserungen: gebündeltes Log-Flushing, verzögerte Neuberechnung der Nachrichtenanzeige, schnelleres Latenz-Histogramm im Lasttest und schnellerer Hex-Editor
- UDP-Socket-Leck beim Stoppen und Fehlerberichte beim Port-Binden behoben

## v1.1.0 <Badge type="tip" text="2026-08-31" />

- **Mehrsprachige Oberfläche (i18n)**: Mehrsprachigkeit auf Basis von rust-i18n, mit vollständiger Internationalisierung von UI-Texten, Dialogen und Panels
- **HEX-Editor**: neuer Hex-Editor mit dualer Hex-/Text-Ansicht zum Bearbeiten von Payloads
- **Lasttest-Panel**: scrollbares Panel und verbesserte Dialoginteraktionen

## v1.0.1 <Badge type="tip" text="2026-08-25" />

- **Variablenvorlagen in Lasttest-Konfigurationen**: dynamische Variablen in Nachrichten-Payloads einfügen
- Ein UI-Ruckeln im Lasttest wurde behoben
- **Linux-AppImage-Build**: AppRun-/GTK-Abhängigkeitsprobleme behoben, AppImage-Verteilung für Linux

## v1.0.0 <Badge type="tip" text="2026-08-13" />

Erste stabile Version. Kernfunktionen:

- TCP/UDP-Client und -Server mit IPv4/IPv6-Dual-Stack
- Vier TCP-Decoder (Roh / zeilengetrennt / Längenpräfix / JSON), die Sticky-Packet-Probleme lösen
- Chat-artiges Nachrichtenprotokoll mit Favoriten, Anmerkungen und Stichwortsuche
- Nachrichtenexport (TXT/JSON/CSV) und Echtzeit-Logging
- Automatische Antwort und periodisches Senden
- Intelligente Anzeige von UDP-Broadcast-Antworten für das Debugging der IoT-Geräteerkennung
- Integrierte TCP/UDP-Hochlast-Engine (QPS, Latenz-Perzentile, Fehleraufschlüsselung, CSV-Berichte)
- Dark Mode, mehrere Tabs, mehrsprachige Oberfläche
- HEX-Editor

Highlights dieser Version:

- **TCP/UDP-Lasttests**: neue Last-Engine, Konfigurationsdialog und Lasttest-Panel
- Optimierungen an TCP-Decoder und JSON-Decoder
- Optimierte Darstellung der Nachrichtenliste mit geringerem Speicherbedarf
- Fehler wie ein abnormaler App-Beendigung wurden behoben

## v0.9.1 <Badge type="tip" text="2026-08-07" />

- Insgesamt polierte Oberfläche: Anpassungen der Themefarben und Änderungen der Log-Stufen

## v0.9.0 <Badge type="tip" text="2026-08-02" />

- **Verbindungsbearbeitung**: bestehende gespeicherte Verbindungskonfigurationen bearbeiten
- **JSON-Formatierung**: JSON-Pretty-Anzeige für Nachrichteninhalte
- Monospace-Schrift im Nachrichtenbereich, besser lesbar
- Version des GPUI-Frameworks aktualisiert

## v0.8.0 <Badge type="tip" text="2026-07-22" />

- **Hervorhebung unerwarteter Quellen**: Wenn der UDP-Server Antworten empfängt, werden unerwartete Quelladressen hervorgehoben, um abnormale Absender zu erkennen
- **Manuelles Hinzufügen von Clients**: Client-Adressen im UDP-Server-Modus manuell hinzufügen

## v0.7.1 <Badge type="tip" text="2026-07-21" />

- Das Problem der Quelladressfilterung des UDP-Clients wurde behoben, sodass Broadcast-Antworten korrekt empfangen werden

## v0.7.0 <Badge type="tip" text="2026-07-15" />

- **Nachrichtenexport**: Nachrichtenverlauf exportieren (TXT/JSON/CSV) mit Echtzeit-Logging in eine Datei

## v0.6.1 <Badge type="tip" text="2026-06-05" />

- Fensterziehen unter GNOME behoben (Wechsel zur TitleBar-Komponente)

## v0.6.0 <Badge type="tip" text="2026-05-20" />

- **Nachrichtenfavoriten**: häufig verwendete Nachrichten mit Anmerkungen als Favoriten speichern, zur schnellen Wiederverwendung

## v0.5.1 <Badge type="tip" text="2026-05-11" />

- Verbindungen wurden beim Trennen nicht ordnungsgemäß geschlossen – behoben

## v0.5.0 <Badge type="tip" text="2026-03-15" />

- **Neufassung der Nachrichtenliste**: Nachrichtenliste und Scrollbar auf GPUI List neu aufgebaut, für flüssigeres Scrollen langer Listen
- Unterstützung für Ubuntu-22-Build

## v0.4.5 <Badge type="tip" text="2026-03-10" />

- **IPv6-Unterstützung**: TCP/UDP-Verbindungen unterstützen nun IPv6
- **Nachrichten vom Server senden**: TCP/UDP-Server können Nachrichten proaktiv an Clients senden
- **Auto-Scroll-Option**: Das automatische Scrollen der Nachrichtenliste ist nun konfigurierbar
- Aktuelle Version in der UI angezeigt

## v0.4.4 <Badge type="tip" text="2026-03-01" />

- Probleme beim Nachrichtenversand behoben und adaptive UI-Anpassung verbessert
- Wechsel zu `smol::channel`, um UI-Ruckeln bei starker Nachrichtenlast zu vermeiden

## v0.4.3 <Badge type="tip" text="2026-02-16" />

- **Verbessertes TCP-Decoder-System**: neuer Dialog zur Decoder-Auswahl mit mehreren Dekodierungsoptionen
- Echtzeit-Nachrichtenaktualisierung und Theme-Probleme behoben

## v0.4.2 <Badge type="tip" text="2026-02-12" />

- **Nachrichten kopieren / leeren**: eine einzelne Nachricht kopieren oder die ganze Liste auf einmal leeren
- **Hex-Automatische Antwort**: die automatische Antwort unterstützt nun Hex-Inhalte
- Scrollbar zur Nachrichtenliste hinzugefügt; Netzwerk-UI und Nachrichtensender der Verbindung überarbeitet
- Theme- und Farbaktualisierungen

## v0.4.1 <Badge type="tip" text="2026-01-31" />

- TCP-Empfänger teilte eine einzelne Nachricht in mehrere Nachrichten – behoben
- Dark-Mode-Probleme behoben; der Release-Workflow enthält nun Commit-Logs

## v0.4.0 <Badge type="tip" text="2026-01-27" />

- **Dark Mode**: Umschalten zwischen hellem und dunklem Theme
- macOS-Build behoben

## v0.3.0 <Badge type="tip" text="2026-01-20" />

- Fehlzuordnung von Verbindung/Tab durch Einführung von Verbindungs-IDs behoben; mehrzeilige Tabs unterstützt

## v0.2.0 <Badge type="tip" text="2026-01-20" />

- Verbindungen wurden beim Schließen eines Tabs nicht geschlossen – behoben

## v0.1.0 <Badge type="tip" text="2026-01-20" />

- Erste öffentliche Veröffentlichung: TCP/UDP-Client und -Server, mehrere Tabs, persistente Verbindungskonfigurationen, automatische Antwort

## Roadmap

- [x] Mehrsprachige Oberfläche (v1.1.0)
- [x] Dateidatenquelle (v1.2.0)
- [ ] SSE-Debugging
- [ ] Weitere Datenformat-Codecs
- [x] MQTT über WebSocket (v1.5.2)
- [x] Nachrichtenanzeige-Pipeline und Diagramme (v1.6.0)
- [ ] Eigenständiger WebSocket-Protokollclient
