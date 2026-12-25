# Torkel: Lückenanalyse

Version 0.1, Stand 25.12.2026. Frage von Max: Was haben wir noch nicht definiert und analysiert? Ergebnis: 79 Lücken in neun Bereichen, dazu 8 Aussagen, die nur aus zweiter Hand oder aus dem Gedächtnis stammen.

Priorität: **K** kritisch (kann das Projekt stoppen oder umlenken), **H** hoch, **M** mittel, **T** tief.
Art: **Mac** = am Mac prüfen, **R** = recherchieren, **E** = Entscheid Max, **S** = spezifizieren.

## 1. Die zehn kritischsten Lücken

1. **Steam unter Wine (L-A02):** Unbewiesen, ob der Steam-Client unter Wine auf macOS läuft.
2. **Wine-Build (L-A03):** Unklar, welcher Build ESync enthält und zu D3DMetal passt.
3. **D3DMetal (L-A04, L-D01):** Bezugsquelle, passende Version und Lizenzlage sind offen.
4. **Elden Ring offline (L-A05, L-D03):** Methode, Folgen für Steam Cloud, Nutzungsbedingungen.
5. **Gatekeeper (L-A13, L-H06):** Laufen geladene Wine-Programme, lässt sich die Python-App notarisieren.
6. **Lebensdauer (L-F05):** v1 hängt an Rosetta 2. Der Weg zu ARM64 ist nicht analysiert.
7. **Wettbewerb und Alleinstellung (L-F01, L-F02):** Andere Apps sind nur namentlich erfasst.
8. **Freigabekriterien M1 (L-G01):** Kein definiertes Bestehen, kein Ausweichplan.
9. **Ausgangslage am Mac (L-A01):** macOS-Version, Rosetta 2, Speicher sind unbekannt.
10. **Unbestätigte Vorschläge (L-C01):** 19 Anforderungen, alle 24 Testfälle, Rollen, Inkremente.

## 2. Register

### A. Machbarkeit und Technik

| ID | Prio | Art | Lücke |
|---|---|---|---|
| L-A01 | K | Mac | macOS-Version, Rosetta 2, freier Speicher, Zustand des nativen Steam (O1, O3). |
| L-A02 | K | Mac, R | Steam-Client unter Wine auf macOS: Anmeldung, Shop, Bibliothek, Download. Steam hat 32-Bit-Teile, macOS führt keine 32-Bit-Programme aus. Welcher Wine-Modus das löst, ist ungeprüft (O14). |
| L-A03 | K | R, Mac | Wine-Build: Quelle, Version, ob ESync oder MSync enthalten ist, ob er zu D3DMetal passt. Bisher nur Versions-Tags gesehen (O11). |
| L-A04 | K | R | D3DMetal: Bezugsquelle (Gcenx 3.0-3, Sikarugir-Repo 4.0, Apple), Verträglichkeit mit Wine-Version und macOS-Version, technische Einbindung. |
| L-A05 | K | Mac, R | Elden Ring offline: genaue Methode, Wirkung auf Steam Cloud und Erfolge, Verhalten der Erweiterung Shadow of the Erdtree (O10). |
| L-A06 | H | Mac | Leistung: Messmethode, Grafikeinstellungen, Auflösung am eingebauten Bildschirm oder externen Monitor, Ruckler beim ersten Laden von Effekten, Wärme und Akku (O12). |
| L-A07 | H | Mac | Xbox-Controller unter Wine: Bluetooth oder Kabel, Vibration, Tastensymbole, Zusammenspiel mit Steam Input. |
| L-A08 | M | Mac | Ton: Aussetzer, Verzögerung. |
| L-A09 | M | Mac | Bild: Vollbild, Retina-Skalierung, Mauszeiger, mehrere Bildschirme. |
| L-A10 | H | Mac | Steam Cloud zwischen Linux und Mac: gleicher Speicherort, Konflikte. Ob Elden Ring Steam Cloud nutzt, ist ungeprüft. |
| L-A11 | H | Mac | Parallelbetrieb von nativem Steam und Windows-Steam mit demselben Konto (O4). |
| L-A12 | H | R, Mac | Aufbau der Windows-Umgebung: Windows-Version, Zusatzpakete (Schriften, Laufzeitbibliotheken), Abfragen von Wine beim ersten Start. |
| L-A13 | H | R, Mac | Gatekeeper: Laufen geladene, unsignierte Wine-Programme? Ein Entwicklerbericht nennt strengere Prüfungen in macOS 26, besonders unter Rosetta. |
| L-A14 | M | Mac | Windows-Umgebung in einem Pfad mit Leerzeichen (`Application Support`): verträglich? |
| L-A15 | M | S | Prozesssteuerung: laufende Prozesse erkennen, sauber beenden, Verhalten bei Ruhezustand und beim Schliessen der App. |
| L-A16 | M | R | Speicherbedarf von Elden Ring, Steam und Builds. Spiele auf externem Laufwerk. |
| L-A17 | M | R | Prozessorbefehle unter Rosetta 2 (z. B. AVX), abhängig von der macOS-Version. |

