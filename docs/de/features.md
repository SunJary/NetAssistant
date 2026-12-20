---
title: "Funktionen – TCP/UDP-Debugging und Lasttests"
description: "NetAssistant-Funktionen: TCP/UDP-Client & -Server, MQTT 3.1.1 / 5.0, IPv4/IPv6, vier TCP-Decoder, integrierte Toolbox und TCP/UDP-Lasttests für Windows, Linux und macOS."
---

# Funktionen

NetAssistant ist ein leistungsfähiges, modernes **plattformübergreifendes** Netzwerk-Debugging-Tool, entwickelt mit Rust, für Entwickler konzipiert und verfügbar für Windows, Linux und macOS, mit nativen Builds für x64 und ARM64.

Nach Plattform: [Windows-Netzwerk-Debugging-Tool](/de/windows-network-debug-tool) · [Mac-Netzwerk-Debugging-Tool](/de/mac-network-debug-tool) · [Linux-Netzwerk-Debugging-Tool](/de/linux-network-debug-tool).

## Kernfunktionen

- **Multi-Protokoll-Unterstützung**: volle Unterstützung für TCP/UDP-Client- und -Server-Modus sowie einen MQTT-3.1.1-/5.0-Client; siehe [TCP-Debug-Tool](/de/tcp-debug-tool), [UDP-Debug-Tool](/de/udp-debug-tool) und [Socket-Debug-Tool](/de/socket-debug-tool)
- **Integrierte Toolbox**: Öffnen über das Schraubenschlüssel-Symbol rechts in der Tab-Leiste; wechseln Sie zwischen den Gruppen Konvertieren / Prüfsumme / Hash / Zeit / JSON / Kodierung / Zufall, Ergebnisse erscheinen während der Eingabe, und jede Zeile hat eine Kopierschaltfläche
- **IPv4/IPv6-Dual-Stack**: unterstützt IPv4 und IPv6 und passt sich jeder Netzwerkumgebung an
- **Mehrere TCP-Decoder**: Rohdaten-, zeilengetrennter, Längenpräfix- und JSON-Decoder für verschiedene Protokollformate, die TCP-Sticky-Packet-Probleme effektiv lösen
- **JSON-Formatierung**: Das Sendefeld bietet im Textmodus Schaltflächen „Verschönern/Minimieren“, um die ausgehende Payload zu formatieren; der Empfangsbereich kann global zwischen den Anzeigeformaten Roh / Verschönert / Minimiert wechseln, wobei Nicht-JSON-Inhalte unverändert dargestellt werden
- **Chat-artiges Nachrichtenprotokoll**: intuitive Anzeige des Paketaustauschs für einfacheres Debugging und Analysieren
- **Persistente Konfiguration**: Verbindungskonfigurationen werden automatisch gespeichert und beim nächsten Start wiederhergestellt
- **Verbindungsnamen und -kopien**: Die Dialoge Neu/Bearbeiten akzeptieren einen optionalen Namen; die Verbindungsliste zeigt `name @ host:port [PROTOKOLL]` und der Tab-Titel den Namen, mit Auslassungspunkten und einem vollständigen Namen als Tooltip; das Kontextmenü bietet „Verbindung umbenennen“ (leeren, um nur die Adresse anzuzeigen) und „Verbindung duplizieren“ (übernimmt die Quellkonfiguration und speichert eine neue Verbindung, mit einer neuen Client-ID für MQTT, damit sich zwei Clients nie gegenseitig vom selben Broker verdrängen)
- **Durchsuchbare Verbindungsliste**: Ein Suchfeld über der Liste filtert nach Name, Adresse oder Port, Protokoll-Chips zeigen „Alle“ und die Anzahl je Protokoll, und ohne Treffer erscheint ausdrücklich „Keine passenden Verbindungen“
- **Dateidatenquelle**: liest eine lokale Datei als Payload in das Sendefeld, mit Auswahl der Kodierung UTF-8 / GBK / ANSI und Inhaltsvorschau, lesbarer Dateigröße und einem Limit von 1 MiB
- **ASCII ↔ Hex-Konvertierung**: Beim Umschalten zwischen Text- und Hex-Modus wird der Inhalt als UTF-8 konvertiert; das Kontextmenü „In Hex konvertieren / In Text konvertieren“ zeigt das Ergebnis in einem Fenster, aus dem Sie kopieren können; nicht druckbare Bytes werden als `\xNN` maskiert, der Roundtrip ist bytegenau, und [HEX-Senden](/de/hex-send) beschreibt den Workflow

