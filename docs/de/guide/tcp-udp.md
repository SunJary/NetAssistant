---
title: "TCP/UDP-Debugging-Tutorial – Verbinden, Senden und automatische Antwort"
description: "Schritt-für-Schritt-Anleitung für TCP/UDP-Debugging: Decoder, Text- und Hex-Senden, periodische Tasks, Antwortregeln, Nachrichtensuche, IPv6 und UDP-Geräteerkennung."
---

# TCP/UDP-Debugging

> [NetAssistant herunterladen](/de/download) · [TCP-Debug-Tool](/de/tcp-debug-tool) · [Alle Funktionen](/de/features)

## TCP-Decoder

TCP ist ein Byte-Stream-Protokoll und leidet unter Sticky-/Split-Packet-Problemen. NetAssistant bietet Roh-, Zeilen-, Längenpräfix- und JSON-Decoder auf der Verbindungsdetailseite; wählen Sie einen passend zu Ihrem Protokollformat. Grenzregeln, Abwägungen und Fehlerbehebung finden Sie unter [TCP-Sticky-Packets](/de/tcp-sticky-packet).

![Screenshot des TCP-Decoders](../../../assets/screenshots/en/screenshot_tcp_decoder.png)

## Nachrichtenmodi

Wählen Sie über dem Eingabefeld unten den Sendemodus:

- **Textmodus**: Geben Sie einfache Zeichenkettennachrichten ein; bei JSON-Eingabe verwenden Sie die Schaltflächen „Verschönern“ und „Minimieren“, um die ausgehende Payload zu formatieren
- **Hex-Modus**: Geben Sie Daten im Hexadezimalformat ein, z. B. `0A0B0C`, geeignet für binäres Protokoll-Debugging

Der Empfangsbereich kann global zwischen den Anzeigeformaten Roh / Verschönert / Minimiert wechseln: verschönert zeigt eingerücktes JSON, minimiert entfernt Leerraum, und Nicht-JSON-Inhalte werden unverändert angezeigt.

### ASCII ↔ Hex-Konvertierung

Beim Umschalten zwischen Text- und Hex-Modus wird der Eingabeinhalt als UTF-8 konvertiert, sodass er nicht von Hand neu geschrieben werden muss:

- **Text → Hex**: Jedes Zeichen wird als zwei Großbuchstaben-Hex-Ziffern pro UTF-8-Byte kodiert, z. B. `ok` → `6F 6B`
- **Hex → Text**: Bytes werden zurück in Zeichen dekodiert; nicht druckbare Bytes werden als `\n` `\r` `\t` `\\` und `\xNN` maskiert, z. B. `00 FF` → `\x00 \xFF`

Dadurch läuft `Hex → Text → Hex` bytegenau zurück, sodass Binärdaten bei der Konvertierung nie verloren gehen; `${...}`-Variablenplatzhalter bleiben unverändert.

Sie können auch **mit der rechten Maustaste** in die Eingabe klicken und „In Hex konvertieren / In Text konvertieren“ wählen: Der ausgewählte Text (oder der gesamte Inhalt, wenn nichts ausgewählt ist) wird konvertiert, und das Ergebnis erscheint in einem schreibgeschützten Fenster, aus dem Sie kopieren können – die Eingabe selbst wird **nicht** umgeschrieben.

![Screenshot der ASCII-nach-Hex-Konvertierung](../../../assets/screenshots/en/screenshot_text_hex_convert.png)

### Inhalt aus einer Datei importieren

Klicken Sie in der Symbolleiste auf „Datei öffnen“, um eine lokale Datei in das Sendefeld zu laden:

1. Wählen Sie eine Datei (Limit 1 MiB; die Größe wird in einer lesbaren 1024-basierten Form wie `256 KB` angezeigt)
2. Wählen Sie die Dateikodierung: UTF-8 (strikte Dekodierung – ungültige Bytes fordern Sie auf, eine andere Kodierung zu wählen), GBK oder ANSI (Systemcodepage)
3. Sehen Sie sich das Ergebnis in der Vorschau an und klicken Sie auf „OK“, um das Sendefeld zu füllen

Im Hex-Modus wird die Datei als **rohe Bytes** importiert, ohne Kodierung; Inhalte über 4096 Byte fallen auf die Textbearbeitung zurück, während die Payload vollständig bleibt.

