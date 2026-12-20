---
title: Pipeline-Editor – Frames in lesbare Nachrichten und Diagramme verwandeln
description: "Mit der Anzeige-Pipeline von NetAssistant arbeiten: Editor öffnen, Schritte schreiben, Schlüssel speichern, jeden Schritt in der Vorschau prüfen, Anzeigemodi wechseln und Pipeline-Werte als Diagramme darstellen – inklusive ausführbarer Rezepte."
---

# Pipeline-Editor

Eine Pipeline verwandelt einen empfangenen Frame in lesbaren Text und Zahlen. Sie ist **ausschließlich für die Anzeige** zuständig:
Die Bytes auf der Leitung, die Hex-Ansicht und die exportierten Rohdaten werden nie verändert.

Pipelines werden pro Verbindung konfiguriert. Verbindungen ohne Pipeline zeigen den Rohframe
genau wie bisher.

## Editor öffnen

Öffnen Sie das Kontextmenü der Verbindung und wählen Sie den Pipeline-Eintrag, oder verwenden Sie die Pipeline-Schaltfläche
in der Symbolleiste der Nachrichtenliste. Der Editor ist zweigeteilt: links die Schritte, rechts die Werkzeuge.

![Screenshot des Pipeline-Editors](../../../assets/screenshots/en/screenshot_pipeline_editor.png)

## Schritte schreiben

Jede Zeile ist ein Schritt. Ein Schritt ohne Argument arbeitet auf dem **Hauptwert** (`self`),
der mit den empfangenen Bytes startet:

```
base64_decode
json_parse
get("/data/temp")
float(self)
```

- `let name = expression` hält einen Zwischenwert fest, ohne den Hauptwert zu verändern;
- `function(a, b)` übergibt positionale Argumente;
- `function(key: ..., mode: ...)` übergibt benannte Argumente;
- `value |> function` leitet einen Wert in eine Funktion.

Klicken Sie im Editor auf Hilfe, um die integrierte Syntaxübersicht zu öffnen, oder lesen Sie die vollständige
[Sprachreferenz](/de/pipeline-language).

## Schlüssel verwalten

Schlüssel gehören nie in den Pipeline-Text. Speichern Sie sie im Tab **Schlüssel** und referenzieren Sie sie
über den Namen:

```
sm4_decrypt(key: hex_decode(secret.pk), mode: "cbc", iv_hex: "00000000000000000000000000000000", padding: "pkcs7")
```

- Schlüssel werden im Schlüsselbund des Betriebssystems gespeichert (Windows Anmeldeinformationsverwaltung / macOS Keychain);
  ist kein Schlüsselbund verfügbar, wird auf eine lokale Datei zurückgegriffen und der Editor zeigt einen Warnhinweis
  zum fehlenden Schutz;
- Der Speicher übernimmt Text unverändert: Ein hexadezimaler Schlüssel benötigt `hex_decode`, eine Passphrase wird
  als UTF-8-Bytes verwendet;
- Vorschauen zeigen `***`, und eine Pipeline kann keinen reinen Schlüssel ausgeben.

## Vor dem Speichern prüfen

Die Vorschau führt die Pipeline gegen die **ausgewählte Nachricht** aus und zeigt Wert und Typ jedes Schritts,
sodass eine falsche Dekodierung sichtbar wird, bevor sie die Nachrichtenliste erreicht.

Validierungsfehler nennen den fehlerhaften Schritt und die Spalte:

- unbekannte Funktion oder falscher Argumentname bzw. falsche Argumentanzahl;
- nicht definierte Variable;
- nicht gesetzter Schlüssel (im Tab Schlüssel erfassen oder den Namen korrigieren).

Solange ein Fehler vorhanden ist, wird das Speichern blockiert, sodass eine fehlerhafte Pipeline keine Nachrichten verdecken kann.

## Anzeigemodi und Fehler-Markierungen

Die Nachrichtenliste kann den **Rohframe** oder das **Pipeline-Ergebnis** anzeigen. Schlägt die Pipeline bei einer Nachricht fehl,
behält diese Nachricht eine Fehler-Markierung; beim Überfahren mit der Maus werden der fehlerhafte Schritt und der Grund angezeigt.
Der Rohframe ist immer verfügbar, ein Fehler in der Pipeline führt daher nie zu Datenverlust.

## Diagramme

Die Achsen von Diagrammen sind ebenfalls Pipeline-Ausdrücke: Legen Sie in der Diagrammkonfiguration `x` (Zeit oder Index)
und `y` (Wert) fest, wählen Sie den Anzeigemodus und öffnen Sie anschließend das Diagrammfenster, um die ausgewählte Serie
als Zeitverlauf zu sehen. Die Werte stammen aus derselben Pipeline-Ausgabe, die auch in der Nachrichtenliste angezeigt wird.

![Screenshot des Diagrammfensters](../../../assets/screenshots/en/screenshot_chart_dialog.png)

Keiner der beiden Ausdrücke muss von Hand getippt werden:

- **Felder**: Die Feldauswahl „取字段“ neben jeder Achse listet die JSON-Endfelder der zuletzt empfangenen Nachricht, Offsets in den Rohbytes
  und den Hauptwert gruppiert auf und fügt den passenden Ausdruck an der Cursorposition ein;
- **Vorlagen**: füllen beide Achsen für die häufigen Fälle (Einzelwert, JSON-Feld, 16-Bit-Binärwert, Framelänge);
- **Probe**: wertet den Ausdruck der Y-Achse gegen diese Nachricht aus und zeigt Wert, Zeitpunkt und Quelle oder den Fehlergrund, bevor Sie speichern;
- Ein Rechtsklick auf eine Nachrichtenblase bietet **Als Diagramm-Y-Achse setzen** für dieselbe Feldliste.

Validierungsfehler nennen die Achse und die Spalte (zum Beispiel `Y-Achse, Spalte 5: …`) – Diagramm-Ausdrücke sind ein einzelner Ausdruck,
daher gibt es keine Schrittnummer.

## Wie es weitergeht

- [Rezepte für Pipelines](/de/pipeline-cookbook): neun ausführbare Rezepte von Base64 bis zum doppelten
  SM4-Umschlag, dazu eine Tabelle zur Fehlersuche;
- [Sprachreferenz](/de/pipeline-language): jede Funktion, die Schlüsselregeln und die Diagramm-Semantik.