Ursachen, vier Framing-Lösungen und Debugging-Schritte finden Sie unter [TCP-Sticky-Packets](/de/tcp-sticky-packet).

![Screenshot des TCP-Decoders](../../assets/screenshots/en/screenshot_tcp_decoder.png)

![Screenshot: Hex-Senden und -Empfangen](../../assets/screenshots/en/screenshot_hex.png)

## Nachrichtenverwaltung

- **Nachricht kopieren**: eine einzelne Nachricht schnell in die Zwischenablage kopieren, im Text- oder Hex-Format
- **Auswählbarer Nachrichtentext**: Text in einer Blase per Ziehen auswählen, per Doppelklick ein Wort oder per Dreifachklick eine Zeile markieren und mit `Ctrl/Cmd+C` kopieren; das Kontextmenü kopiert die Auswahl oder die vollständige Nachricht und führt darauf Text ⇄ Hex-Konvertierung oder sechs Prüfsummenalgorithmen aus, wobei die Hervorhebung der Maus live folgt
- **Doppelklick zum Kopieren der Quelle**: Ein Doppelklick auf die Quelladresse einer Nachricht kopiert `ip:port`; bei MQTT-Verbindungen kopiert ein Doppelklick auf den Topic-Chip das rohe Topic
- **Nachrichten als Favoriten**: wichtige Nachrichten mit optionalen Anmerkungen zu Favoriten hinzufügen und über die Stichwortsuche schnell wiederfinden
- **Echtzeit-Logging**: Nach manuellem Aktivieren werden alle gesendeten und empfangenen Nachrichten asynchron in Echtzeit in eine Logdatei geschrieben (pro Nachricht auf die Festplatte geflusht), mit anpassbarem Speicherpfad; beim Trennen wird das Log automatisch geflusht und geschlossen
- **Manueller Export jederzeit**: den aktuellen Nachrichtenverlauf jederzeit in TXT/JSON/CSV-Dateien exportieren, zum Archivieren, Teilen und Weiteranalysieren
- **Intelligente Anzeige von UDP-Broadcast-Antworten**: optimiert für Szenarien der Host-Workstation-/IoT-Geräteerkennung – senden Sie einen Befehl an eine Broadcast-Adresse und empfangen Sie Antworten von allen Geräten; Antworten von unerwarteten Adressen werden rot hervorgehoben, damit keine wichtige Antwort verloren geht, siehe [UDP-Broadcast-Geräteerkennung](/de/udp-broadcast-device-discovery)
- **Verbindungskonfiguration bearbeiten**: gespeicherte Verbindungskonfigurationen lassen sich direkt bearbeiten, ohne sie zu löschen und neu anzulegen
- **Nachrichtensuche**: `Ctrl+F` oder die Lupe in der Symbolleiste öffnet eine nicht modale Suchüberlagerung mit einem Live-Zähler `i/n`; springen Sie ringförmig mit `Enter` / `Shift+Enter` oder den Auf-/Ab-Schaltflächen, und die passende Zeile wird hervorgehoben und in den Sichtbereich gescrollt, wobei der Treffertext in jeder Blase markiert wird (bis zu 200 Treffer pro Nachricht)
- **Begrenzung der Nachrichtenzahl**: Konfigurieren Sie „Letzte N behalten“ (Standard 10000, `0` = unbegrenzt); sobald die Grenze überschritten wird, werden die ältesten Nachrichten verworfen, um den Speicherbedarf zu begrenzen. Die Einstellung ist mit Auto-Scroll verknüpft, sodass bei ausgeschaltetem Auto-Scroll nichts verworfen wird