![Screenshot der Dateidatenquelle](../../../assets/screenshots/en/screenshot_file_source.png)

## Periodisches Senden und Sendetasks

**Periodisches Senden**: Aktivieren Sie das periodische Senden im Verbindungs-Tab, legen Sie das Sendeintervall (in Millisekunden) fest und klicken Sie auf `[Senden]`, um den aktuellen Inhalt des Sendefelds in diesem Intervall zu wiederholen; zum Stoppen deaktivieren. Geeignet für Langzeit-Stabilitätstests oder die Simulation von Geräte-Heartbeats.

**Zeilenweises Senden**: Nach dem Importieren einer Datei oder dem Einfügen mehrerer Zeilen wählen Sie „Zeilenweise senden“ als Sendemodus, um sie zeilenweise zu senden; Sie können ein Intervall pro Zeile, Schleifen und eine maximale Rundenzahl festlegen. Das Task-Panel zeigt den Live-Fortschritt mit Pause / Fortsetzen / Stopp / Löschen.

**Zeitgesteuerter Task (Heartbeat)**: Jede Verbindung unterstützt einen zeitgesteuerten Task, der eine einzelne Nachricht (mit `${...}`-Variablen) in festem Intervall wiederholt, optional automatisch mit der Verbindung startet; das Intervall kann im Task-Panel bearbeitet werden und wird sofort angewendet.

Ein „Suffix“-Selektor im Sendebereich (Keine / LF / CRLF) gilt für jede ausgehende Nachricht sowie für Zeilen-Sendetasks und die automatische Antwort.

## Automatische Antwort (Antwortregeln)

1. Klicken Sie im Verbindungs-Tab auf `[Regeln verwalten]`, um Regeln zu erstellen oder zu bearbeiten
2. Jede Regel besteht aus einer **Bedingung** und einer **Aktion**: Bedingungen unterstützen die Verschachtelung von „alle / eines / nicht“ und Prädikate wie enthält Bytes, fest exakt/maskiert, Präfix + Längenbereich, Byte/Ganzzahl an Offset, Suffix, Regex, Quelladresse und Prüfsummenvalidierung; die Aktion ist der bei einem Treffer gesendete Antwortinhalt und darf Variablen des empfangenen Frames wie `${rx.*}` verwenden
3. Der Schalter „Automatische Antwort“ auf der Verbindungsseite ist das einzige Hauptgate dieser Verbindung, und Regeln gelten nur innerhalb ihrer eigenen Verbindung (von oben nach unten ausgewertet, erster Treffer gewinnt)
4. Der Editor bietet einen „Inline-Testlauf“: Geben Sie ein Testframe ein, um sofort zu sehen, ob es trifft, die erste nicht erfüllte Bedingung und die gerenderte Antwort

![Screenshot der Antwortregeln](../../../assets/screenshots/en/screenshot_reply_rule.png)

Geeignet, um Server- oder Client-Antworten zu simulieren und die Verarbeitungslogik der Gegenstelle zu prüfen.

## Nachrichtenverwaltung

- **Nachricht kopieren**: Klicken Sie auf die Kopierschaltfläche eines Nachrichtenelements, um dessen Inhalt in die Zwischenablage zu kopieren (Text- und Hex-Format unterstützt)
- **Nachrichten als Favoriten**: Klicken Sie auf die Favoritenschaltfläche, um eine Nachricht zu den Favoriten hinzuzufügen, im Popup eine Anmerkung einzutragen und sie über die Stichwortsuche schnell wiederzufinden
- **Nachrichtenverlauf exportieren**: Klicken Sie auf die Exportschaltfläche und wählen Sie TXT / JSON / CSV, um lokal zu speichern
- **Echtzeit-Logging**: Schalten Sie „Log-Aufzeichnung“ ein, und alle Nachrichten werden asynchron in Echtzeit in eine Logdatei geschrieben (jede Nachricht wird automatisch auf die Festplatte geflusht). Standardmäßig werden Logs unter `Dokumente/NetAssistant/logs/` gespeichert; klicken Sie auf die Stiftschaltfläche, um den Pfad anzupassen, klicken Sie auf den Logdateinamen, um dessen Verzeichnis zu öffnen, und beim Trennen wird das Log automatisch geflusht und geschlossen

### Nachrichtensuche

