# Torkel: Entwürfe für Verfassung und Spezifikationen

Version 0.3, Stand 25.12.2026. Diese Entwürfe sind die Eingaben für `/speckit-constitution` und `/speckit-specify`. Aufbau wie die Vorlagen von Spec Kit 1.5: Nutzergeschichten mit Priorität, Abnahmeszenarien, Anforderungen, Erfolgskriterien. Unklares ist mit `[NEEDS CLARIFICATION]` markiert und verweist auf den offenen Punkt. Nach Pareto sind die Features 001 und 002 ausführlich, 003 bis 006 als Umriss. Sie werden ausgearbeitet, wenn sie an der Reihe sind.

Kennzeichnung: **[E]** entschieden von Max, **[V]** Vorschlag von Claude.

**Hinweis vom 25.12.2026:** Feature 001 und der Grundsatz 8 gehen noch vom Fork von ProtonUp-Qt aus (D-02). Die Technik ist offen (O24, siehe `09-technik-evaluation.md`). Nach dem Entscheid werden die Entwürfe angepasst. Feature 002 beschreibt das Verhalten und gilt unabhängig von der Technik.

## Verfassung (Entwurf)

Vision [E]: Torkel soll das Spielen auf dem Mac spürbar einfacher machen, als sauberes Produkt, und zeigen, was ein kleines Team mit KI schaffen kann.

Grundsätze:

1. **Isolation zuerst [E].** Torkel schreibt nur in seinen eigenen Datenordner. Das native Steam ist tabu.
2. **Wine direkt, keine virtuelle Maschine [E].**
3. **Keine Annahmen [E].** Unklares wird markiert und von Max entschieden, nie geraten.
4. **Lizenztreue [E].** Torkel steht unter GPL-3.0. D3DMetal liegt nie im Repo oder im Release. Der Nutzer lädt Apples Datei selbst, Torkel lädt sie nie.
5. **Fairness [E].** Easy Anti-Cheat wird nicht umgangen, um online zu spielen.
6. **Einfachheit [E].** Ein Auswahlfeld, wenige Knöpfe, kein Terminal für den Nutzer.
7. **Pareto [E].** Zuerst der kürzeste Weg zu einem spielbaren Steam-Spiel, Ausbau danach.
8. **Erweiterbar über Plugins [E].** Jedes Build ist ein Plugin mit Art und Architektur.
9. **Geprüft statt behauptet [V].** Jede Anforderung hat einen Test. Die Abnahme macht Max.
10. **Sicherheit [V].** Keine Zugangsdaten, nur HTTPS aus festgelegten Quellen, keine Administratorrechte, keine Telemetrie.

Steuerung: Änderungen an den Grundsätzen nur durch Max. Jede Änderung kommt ins Entscheidungslog.

---

## Feature 001: macOS-Basis

**Eingabe für `/speckit-specify`:** Den Fork von ProtonUp-Qt so bereinigen, dass die App unter dem Namen Torkel auf macOS mit Apple Silicon startet und im Auswahlfeld «Installieren für» den Eintrag «Windows-Steam» zeigt. Linux-spezifische Teile entfallen. Plugin-System, Download-Logik und Installationsdialog bleiben unverändert nutzbar.

### Nutzergeschichten

**Geschichte 1, Priorität P1: Torkel startet auf dem Mac**
Als Mac-Nutzer starte ich Torkel und sehe das Hauptfenster.
- Warum P1: Ohne lauffähige App ist nichts anderes prüfbar.
- Eigenständig prüfbar: App starten, Fenster erscheint.
- Abnahmeszenarien:
  1. Gegeben ein Mac mit Apple Silicon, wenn ich Torkel starte, dann erscheint das Hauptfenster ohne Fehlermeldung.
  2. Gegeben der erste Start, wenn das Fenster erscheint, dann existiert der Torkel-Datenordner mit Konfigurationsdatei.

**Geschichte 2, Priorität P1: Auswahl des Launchers**
Als Nutzer wähle ich im Feld «Installieren für» meinen Launcher.
- Warum P1: Vorgabe von Max, Bedienung wie ProtonUp-Qt.
- Abnahmeszenarien:
  1. Gegeben das Hauptfenster, wenn ich das Auswahlfeld öffne, dann sehe ich «Windows-Steam».
  2. Gegeben ein zusätzlicher Eintrag in der Liste der Ziele, wenn ich die App starte, dann erscheint er im Auswahlfeld, ohne dass die Oberfläche geändert wurde.

**Geschichte 3, Priorität P2: Keine Linux-Reste**
Als Nutzer sehe ich keine Funktionen, die nur unter Linux Sinn ergeben.
- Abnahmeszenarien:
  1. Gegeben das Hauptfenster, dann fehlen «Get tools from Flathub» und «Show game list».

### Randfälle
- Start auf einem Mac mit Intel-Prozessor: Torkel zeigt eine Meldung, dass nur Apple Silicon unterstützt wird.
- Der Datenordner lässt sich nicht anlegen: verständliche Meldung, kein Absturz.