![Screenshot der Nachrichtensuche](../../assets/screenshots/en/screenshot_search.png)

## Nachrichtenanzeige-Pipeline und Diagramme

- **Pipeline pro Verbindung**: Jede Empfangsverbindung kann den Rohframe über eine kleine Pipeline in lesbaren Text umwandeln – Base64 dekodieren, SM4/AES entschlüsseln, JSON parsen, Felder extrahieren oder Prüfsummen verifizieren; die Bytes auf der Leitung und die Hex-Ansicht bleiben unverändert, nur die angezeigte Nachricht ändert sich
- **Pipeline-Sprache**: zeilenbasierte Schritte mit implizitem Hauptwert, `let`-Bindungen, benannten Argumenten und `|>`-Pipes; 114 eingebaute Funktionen für Codecs (Base64 / Hex / URL / GBK), Chiffren (SM4 / AES / DES3 / ChaCha20 / RC4 in ECB / CBC / CTR / CFB / OFB / GCM), Hashes (SM3 / SHA / MD5 / HMAC / CRC16 / CRC32), zlib, JSON, Zeit und Regex
- **Editor mit Live-Vorschau**: zwei Spalten, durchsuchbare Funktionsliste mit Tag-Filtern und Inline-Dokumentation, ein Schlüssel-Tab und eine Vorschau von Wert und Typ jedes Schritts für die ausgewählte Nachricht; vor dem Speichern meldet die Prüfung unbekannte Funktionen, falsche Parameter und fehlende Schlüssel mit Schritt und Spalte
- **Schlüsselverwaltung**: benannte Schlüssel als `secret.name` liegen im Systemschlüsselbund (Windows-Anmeldeinformationsverwaltung / macOS-Schlüsselbund), mit lokalem Rückfall und Warnung; sie erscheinen nie im Pipeline-Text, Vorschauen sind maskiert
- **Anzeigemodi und Fehler-Badges**: Umschalten zwischen Rohframe und Pipeline-Ergebnis; jede Nachricht zeigt ein Erfolgs- oder Fehler-Badge, das den Schritt und den Grund nennt
- **Diagramme**: x und y aus Pipeline-Ausdrücken wählen und die abgeleiteten Werte im Diagrammfenster als Zeitreihe darstellen – nichts davon muss von Hand getippt werden: eine Feldauswahl, vier Vorlagen und eine Probe gegen die zuletzt empfangene Nachricht liefern die Ausdrücke, deren Felder aus dieser Nachricht stammen, und das Kontextmenü einer Nachrichtenblase kann jedes ihrer Felder direkt als Diagramm-Y-Achse setzen

- **Diagramm-Dock**: Das Diagramm liegt nicht nur im Dialog, sondern auch unter der Nachrichtenliste – standardmäßig 240px, über die Oberkante in der Höhe ziehbar, per Doppelklick zurückgesetzt und auf eine 36px hohe Zeile einklappbar, die Titel, Sparkline, Verkehrsstatistik und Fehler-Badge behält; die x-Achse zeigt die letzten 50 (Standard), 100, 500 oder 2000 Punkte

![Screenshot des Pipeline-Editors](../../assets/screenshots/en/screenshot_pipeline_editor.png)

![Screenshot des Datenansicht-Menüs](../../assets/screenshots/en/screenshot_view_menu.png)

![Screenshot des Diagrammfensters](../../assets/screenshots/en/screenshot_chart_dialog.png)

Einstieg: [Kochbuch](/de/pipeline-cookbook), [Sprachreferenz](/de/pipeline-language) oder [Editor-Anleitung](/de/guide/pipeline).