Drücken Sie `Ctrl+F` oder klicken Sie auf das Lupensymbol in der Symbolleiste, um die Suchüberlagerung zu öffnen (nicht modal, oben rechts im Nachrichtenbereich schwebend):

1. Geben Sie ein Stichwort ein, um den Trefferzähler `i/n` live zu sehen (`0/0`, wenn nichts passt)
2. `Enter` oder `↓` springt zum nächsten Treffer; `Shift+Enter` oder `↑` springt zum vorherigen, mit Umbruch an den Enden
3. Die passende Zeile wird mit hellgrauem Hintergrund hervorgehoben und in den Sichtbereich gescrollt
4. `Esc` oder `✕` schließt die Überlagerung

Die Suche gleicht den **rohen Inhalt** der Nachrichten ab (unabhängig vom Anzeigeformat Roh/Verschönert/Minimiert) und erfasst nur Nachrichten, die aktuell im Speicher gehalten werden (nach Anwendung des Filters pro Client). Das Springen schaltet Auto-Scroll aus, damit das Verdrängen die Position nicht verschoben lässt.

![Screenshot der Nachrichtensuche](../../../assets/screenshots/en/screenshot_search.png)

### Begrenzung der Nachrichtenzahl

Das Eingabefeld „Letzte behalten“ neben Auto-Scroll in der Symbolleiste hat standardmäßig den Wert `10000`:

- Sobald die Grenze überschritten wird, werden die ältesten Nachrichten verworfen, damit der Speicher bei langen Lasttests nicht wächst. Drücken Sie Enter oder klicken Sie woanders hin (Blur), um den Wert anzuwenden
- `0` bedeutet unbegrenzt (der Speicher wächst dann mit dem Nachrichtenvolumen weiter)
- Das Ausschalten von Auto-Scroll setzt den Wert auf `0` und deaktiviert ihn: nichts wird verworfen, und die Liste ist vollständig eingefroren, was das Zurücklesen des Verlaufs angenehm macht
- Das erneute Einschalten von Auto-Scroll stellt den vorherigen Wert wieder her, kürzt die Liste sofort darauf und scrollt nach unten
- Hinweis: Bei deaktiviertem Verwerfen (`0` oder Auto-Scroll aus) sammeln sich Nachrichten weiter an, sodass der Speicher bei starkem oder langem Verkehr merklich wächst. Um ihn zurückzugewinnen, klicken Sie in der Symbolleiste auf „Leeren“ oder aktivieren Sie Auto-Scroll mit einer kleineren Grenze erneut – der Überschuss wird sofort verworfen und der Speicherbedarf sinkt

## IPv6-Unterstützung

Adressen unterstützen beim Anlegen einer Verbindung sowohl IPv4 als auch IPv6 – geben Sie `::1` oder `fe80::xxxx` ein, um in einer IPv6-Umgebung zu debuggen.

![IPv6-Screenshot](../../../assets/screenshots/en/screenshot_ipv6.png)

## Binden des lokalen Ports

Standardmäßig überlässt eine Client-Verbindung dem Betriebssystem die Wahl der lokalen Schnittstelle und eines kurzlebigen Ports. Wenn die Gegenstelle nach Quelladresse/-port filtert (Industriegeräte, Firewall-Regeln usw.), geben Sie diese unter Neue/Bearbeiten-Verbindung → „Weitere Einstellungen“ an:

- **Lokale Adresse**: die zu verwendende lokale IP (z. B. `192.168.1.100`); leer lassen für automatische Auswahl. Nur IP – Hostnamen werden nicht akzeptiert
- **Lokaler Port**: der zu verwendende lokale Port (z. B. `50000`); leer lassen für automatische Zuweisung

Nach dem Verbinden zeigt die Zeile „Lokal“ im linken Info-Panel den effektiven lokalen Endpunkt (einschließlich automatisch zugewiesener UDP-Ports). Die lokale Adressfamilie muss zur Remote-Seite passen: IPv4-Remote ↔ IPv4-Lokal, ebenso bei IPv6.

Hinweis: Bei einem festen lokalen Port können schnelle TCP-Wiederverbindungen kurz mit einem klaren Fehler fehlschlagen, während der Port in TIME_WAIT steht; ein von einem anderen Prozess belegter lokaler Port schlägt ebenfalls mit einer expliziten Fehlermeldung fehl.