### B. Fork

| ID | Prio | Art | Lücke |
|---|---|---|---|
| L-B01 | H | Mac | ProtonUp-Qt wurde auf macOS nie gestartet. |
| L-B02 | H | S | Inventar je Datei und Funktion (behalten, ändern, entfernen). `util.py` (1'140 Zeilen) und `pupgui2.py` (651 Zeilen) sind mit Linux-Teilen verflochten, die Abhängigkeiten sind nicht kartiert. |
| L-B03 | M | E | Verhältnis zum Ursprungsprojekt: harter Fork oder zusammenführbar bleiben, Kontakt zum Autor, Beiträge zurückgeben. |
| L-B04 | M | S | Pflichten aus GPL-3.0 beim Umbenennen: Urhebervermerke, Kennzeichnung der Änderungen. |
| L-B05 | M | S | Mac-Bedienkonventionen: Menüleiste, Einstellungen, Dunkelmodus, App-Symbol. |
| L-B06 | T | E | Umgang mit den 29 Übersetzungen. |
| L-B07 | M | S | Welche bestehenden Tests überleben, Testlauf auf macOS. |

### C. Anforderungen

| ID | Prio | Art | Lücke |
|---|---|---|---|
| L-C01 | H | E | 19 Anforderungen sind nur Vorschläge: FA-03, FA-13 bis FA-16, FA-18, FA-20, FA-22, FA-24 bis FA-27, FA-31, FA-40, FA-41, QA-03 (Dauer), QA-07 bis QA-09. |
| L-C02 | H | S | Messbare Werte fehlen: unterstützte macOS-Versionen, Mindestspeicher, Dauer der Einrichtung, Startzeit. |
| L-C03 | H | S | Fehlerkatalog mit Meldungstexten, Wiederaufnahme abgebrochener Downloads, erneutes «Einrichten», Reparaturfunktion. |
| L-C04 | H | S | Update-Regeln für Builds: geprüfte Kombination festhalten, Rückfall auf alte Version, Verträglichkeit einer bestehenden Umgebung mit neuem Wine. |
| L-C05 | M | E | Eine Umgebung für alle Spiele oder eine pro Spiel (ADR-8 ist Vorschlag). |
| L-C06 | M | S | Datenmodell: Schlüssel in `config.ini`, Zustandsdatei der Umgebung, Versionierung. |
| L-C07 | M | S | Protokoll: Format, Grösse, persönliche Daten in Pfaden, Export für Fehlermeldungen. |
| L-C08 | H | S | Oberfläche: kein Entwurf des Bereichs «Windows-Umgebung», keine Texte, kein Ablauf für den ersten Start, kein Verhalten beim Schliessen während der Einrichtung. |
| L-C09 | M | S | Ablaufbeschreibungen für alle elf Anwendungsfälle. Bisher gibt es vier grobe Abläufe. |
| L-C10 | M | E | Spiele nach Elden Ring, Reihenfolge, Bedarf an Spielprofilen. |
| L-C11 | T | S | Barrierefreiheit. |
| L-C12 | M | E | Selbstaktualisierung und Deinstallation von Torkel. |

### D. Recht und Lizenzen

| ID | Prio | Art | Lücke |
|---|---|---|---|
| L-D01 | K | R, E | Game Porting Toolkit: Die Lizenz nennt als Zweck Entwickeln, Testen und Evaluieren. Ob Spielen durch Endnutzer gedeckt ist, ist ungeklärt. Andere Projekte (Wyn, Hrava, Decanter) lassen D3DMetal vom Nutzer selbst bereitstellen. Diese Variante ist nicht bewertet. |
| L-D02 | H | R | Nutzungsbedingungen von Steam: Windows-Steam unter Wine, automatisches Laden des Installers, Name «Steam» in der App. |
| L-D03 | H | R | Nutzungsbedingungen von Elden Ring und Easy Anti-Cheat zum Start ohne Easy Anti-Cheat. |
| L-D04 | M | R | Lizenzen der gebündelten Teile im App-Paket (Python, PySide6 unter LGPL), Lizenz von DXMT. |
| L-D05 | M | R | Namensprüfung «Torkel»: Marken, GitHub, Homebrew (O17). |
| L-D06 | M | E | Apple-Developer-Konto: Kosten und Anmeldung. Ein anderes Projekt nennt 99 Dollar pro Jahr (O6). |
| L-D07 | T | S | Haftungsausschluss in App und Anleitung. |

### E. Sicherheit

| ID | Prio | Art | Lücke |
|---|---|---|---|
| L-E01 | H | S | Bedrohungsmodell fehlt: manipuliertes Release, Lieferkette über Konten einzelner Maintainer. |
| L-E02 | H | R | Unbekannt, ob die Quellen Checksummen oder Signaturen liefern. |
| L-E03 | M | S | Entpacken: ProtonUp-Qt nutzt einen Filter (`TAR_EXTRACT_FILTER`). Wirkung auf macOS und für Zip-Archive ist ungeprüft. |
| L-E04 | M | S | Prüfung des Steam-Installers vor dem Ausführen. |
| L-E05 | M | S | Das GitHub-Token liegt bei ProtonUp-Qt im Klartext in `config.ini` (geprüft in `util.py`). Für macOS ist der Schlüsselbund zu bewerten. |
| L-E06 | M | S | Leitplanken für Agents am Mac: natives Steam nie anfassen, keine Zugangsdaten, freigegebene Ordner. |

### F. Produkt und Markt

| ID | Prio | Art | Lücke |
|---|---|---|---|
| L-F01 | K | R | Wettbewerb nur namentlich erfasst: MacNCheese, Wyn, Mist, Whisky-Fork, Vinter, Distiller, Decanter, Sikarugir, Heroic, Mythic, CrossOver. Funktionen, Reife und Lizenzen sind nicht verglichen. |
| L-F02 | K | E | Alleinstellungsmerkmal von Torkel ist nicht definiert. |
| L-F03 | H | E | Messbare Ziele der Vision fehlen. |
| L-F04 | H | E | Zielgruppe: wer genau, mit welchem Vorwissen. |
| L-F05 | K | R, E | Lebensdauer von v1: Rosetta 2 endet weitgehend mit macOS 28 (2027). Ob und wann ARM64-Wine mit D3DMetal nutzbar ist, ist nicht analysiert. Ein Fahrplan für v2 fehlt. |
| L-F06 | M | E | Verbreitung: GitHub Releases, Homebrew, Website. |
| L-F07 | M | E | Gemeinschaft: Beitragsregeln, Verhaltenskodex, Meldeweg für Sicherheitslücken, Support. |

### G. Projektmanagement

| ID | Prio | Art | Lücke |
|---|---|---|---|
| L-G01 | K | S, E | Freigabe- und Abbruchkriterien für M1. Was gilt als bestandener Machbarkeitsnachweis, was geschieht bei Misserfolg. |
| L-G02 | H | E | Termine, verfügbare Zeit, Aufwandschätzung, Budget (O15). |
| L-G03 | H | E | Team: wer gehört ausser Max dazu. Rollen sind Vorschläge. |
| L-G04 | H | E | Repo-Ort, Zweigmodell, Regeln für Commits und Reviews, Versionierung, Änderungsprotokoll (O16). |
| L-G05 | M | S | Definition von «fertig» je Feature und je Inkrement. |
| L-G06 | M | S | Risikoregister: Einstufungen unbestätigt, Risikoeigner und Überwachung fehlen. |
| L-G07 | M | S | Abgleich zwischen den Projektdokumenten und den Specs im Repo: wer pflegt was, wann. |
| L-G08 | M | E | Berichtsrhythmus und Prüfaufwand für Max an jedem Schritt. |

### H. Systems Engineering

| ID | Prio | Art | Lücke |
|---|---|---|---|
| L-H01 | H | R | Schnittstellen der Quellen: Dateinamen, Archivformate, Abfragen (O9). |
| L-H02 | H | S | Zustandsmodell der Umgebung: Zustände, Übergänge, Sperre gegen doppeltes Starten, Wiederanlauf nach Absturz. |
| L-H03 | H | S | Vollständige Liste der Wine-Einstellungen, die Torkel setzt. |
| L-H04 | M | S | Erweiterung der Plugin-Schnittstelle im Detail, Verträglichkeitsregeln zwischen Builds. |
| L-H05 | H | S | Teststrategie für alles, was Wine braucht. Umsetzung des Isolationstests bei grossem Steam-Ordner. |
| L-H06 | H | R, E | Paketierung: Werkzeug, Grösse, Signierung und Notarisierung eines Python-Pakets (O8). |
| L-H07 | M | S | Abhängigkeit von GitHub: Abfragelimit ohne Anmeldung, Verhalten bei Ausfall. |
| L-H08 | M | S | Diagnosepaket für Fehlermeldungen. |
| L-H09 | M | E | Datenordner endgültig festlegen. |

### I. Spec Kit und Arbeitsweise

| ID | Prio | Art | Lücke |
|---|---|---|---|
| L-I01 | H | Mac | Installierte Spec-Kit-Version, Integration, Erweiterungen (O19). |
| L-I02 | H | E | Sprache der Repo-Dokumente (O18). |
| L-I03 | M | E | Reihenfolge der Inkremente, Platz von DXMT (O20). |
| L-I04 | M | S | Verfassung nicht verabschiedet. Features 003 bis 006 nur als Umriss. Kein Plan, keine Aufgaben, keine Prüflisten. |
| L-I05 | M | E | Git-Erweiterung von Spec Kit (Zweig je Feature) nutzen oder nicht. |
| L-I06 | M | S | Wie Agents die Spec-Kit-Schritte ausführen und an welchen Stellen Max prüft. |

## 3. Aussagen aus zweiter Hand oder aus dem Gedächtnis

Diese Aussagen stehen in unseren Dokumenten, sind aber nicht an der Quelle oder am Gerät geprüft:

1. Elden Ring braucht D3DMetal und ESync: eine Wiki-Seite, bezogen auf CrossOver.
2. Elden Ring nutzt DirectX 12: nicht an einer Primärquelle geprüft.
3. Pfade des nativen Steam und Adresse des Steam-Installers: aus dem Gedächtnis.
4. Release-Dateien der Quellen: nie gesehen, nur Versions-Tags.
5. `Gcenx/winecx`: nicht erreichbar gewesen.
6. D3DMetal 4.0: nur die Lizenzdatei gelesen.
7. HERMES: vereinfacht angewendet, Ergebnisse nicht eins zu eins nach Referenzhandbuch.
8. Wettbewerber: nur Suchtreffer gelesen, keine App ausprobiert.

## 4. Reihenfolge nach Pareto [V]

1. **Am Mac, vor allem anderen:** L-A01, L-B01, L-I01, dann der Machbarkeitsnachweis mit L-A02 bis L-A05, L-A10, L-A11, L-A13.
2. **Recherche ohne Mac:** L-A03, L-A04, L-D01 bis L-D03, L-F01, L-F05, L-H01, L-E02.
3. **Entscheide von Max:** L-G01, L-F02, L-C01, L-I02, L-I03, L-G02 bis L-G04.
4. **Spezifikation:** der Rest, je Feature zum Zeitpunkt seiner Ausarbeitung.

## 5. Stand nach Recherche und Entscheiden vom 25.12.2026, zweite Runde

Einzelheiten zur Recherche: `08-rechercheergebnisse.md`.

**Geschlossen**
- L-A04, L-D01: D3DMetal kommt aus Apples Datei, die der Nutzer auswählt (D-23). Als Hinweis für die Anleitung bleibt: Apples Lizenz nennt als Zweck Entwickeln, Testen und Evaluieren.
- L-F01: Vergleichbare Apps sind gelesen und beschrieben.
- L-F02: Torkel ist das fehlende Gegenstück zu ProtonUp-Qt (D-21, D-25).
- L-C10, teilweise: Elden Ring ist erstes Testspiel, kein Muss (D-21).

**Teilweise geschlossen**
- L-A03: Das normale Wine genügt nicht. Es braucht eine fertige Variante auf Basis von CrossOver (D-22). Welche, entscheidet die Prüfung am Mac (O22).
- L-A02: Steam in Wine ist heikel, das ist belegt. Eine Laufzeit mit Steam-Korrekturen senkt das Risiko. Beweis am Mac steht aus.
- L-A12: Vor Steam ist ein Zusatzpaket (Wine Mono) nötig. Rest offen.
- L-D04: Lizenzen der Bausteine sind bekannt. Lizenzen im App-Paket offen.
- L-D06: Kosten laut zwei Projekten 99 Dollar pro Jahr. Entscheid offen.
- L-F05: Stand des Nachfolgers ohne Rosetta ist bekannt. Fahrplan für v2 offen.
- L-G01: Vorschlag für die Freigaberegel liegt Max vor (O21).
- L-I03: DXMT steckt in der Laufzeit. Reihenfolge der Inkremente offen.

**Weiter offen trotz Recherche**
- L-A05: Die Wiki-Seite nennt keine Methode für den Offline-Start.
- L-A10, L-A16: Die Steam-Seite liess sich wegen der Altersabfrage nicht auslesen.

**Noch nicht besprochen**
Themen 3 bis 7 der Durchsicht: Freigaberegel, Organisation (Zeit, Team, Repo, Sprache), Veröffentlichung, Produktdetails und Bestätigung der Vorschläge, Erfolgsmessung.