## Automatisierte Tests

- **Antwortregeln**: eine Regel-Engine pro Verbindung, die eingehende Frames anhand von Byte-Bedingungen abgleicht (enthält Bytes, fest exakt/maskiert, Präfix + Längenbereich, Byte/Ganzzahl an Offset, Suffix, Regex, Quelladresse mit CIDR, JSON-Felder, Prüfsummenvalidierung und mehr, beliebig verschachtelt mit alle/jedes/nicht) und automatisch antwortet; JSON-Feldbedingungen akzeptieren Pfade wie `data.items[0].temp` mit `== / != / > / >= / < / <= / contains / exists`; Antworten unterstützen Variablen des empfangenen Frames und dynamische Variablen und können ihre eigene Kodierung festlegen; Regeln sind pro Verbindung getrennt, mit Aktivieren/Deaktivieren, Ziehen zum Umsortieren, Auslösezählern und einem Inline-Testlauf; Regeln lassen sich als Regelbündel-Datei importieren/exportieren (Zusammenführen oder Überschreiben) und mit einem Klick in andere Verbindungen kopieren
- **Nachrichtenvariablen**: Sendefeld, zeitgesteuerte Tasks und Antwortregeln teilen allgemeine Variablen wie `${seq}`, Zeit, `${uuid}` und `${random:min:max}` sowie Variablen des empfangenen Frames `${rx.*}`, JSON-Feldzugriff `${rx.json:path}`, beim Senden erzeugte Prüfsummen und `${= Ausdruck }`
- **Sendetasks und zeitgesteuerte Tasks**: importierte Dateien oder eingefügte Zeilen zeilenweise senden (mit Intervall, Schleife und Rundengrenzen); jede Verbindung kann einen zeitgesteuerten Task hinzufügen, der einen Heartbeat in festem Intervall sendet – beide zeigen den Fortschritt im Task-Panel mit Pause/Fortsetzen/Stopp
- **Periodisches Senden**: den aktuellen Inhalt des Sendefelds in festem Intervall wiederholen, für Langzeit-Stabilitätstests oder die Simulation von Geräte-Heartbeats
- **Lasttests**: integrierte TCP/UDP-Hochlast-Engine, siehe [TCP/UDP-Lasttests](/de/tcp-stress-test) und die [Lasttest-Anleitung](/de/guide/stress)

![Screenshot des Lasttests](../../assets/screenshots/en/screenshot_stress.png)

## MQTT-Debugging