## UDP-Szenarien

Für UDP-Client/Server, Broadcast und Antworten mehrerer Geräte im Detail siehe das [UDP-Debug-Tool](/de/udp-debug-tool).

### Manuelles Hinzufügen von Clients

UDP ist verbindungslos, daher kann ein Server seine Clients nicht von Natur aus erkennen. Im UDP-Server-Modus:

1. Klicken Sie auf `[+ Client hinzufügen]`
2. Geben Sie IP und Port des Zielclients ein
3. Nach dem Hinzufügen können Sie proaktiv Nachrichten an diese Adresse senden

![Screenshot des manuellen Hinzufügens von UDP-Clients](../../../assets/screenshots/en/screenshot_udp_add_client.png)

### Geräteerkennung (Host-Workstation / IoT-Debugging)

Wenn Sie IoT-/Embedded-Geräte im lokalen Netzwerk erkennen müssen:

Für die Auswahl der Broadcast-Adresse, den Umgang mit unerwarteten Antworten und die Fehlerbehebung bei ausbleibenden Antworten siehe [UDP-Broadcast-Geräteerkennung](/de/udp-broadcast-device-discovery).

1. Senden Sie einen Erkennungsbefehl an die Broadcast-Adresse (z. B. `192.168.1.255`)
2. Antworten aller Geräte werden normal angezeigt (nie nach Quelladresse gefiltert)
3. Geräteantworten von Nicht-Zieladressen werden mit einer **hellroten Hervorhebung** der Quelladresse markiert, mit einem Tooltip „Antwort von unerwarteter Adresse“ beim Überfahren
4. Keine wichtige Geräteantwort geht verloren, während Broadcast-Antworten klar von normalen Antworten an die Zieladresse unterschieden bleiben

![Screenshot des UDP-Broadcasts im Dark Mode](../../../assets/screenshots/en/screenshot_udp_stress_dark.png)

## Mehrere Verbindungen und Client-Ansicht

- **Multi-Tab-Verwaltung**: Wechseln Sie über Tabs zwischen Verbindungen; klicken Sie auf das `×` eines Tabs, um die Verbindung zu schließen; klicken Sie mit der rechten Maustaste auf eine Verbindung, um ihre gespeicherte Konfiguration zu löschen oder zu bearbeiten
- **Nachrichtenansicht pro Client**: Im Server-Modus zeigt das linke Panel die Liste der verbundenen Clients; klicken Sie auf eine Client-Adresse, um nur deren Nachrichten anzuzeigen, und erneut, um die Auswahl aufzuheben und alle Nachrichten anzuzeigen

## Hex-Modus und HEX-Editor

Für den Hex-Modus, die Textkonvertierung und Prüfsummen im Detail siehe [HEX-Senden](/de/hex-send).

![Screenshot des Hex-Modus](../../../assets/screenshots/en/screenshot_hex.png)

## Tastaturkürzel

| Kürzel | Aktion |
| -------- | ------ |
| `Ctrl+Enter` | Nachricht des aktuellen Tabs senden |
| `Ctrl+F` | Nachrichtensuch-Überlagerung öffnen (fokussiert sie erneut, wenn sie bereits offen ist; schließt sie nicht) |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Zum nächsten / vorherigen Tab wechseln |
| `Ctrl+PageDown` / `Ctrl+PageUp` | Zum nächsten / vorherigen Tab wechseln |
| `Ctrl+1` … `Ctrl+9` | Direkt zum N-ten Tab springen |
| `Ctrl+W` | Aktuellen Tab schließen |
| `Ctrl+N` | Neue Verbindung |
| `Ctrl+K` | Nachrichteneingabe fokussieren |
| `Esc` | Suchüberlagerung oder Favoritenliste schließen |

Verwenden Sie unter macOS `Cmd` statt `Ctrl`. Die Kürzel funktionieren unabhängig vom aktuellen Fokus: Sie stehen zur Verfügung, egal ob der Fokus in einer Eingabe, im HEX-Editor oder auf freiem Raum liegt. Eine Ausnahme: In einem Code-Editor (Nachrichteneingabe, automatische Antwort, Lasttest-Payload) öffnet `Ctrl+F` das eigene Suchpanel des Editors statt der Nachrichtensuch-Überlagerung.