### Anforderungen
- **FR-001:** Torkel MUSS auf macOS mit Apple Silicon ohne die Linux-Abhängigkeiten `pyxdg`, D-Bus, `vdf`, `steam` und `inputs` starten.
- **FR-002:** Torkel MUSS das Auswahlfeld «Installieren für» mit dem Eintrag «Windows-Steam» zeigen.
- **FR-003:** Die Einträge des Auswahlfelds MÜSSEN aus einer Liste stammen, die sich ohne Umbau der Oberfläche erweitern lässt.
- **FR-004:** Torkel MUSS beim ersten Start seinen Datenordner anlegen. [NEEDS CLARIFICATION: Ort `~/Library/Application Support/Torkel/` bestätigen, Vorschlag T1]
- **FR-005:** Torkel MUSS seine Einstellungen im Datenordner speichern.
- **FR-006:** Plugin-Lader, Download-Logik und Installationsdialog MÜSSEN weiter funktionieren.
- **FR-007:** Die bestehenden automatischen Tests, die nicht an Linux gebunden sind, MÜSSEN weiter bestehen.
- **FR-008:** Name, Fenstertitel und Kennung der App MÜSSEN «Torkel» lauten. Der Hinweis auf ProtonUp-Qt als Ursprung und die GPL-3.0 bleiben erhalten.

### Erfolgskriterien
- **SC-001:** Auf dem Zielgerät startet Torkel bei zehn von zehn Versuchen ohne Fehlermeldung.
- **SC-002:** TF-01 und TF-02 sind bestanden.
- **SC-003:** Im Programmcode gibt es keinen Import der entfernten Linux-Abhängigkeiten mehr.

### Offene Stellen
- [NEEDS CLARIFICATION: Mindestversion von macOS, O1]
- [NEEDS CLARIFICATION: Sprache der Repo-Dokumente, O18]

---

## Feature 002: Ein-Klick-Steam

**Eingabe für `/speckit-specify`:** Ein Knopf «Einrichten» prüft die Voraussetzungen, lädt eine geprüfte Laufzeit (fertig gebaute Wine-Variante auf Basis von CrossOver), bindet D3DMetal aus Apples Datei ein, die der Nutzer auswählt, legt eine eigene Windows-Umgebung an und installiert Windows-Steam darin. Knöpfe «Steam starten» und «Steam beenden» steuern Steam. Das nativ installierte Steam von macOS bleibt unberührt. Ziel ist mindestens ein spielbares Steam-Spiel. Elden Ring im Offline-Modus ist das erste Testspiel, aber kein Muss.

### Nutzergeschichten

**Geschichte 1, Priorität P1: Einrichten in einem Durchlauf**
Als Nutzer klicke ich «Einrichten» und erhalte eine fertige Windows-Umgebung mit Windows-Steam, ohne ein Terminal zu öffnen.
- Warum P1: Das ist der Kern des Nutzens.
- Eigenständig prüfbar: Nach dem Durchlauf zeigt die App «Bereit».
- Abnahmeszenarien:
  1. Gegeben erfüllte Voraussetzungen und keine Umgebung, wenn ich «Einrichten» wähle, dann lädt Torkel die Laufzeit, legt die Umgebung an, installiert Windows-Steam und zeigt «Bereit».
  2. Gegeben fehlendes Rosetta 2, wenn ich «Einrichten» wähle, dann stoppt Torkel vor jedem Download und zeigt, wie Rosetta 2 installiert wird.
  3. Gegeben Apples Datei des Game Porting Toolkit, wenn ich sie auswähle und den Lizenzhinweis bestätige, dann ist D3DMetal eingebunden. Ohne Datei richtet Torkel ohne D3DMetal ein und sagt, was dann nicht läuft.
  4. Gegeben ein Fehler mitten in der Einrichtung, dann räumt Torkel auf, zeigt «Fehler» mit Meldung, und ein neuer Versuch ist möglich.

**Geschichte 2, Priorität P1: Steam starten und beenden**
Als Nutzer starte und beende ich Windows-Steam per Knopf.
- Abnahmeszenarien:
  1. Gegeben der Zustand «Bereit», wenn ich «Steam starten» wähle, dann erscheint das Fenster von Windows-Steam und ich melde mich selbst an.
  2. Gegeben laufendes Steam, wenn ich «Steam beenden» wähle, dann läuft kein Prozess der Umgebung mehr.

**Geschichte 3, Priorität P1: Natives Steam bleibt unberührt**
Als Nutzer verlasse ich mich darauf, dass mein Steam für macOS unverändert bleibt.
- Abnahmeszenarien:
  1. Gegeben installiertes natives Steam, wenn ich einrichte, Steam starte und beende, dann ist der Dateibestand des nativen Steam identisch und es startet normal.

**Geschichte 4, Priorität P1: Ein Spiel spielen**
Als Nutzer installiere ich ein Spiel in Windows-Steam und spiele es. Elden Ring ist das erste Testspiel und läuft nur offline. Es ist kein Muss.
- Abnahmeszenarien:
  1. Gegeben ein installiertes Spiel, wenn ich es starte, dann läuft es 30 Minuten ohne Absturz.