- **MQTT-Client**: Wählen Sie MQTT 5.0 (Standard für neue Verbindungen) oder 3.1.1 als Protokollversion, integriert in das Client-Verbindungssystem – wählen Sie beim Anlegen einer Verbindung MQTT und füllen Sie Broker-Adresse und Port (Standard 1883), Client-ID, optionalen Benutzernamen/Passwort und Keep-Alive aus; unter „Weitere Einstellungen“ liegen Clean Session und Last-Will-Einstellungen (Topic / Payload / QoS / retain); die Übertragung bietet `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) und `wss://` (8084), und ws/wss ergänzen ein Feld für den WebSocket-Pfad (Standard `/mqtt`); bestehende gespeicherte Verbindungen bleiben ohne Migration kompatibel
- **MQTT über TLS**: Die Wahl von `mqtts://` oder `wss://` verschlüsselt die Verbindung unter 3.1.1 und 5.0; die Zertifikatsprüfung kennt drei Modi: Systemstammzertifikate (Standard), benutzerdefinierte CA (PEM-Dateipfad, mit Dateiauswahl) und übersprungene Prüfung (unsicher, nur für selbstsignierte Tests, der Datenverkehr bleibt verschlüsselt); ein optionales Client-Zertifikat und ein privater Schlüssel (PEM, als Paar angegeben) ermöglichen gegenseitige Authentifizierung; ALPN ist optional, kommagetrennt und wird bei leerem Feld ausgelassen; Handshake-Fehler nennen eine lesbare Ursache und einen Lösungsvorschlag
- **MQTT 5.0**: Verbindungseigenschaften umfassen Sitzungsablauf (Sekunden, bei leerem Feld ausgelassen, 0 beendet beim Trennen) und Empfangsmaximum (1–65535, bei leerem Feld ausgelassen); Clean Start verwendet den Schalter Sitzung bereinigen (Clean Session) und wird erzwungen, wenn die Client-ID leer ist; abgelehnter CONNACK, fehlgeschlagener SUBACK und vom Broker ausgelöster DISCONNECT zeigen den Reason Code und den Reason-String des Brokers
- **Abonnementverwaltung**: zur Laufzeit hinzufügen / bearbeiten / abbestellen ohne erneutes Verbinden; Abonnements sind pro Verbindung getrennt, und nach einer automatischen Wiederverbindung werden nur aktivierte Einträge wiederhergestellt; jedes Abonnement hat einen eigenen Schalter, der erst leuchtet, nachdem der Broker es bestätigt hat (SUBACK), und bei einem Fehler oder einem Timeout nach 10 Sekunden mit Begründung automatisch deaktiviert wird (MQTT 5 unterscheidet „nicht autorisiert“), wobei der Aus-Zustand gespeichert wird; die Liste füllt das Seitenpanel und scrollt darin, zeigt beim Überfahren das vollständige Topic und kopiert das Topic per Doppelklick
- **Topic-Baum und Filterung**: Das MQTT-Seitenpanel hat eine Ansicht „Themen“, die die in der aktuellen Sitzung gesehenen Topics nach `/`-Hierarchie gruppiert und Nachrichtenzahlen anzeigt; bei 20 oder weniger Themen öffnet sich der Baum vollständig, andernfalls werden nur Wurzelknoten aufgeklappt; ein Klick auf ein Blatt filtert den Nachrichtenstrom auf genau dieses Topic, ein Klick auf einen Zweig filtert nach Präfix (entspricht `path/#`), ein erneuter Klick oder die Wahl von „Alle Themen“ hebt den Filter auf, und der Filter wird automatisch gelöscht, wenn das ausgewählte Topic aus der Nachrichtenkapazität herausfällt
- **Veröffentlichen**: Legen Sie Topic, QoS (0/1/2) und retain im Sendebereich fest, während die Payload weiterhin den Text-/Hex-Modus nutzt; das Dropdown rechts neben der Topic-Eingabe verwendet aktuelle Topics dieser Verbindung wieder (mit QoS und retain), pro Verbindung mit bis zu 20 Einträgen gespeichert; fehlgeschlagene Veröffentlichungen (QoS 1/2 unter MQTT 5 vom Broker abgelehnt oder lokaler Sendefehler) lösen oben rechts eine Benachrichtigung mit Ziel-Topic und Reason Code aus, dedupliziert auf eine pro 3 Sekunden, während das Log weiterhin jeden Eintrag erfasst; beim Überfahren eines QoS-Chips wird dessen Semantik angezeigt (höchstens einmal / mindestens einmal / genau einmal)
- **Nachrichtenanzeige**: Jede Nachricht trägt einen Topic-Chip (retain wird markiert), und ein Doppelklick auf den Chip kopiert das rohe Topic; das vorhandene Log, die Suche, der Export, die JSON-Formatierung und die Antwortregeln funktionieren wie zuvor
- **Automatische Antwort**: Antworten werden zurück auf das Topic veröffentlicht, auf dem die Nachricht eingegangen ist; das periodische Senden nutzt ebenfalls das aktuelle Veröffentlichungs-Topic
- **Protokollbeschränkungen**: Decoder und Suffix-Auswahl sind für MQTT ausgeblendet, und Lasttests, Zeilen-Sendetasks und zeitgesteuerte Tasks werden nicht angeboten; MQTT over WebSocket wird über ws:// und wss:// unterstützt, ein eigenständiger WebSocket-Protokoll-Client jedoch nicht, und erweiterte 5.0-Funktionen (User Properties, Will Delay, Subscription Identifiers, Shared Subscriptions usw.) werden nicht bereitgestellt

