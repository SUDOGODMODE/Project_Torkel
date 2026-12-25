# Torkel: Testkonzept

Version 0.3, Stand 25.12.2026. Kennzeichnung: **[E]** entschieden von Max, **[V]** Vorschlag von Claude, **[P]** zu prüfen. Alle Testfälle sind Vorschläge, ihre Abnahmekriterien stammen aus `02-loesungsanforderungen.md`.

## 1. Teststufen

| Stufe | Inhalt | Wo | Wer |
|---|---|---|---|
| Automatische Tests | Plugins, Download-Logik, Pfade, Isolation mit simuliertem Dateisystem (pytest, wie im bestehenden Ordner `tests/`) | Entwicklungsumgebung | Claude mit Agents |
| Integrationstests | Echte Downloads, Installation und Entfernen von Builds | Mac | Claude mit Agents, Max gibt frei |
| Systemtests | Einrichtung von Anfang bis Ende, Start und Ende von Steam | Mac | Max mit Claude |
| Abnahmetests | Elden Ring: Start, Stabilität, Leistung, Controller, Spielstand | Mac | Max |

## 2. Testumgebung

- MacBook Pro M4 Pro, macOS-Version nach O1.
- Xbox-Controller.
- Steam-Konto von Max. Anmeldung nur durch Max.
- Linux-PC von Max für den Gegentest des Spielstands.
- Natives Steam auf dem Mac installiert, für den Isolationstest.

## 3. Testfälle

### 3.1 App-Funktionen

| ID | Testfall | Erwartung | Deckt |
|---|---|---|---|
| TF-01 | App starten, Auswahlfeld öffnen | Feld «Installieren für» zeigt «Windows-Steam» | FA-01, FA-02 |
| TF-02 | Testeintrag in die Liste der Ziele aufnehmen | Eintrag erscheint im Auswahlfeld, Oberfläche unverändert | FA-03 |
| TF-03 | «Version hinzufügen», eine Laufzeit installieren, Info öffnen | Versionen werden gelistet, Build erscheint in der Liste, Release-Seite öffnet sich | FA-10, FA-11, FA-18 |
| TF-04 | Ältere Version installiert lassen, auf Updates prüfen | Neuere Version wird angezeigt und lässt sich installieren | FA-12 |
| TF-05 | Unbenutztes Build entfernen, dann ein benutztes | Unbenutztes wird entfernt, benutztes wird mit Begründung verweigert | FA-13, FA-14 |
| TF-06 | Apples Datei des Game Porting Toolkit auswählen | Lizenzhinweis erscheint, nach Bestätigung ist D3DMetal eingebunden. Ohne Datei bleibt D3DMetal aus. Torkel lädt nichts von Apple. | FA-15 |
| TF-07 | Archiv mit falscher Checksumme unterschieben | Installation bricht ab, Meldung, kein Build installiert | FA-16 |
| TF-08 | Test-Plugin mit Architektur arm64 ergänzen | Plugin wird geladen, Architektur wird angezeigt, bestehende Bausteine unverändert | FA-17, QA-06 |
| TF-09 | Einrichtung starten bei fehlender Voraussetzung (simuliert) | Ablauf endet vor der Einrichtung mit verständlicher Meldung | FA-20 |
| TF-10 | «Einrichten» auf sauberem System | Umgebung liegt im Torkel-Datenordner, MSync oder ESync aktiv, D3DMetal aktiv, wenn Apples Datei eingebunden ist, Windows-Steam installiert, Zustand «Bereit», kein Terminal nötig | FA-21 bis FA-24, FA-27 |
| TF-11 | Renderer von D3DMetal auf DXMT und zurück stellen | Einstellung wird übernommen und nach Neustart behalten | FA-25 |
| TF-12 | «Umgebung entfernen» | Nur der Ordner der Umgebung ist gelöscht, Builds bleiben, natives Steam unverändert | FA-26, QA-01 |
| TF-13 | «Steam starten», dann «Steam beenden» | Windows-Steam startet, nach dem Beenden laufen keine Prozesse der Umgebung mehr | FA-30, FA-31 |
| TF-14 | Nach mehreren Aktionen das Protokoll öffnen | Jede Aktion hat einen Eintrag mit Zeit und Ergebnis | FA-40 |
| TF-15 | Netz während Download trennen, Speicher knapp machen, Installer scheitern lassen | Verständliche Meldung, keine halben Zustände | FA-41 |

### 3.2 Qualität

| ID | Testfall | Erwartung | Deckt |
|---|---|---|---|
| TF-16 | Dateibestand des nativen Steam vor Einrichtung, nach Einrichtung und nach Entfernen vergleichen. Natives Steam starten. | Dateibestand identisch, natives Steam startet normal | QA-01 |
| TF-17 | Netzverkehr und Dateien der App prüfen | Nur HTTPS zu den festgelegten Quellen, keine Zugangsdaten in Dateien oder Protokoll, keine Abfrage von Administratorrechten | QA-07 |
| TF-18 | App auf Deutsch und Englisch durchklicken | Alle neuen Texte in beiden Sprachen vorhanden | QA-08 |
| TF-19 | Automatische Tests ausführen | Alle Tests grün | QA-09 |

### 3.3 Abnahme mit Testspiel (Elden Ring zuerst, kein Muss)

| ID | Testfall | Erwartung | Deckt |
|---|---|---|---|
| TF-20 | Ein Spiel über «Steam starten» und Steam starten, 30 Minuten spielen. Elden Ring zuerst, offline. Läuft es nicht, zählt ein anderes Spiel. | Spiel startet, kein Absturz | FA-32, QA-03 |
| TF-21 | Bildrate bei 1080p messen. Methode und Mindestwert nach O12. | Mindestwert erreicht, Ziel 60 FPS | QA-02 |
| TF-22 | Spiel vollständig mit dem Xbox-Controller steuern | Alle Eingaben funktionieren, Tastensymbole stimmen | QA-04 |
| TF-23 | Spielstand von Linux auf dem Mac laden, auf dem Mac weiterspielen, unter Linux prüfen | Fortschritt in beiden Richtungen vorhanden | QA-05 |

### 3.4 Release

| ID | Testfall | Erwartung | Deckt |
|---|---|---|---|
| TF-24 | Release-Paket prüfen | GPL-3.0-Lizenz und Quellhinweise enthalten, D3DMetal nicht im Paket, App signiert und notarisiert | RB-03, RB-04, RB-05 |

## 4. Fehlerklassen und Abnahme

| Klasse | Bedeutung | Folge |
|---|---|---|
| 1 | Verhindert die Nutzung oder verletzt die Isolation | Keine Abnahme |
| 2 | Muss-Anforderung nicht erfüllt, Umgehung möglich | Abnahme nur mit Entscheid von Max |
| 3 | Soll- oder Kann-Anforderung nicht erfüllt, Schönheitsfehler | Abnahme möglich, Punkt geht auf die Liste für v2 |

Abnahme M4: Alle Testfälle zu Muss-Anforderungen bestanden, keine offenen Fehler der Klasse 1.

## 5. Testprotokoll

Jeder Testlauf wird mit Datum, macOS-Version, Versionen von Laufzeit und D3DMetal, Ergebnis je Testfall und offenen Fehlern festgehalten.

## 6. Machbarkeitsnachweis in der Initialisierung

Vor M1 werden ohne Torkel, mit einer bestehenden App (Whisky), geprüft: TF-20 bis TF-23 und der Parallelbetrieb mit nativem Steam (O4). Das Ergebnis entscheidet über die Durchführungsfreigabe und liefert die Einstellungen für FA-22 (O11).