- [NEEDS CLARIFICATION: Methode des Offline-Starts und ob Torkel ihn automatisiert oder nur beschreibt, O10]

**Geschichte 5, Priorität P2: Zustand sehen**
Als Nutzer sehe ich jederzeit, ob die Umgebung nicht eingerichtet, in Arbeit, bereit oder fehlerhaft ist.

### Randfälle
- Netz fällt während eines Downloads aus.
- Zu wenig freier Speicher.
- Eine Umgebung existiert bereits.
- Der Mac geht während der Einrichtung in den Ruhezustand.
- Natives Steam läuft gleichzeitig. [NEEDS CLARIFICATION: Verhalten im Parallelbetrieb, O4]
- Steam aktualisiert sich beim ersten Start selbst.

### Anforderungen
- **FR-001:** Torkel MUSS vor der Einrichtung Apple Silicon, macOS-Version, Rosetta 2 und freien Speicher prüfen. [NEEDS CLARIFICATION: Mindestversion O1, Mindestspeicher]
- **FR-002:** Torkel MUSS eine festgelegte, geprüfte Laufzeit laden. [NEEDS CLARIFICATION: welche Laufzeit, O22]
- **FR-003:** Nutzer MÜSSEN Apples Datei des Game Porting Toolkit auswählen können. Torkel MUSS D3DMetal daraus einbinden und vorher Apples Lizenzhinweis zeigen. Torkel DARF D3DMetal NICHT selbst laden.
- **FR-004:** Torkel MUSS die Windows-Umgebung in seinem Datenordner anlegen.
- **FR-005:** Torkel MUSS MSync oder ESync einschalten und D3DMetal, wenn es eingebunden ist. [NEEDS CLARIFICATION: genaue Einstellungen, O11]
- **FR-006:** Torkel MUSS den Windows-Installer von Steam über HTTPS von Valve laden und in der Umgebung installieren. [NEEDS CLARIFICATION: genaue Adresse prüfen]
- **FR-007:** Nutzer MÜSSEN Windows-Steam über «Steam starten» starten können.
- **FR-008:** Nutzer MÜSSEN Windows-Steam über «Steam beenden» sauber beenden können.
- **FR-009:** Torkel DARF NICHT in die App oder den Datenordner des nativen Steam schreiben. [NEEDS CLARIFICATION: genaue Pfade, O3]
- **FR-010:** Torkel MUSS den Zustand der Umgebung anzeigen.
- **FR-011:** Torkel MUSS bei jedem Fehler eine verständliche Meldung zeigen, aufräumen und einen Protokolleintrag schreiben.
- **FR-012:** Torkel DARF KEINE Zugangsdaten verarbeiten oder speichern.
- **FR-013:** Torkel MUSS die Einrichtung ohne Terminal durchführen. Ausnahme: Installation von Rosetta 2.

### Schlüsselobjekte
- **Build:** Art, Version, Architektur, Ort.
- **Umgebung:** Ort, Zustand, Renderer, verwendete Builds.
- **Ziel:** Name und Art des Eintrags im Auswahlfeld.

### Erfolgskriterien
- **SC-001:** Die Einrichtung endet auf dem Zielgerät mit «Bereit», ohne Terminal (TF-10).
- **SC-002:** Mindestens ein Spiel läuft 30 Minuten ohne Absturz. Elden Ring wird zuerst geprüft (TF-20).
- **SC-003:** Elden Ring läuft flüssig bei 1080p, Ziel 60 FPS (TF-21). [NEEDS CLARIFICATION: Mindestwert und Messmethode, O12]
- **SC-004:** Elden Ring ist vollständig mit dem Xbox-Controller spielbar (TF-22).
- **SC-005:** Der Spielstand gleicht sich über Steam Cloud zwischen Linux und Mac ab (TF-23).
- **SC-006:** Der Dateibestand des nativen Steam ist nach allen Schritten unverändert (TF-16).

---

## Feature 003: Build-Verwaltung (Umriss)

Versionen der Laufzeit auflisten, wählen, installieren, aktualisieren und entfernen. Das ist der Kern des Gegenstücks zu ProtonUp-Qt. Checksumme prüfen, wenn die Quelle eine liefert. Jedes Build trägt Art und Architektur. Ein Build, das die Umgebung nutzt, lässt sich nicht entfernen. Deckt FA-10 bis FA-18, QA-06. Offen: O9.

## Feature 004: Renderer und DXMT (Umriss)

Auswahl des Grafik-Übersetzers (D3DMetal oder DXMT) für die Umgebung. DXMT ist in der Laufzeit enthalten. Deckt FA-25 und den DXMT-Teil von FA-10 bis FA-12.

## Feature 005: Komfort (Umriss)

Protokoll anzeigen, Umgebung entfernen, feinere Fehlermeldungen, alle neuen Texte auf Deutsch und Englisch. Deckt FA-26, FA-40, FA-41, QA-08.

## Feature 006: Release (Umriss)

Paketierung als App, Signierung, Notarisierung, Anleitung, Lizenzdateien. D3DMetal ist nicht im Paket. Deckt RB-03 bis RB-05, QA-07. Offen: O6, O8, O16, O17.