Vollständige Verbindungsparameter, Abonnementverwaltung und die Funktionsgrenze finden Sie beim [MQTT-Client](/de/mqtt-client).

## Integrierte Toolbox

Klicken Sie auf das Schraubenschlüssel-Symbol rechts in der Tab-Leiste, um die Toolbox zu öffnen. Sie ist ein dauerhafter Tab, der nicht geschlossen werden kann; die Gruppen wechseln links, jede behält ihre eigene Eingabe, und Ergebnisse erscheinen während der Eingabe:

- **Konvertieren**: getrennte Blöcke Text → Hex und Hex → Text
- **Prüfsumme**: Hex-Bytes eingeben und sofort XOR / Sum8 / LRC / CRC16-Modbus / CRC16-CCITT-FALSE / CRC32 erhalten; den CRC16-Anwendungsfall finden Sie unter [Modbus-TCP-Debugging](/de/modbus-tcp)
- **Hash**: MD5 / SHA-1 / SHA-224 / SHA-256 / SHA-384 / SHA-512-Digests; Passwort-Hashes mit bcrypt / Argon2id / PBKDF2-SHA256 (zufälliges Salt); Datei-Digests (mehrere Algorithmen wählbar, ein Lesedurchgang) und Hash-Vergleich (Hash einfügen, Algorithmus wird anhand der Länge automatisch erkannt, eine Übereinstimmung wird markiert)
- **Zeit**: Zeitstempel → Datum (lokal / UTC, Sekunden und Millisekunden automatisch erkannt), Datum → Zeitstempel (Sekunden / Millisekunden, mit Wochentag und relativer Zeit), ISO-8601-Unterstützung und „Jetzt einsetzen“
- **JSON**: Verschönern / Minimieren mit JSON5-Fallback (Schlüssel ohne Anführungszeichen, einfache Anführungszeichen, nachgestellte Kommas, Kommentare), wenn die strikte JSON-Analyse fehlschlägt
- **Kodierung**: Base64-Kodierung / -Dekodierung und URL-Kodierung / -Dekodierung
- **Zufall**: UUID v4 (mit oder ohne Bindestriche), Hex-Zeichenketten beliebiger Länge (Großbuchstaben optional), Dezimalziffern, Passwörter mit benutzerdefiniertem Zeichensatz (Ziffern / Kleinbuchstaben / Großbuchstaben / Symbole wählen, mehrdeutige Zeichen ausschließen, Voreinstellungen Zufälliges Passwort / Buchstaben + Ziffern) sowie SM2-Schlüsselpaare und SM4-Schlüssel + IV; erzeugen Sie 1–100 Werte, kopieren Sie Zeilen einzeln oder alle auf einmal, und Ergebnisse werden als Momentaufnahme festgehalten, bis Sie auf Erzeugen klicken

![Screenshot der Toolbox: Datei-Hash mit mehreren Algorithmen und Vergleich](../../assets/screenshots/en/screenshot_toolbox.png)

## Moderne Oberfläche

- **Dark Mode**: passt sich automatisch dem Systemtheme an, für ein angenehmes Erlebnis bei Nacht
- **Multi-Tab-Verwaltung**: mehrere Verbindungen gleichzeitig verwalten, einfach wechseln und vergleichen
- **Nachrichtenansicht pro Client**: im Server-Modus die Nachrichten eines bestimmten Clients anzeigen
- **Manuelles Hinzufügen von Clients für UDP**: im UDP-Server-Modus Client-Adressen manuell hinzufügen, um proaktiv Daten an eine bestimmte Adresse zu senden
- **Einklappbare Info-Leiste**: Das Infofenster klappt auf eine 28px breite Icon-Leiste zusammen und behält Protokoll-Badge, dreistufigen Statuspunkt, Log- und Autoantwort-Schalter, Bearbeiten, Client-Liste und Abonnements; ein Tooltip erklärt den Zustand, der eingeklappte Zustand wird gemerkt, und Fehler erscheinen in einem Overlay statt verloren zu gehen
- **Gegliedertes Infofenster**: Eigenschaften, Verkehr und Funktionen sind in beschriftete Zeilen getrennt, gesendet / empfangen / gesamt erscheinen als große Zahlen, eine aktive Verbindung zeigt zusätzlich Laufzeit und Wiederverbindungen, und die letzten drei Fehler bleiben sichtbar
- **Tastaturkürzel**: `Ctrl+Enter` zum Senden, `Ctrl+Tab` / `Ctrl+1..9` / `Ctrl+W` zum Verwalten der Tabs, `Ctrl+F` zur Nachrichtensuche, `Ctrl+N` für eine neue Verbindung und `Ctrl+K` zum Fokussieren der Nachrichteneingabe – alles unabhängig vom aktuellen Fokus

## Technische Highlights

### ⚡ Rasante Performance

- **Auf Rust basierend**: Zero-Cost-Abstraktionen, Speichersicherheit, keine Garbage Collection
- **Tokio-Async-Runtime**: leistungsstarke Ereignisschleife auf Basis von epoll/kqueue, die Millionen gleichzeitiger Verbindungen unterstützt

### 🎨 Moderne Oberfläche

- **GPUI-Framework**: GPU-beschleunigtes Rendering und Textrendering, flüssiges 60-fps-Erlebnis
- **Adaptives Theme**: folgt automatisch dem hellen/dunklen Systemmodus
- **Responsives Design**: adaptives Layout, das zu verschiedenen Bildschirmgrößen passt

### 🔧 Architektur

- **Eigenständige Last-Engine**: reine Logikebene ohne GPUI-Abhängigkeit, leicht wiederverwendbar und testbar; Token-Bucket-basierte Ratenbegrenzung für präzise Sendegeschwindigkeitskontrolle
- **Entkoppelte Kernlogik und UI**: Nachrichten-Handler sind unabhängig von der UI-Schicht; Netzwerkprotokollschicht und UI-Schicht sind sauber getrennt

## Benchmarks

Während der Entwicklung wurde NetAssistant mit der integrierten Last-Engine gegen sich selbst getestet, was half, mehrere Performance-Engpässe zu finden und zu optimieren (gebündelte Nachrichtenaktualisierungen, gebündelte Log-Schreibvorgänge usw.):

| Metrik | Ergebnis |
| ------ | ------ |
| Startzeit | < 100 ms |
| Speicherbedarf | < 20 MB |
| UI-Reaktionsfähigkeit | 60-fps-Rendering |

## Anwendungsfälle

- **Kommunikationsprüfung durch Entwickler**: Backend-Entwickler simulieren Hardware, die Daten sendet, bevor sie integriert wird; testen Sie Kommunikationslogik und Datenformate zwischen Client und Server, um Korrektheit und Robustheit des Servers zu prüfen
- **Test von Hardwaregeräten**: Hardware-Entwickler testen Sensoren, Controller und andere Geräte; Embedded-Entwickler prüfen die Implementierung des Netzwerkprotokoll-Stacks und die Übertragungseffizienz ressourcenbeschränkter Systeme
- **Lasttests der Dienstperformance**: Bewerten Sie Parallelitätsdurchsatz, Latenzverteilung und Stabilität Ihres eigenen Servers und lokalisieren Sie Performance-Engpässe schnell

## Verwandte Seiten

- [NetAssistant herunterladen](/de/download)
- [Anleitung für den Einstieg](/de/guide/)
- [FAQ](/de/faq)
- [Changelog](/de/changelog)
