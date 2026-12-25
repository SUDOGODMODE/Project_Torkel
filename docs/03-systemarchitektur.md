# Torkel: Systemarchitektur

Version 0.3, Stand 25.12.2026. Systems Engineering nach arc42, gekürzt. Kennzeichnung: **[E]** entschieden von Max, **[V]** Vorschlag von Claude, **[P]** zu prüfen. Alle Namen neuer Module und Ordner sind Vorschläge.

**Hinweis vom 25.12.2026:** Dieses Dokument geht noch vom Python-Fork aus (D-02). Die Technik ist offen (O24, siehe `09-technik-evaluation.md`). Nach dem Entscheid wird es angepasst. Bis dahin gelten die Bausteine B1 bis B10 und die Herkunftsangaben nur für Weg A.

## 1. Aufgabe und Qualitätsziele

Torkel ist das Gegenstück zu ProtonUp-Qt für den Mac. Es verwaltet die Laufzeit (eine fertig gebaute Wine-Variante auf Basis von CrossOver) und D3DMetal, richtet eine Windows-Umgebung mit Windows-Steam ein und startet Steam per Knopf. Anforderungen: `02-loesungsanforderungen.md`.

Qualitätsziele in dieser Reihenfolge:
1. **Isolation:** Das native Steam bleibt unberührt (QA-01).
2. **Einfachheit:** Ein Auswahlfeld, wenige Knöpfe, kein Terminal (Z-4).
3. **Erweiterbarkeit:** Neue Builds, Architekturen und Launcher als Plugin oder Listeneintrag (QA-06, FA-03).
4. **Nachvollziehbarkeit:** Jede Aktion ist protokolliert (FA-40).

## 2. Randbedingungen

Siehe RB-01 bis RB-12. Für die Architektur prägend: Fork von ProtonUp-Qt (RB-02), GPL-3.0 (RB-03), kein eigenes Hosting von D3DMetal (RB-04), x86_64 mit Rosetta 2 in v1 (RB-06), keine virtuelle Maschine (RB-11).

## 3. Kontextabgrenzung

| Nachbar | Schnittstelle | Richtung | Zweck |
|---|---|---|---|
| Nutzer | Oberfläche (Qt) | beidseitig | Bedienung |
| GitHub | HTTPS, Release-API und Archive | lesend | Versionen und Downloads der Laufzeit |
| Apples Datei | vom Nutzer ausgewählte Datei des Game Porting Toolkit | lesend | Quelle für D3DMetal |
| Valve | HTTPS | lesend | Windows-Installer von Steam |
| macOS | Dateisystem, Prozesse | beidseitig | Datenordner, Start von Wine |
| Rosetta 2 | von macOS bereitgestellt | nutzend | Ausführen der x86_64-Builds |
| Windows-Steam | Prozess in der Windows-Umgebung | startend, beendend | Spielen |
| Natives Steam | keine | keine | Tabu |

## 4. Lösungsstrategie

- **Fork statt Neubau:** Plugin-System, Download-Logik und Oberfläche von ProtonUp-Qt bleiben. Linux-Teile fallen weg.
- **Neue Schicht «Umgebung»:** Sie legt die Windows-Umgebung an, installiert Steam und steuert Prozesse. Diese Schicht gibt es in ProtonUp-Qt nicht.
- **Ein Datenordner:** Alles, was Torkel schreibt, liegt in einem eigenen Ordner. So ist die Isolation prüfbar.
- **Wine als Unterprozess:** Torkel startet Wine mit eigener Windows-Umgebung und eigenen Einstellungen. Es verändert keine systemweiten Einstellungen.

## 5. Bausteinsicht

| Baustein | Herkunft | Aufgabe |
|---|---|---|
| B1 Oberfläche | bestehend, angepasst (`pupgui2.py`, Dialoge, `resources/ui/`) | Hauptfenster, Installationsdialog, neuer Bereich «Windows-Umgebung» |
| B2 Plugin-Lader | bestehend (`ctloader.py`) | Lädt alle Build-Plugins |
| B3 Build-Plugins | neu, nach bestehendem Muster (`resources/ctmods/`) | Plugin für die Laufzeit, Einbau von D3DMetal aus Apples Datei |
| B4 Download und Prüfung | bestehend (`networkutil.py`, Teile von `util.py`) | Release-Liste, Download, Checksumme, Entpacken |
| B5 Ziele und Pfade | bestehend, angepasst (`constants.py`, `datastructures.py`) | Liste der Einträge im Auswahlfeld, macOS-Pfade |
| B6 Umgebungsverwaltung | neu | Windows-Umgebung anlegen, Renderer und ESync setzen, entfernen |
| B7 Steam-Einrichtung | neu | Steam-Installer laden und in der Umgebung ausführen |
| B8 Prozesssteuerung | neu | Wine-Prozesse starten, beenden, Zustand melden |
| B9 Voraussetzungsprüfung | neu | Apple Silicon, macOS-Version, Rosetta 2, Speicher |
| B10 Konfiguration und Protokoll | bestehend (`config.ini` über ConfigParser), Protokoll neu | Einstellungen, Protokolldateien |

Entfallende Teile [V]: `dbusutil.py`, `steamutil.py`, `lutrisutil.py`, `heroicutil.py`, `epicutil.py`, `gamepadinputworker.py`, die Spielelisten-Dialoge, alle 24 Linux-Plugins, die Abhängigkeiten `pyxdg`, `vdf`, `steam`, `inputs`.

Bestehende Schnittstelle eines Plugins, geprüft in `ctloader.py` und `ctmod_z0dxvk.py`: `CT_NAME`, `CT_LAUNCHERS`, `CT_DESCRIPTION`, Klasse `CtInstaller` mit `fetch_releases`, `get_tool`, `get_info_url`, `is_system_compatible`. Neu dazu [V]: Art des Builds und Architektur.

## 6. Laufzeitsicht

**L1 Build installieren**
1. Nutzer wählt «Version hinzufügen», dann Tool und Version.
2. Für D3DMetal wählt der Nutzer Apples Datei aus. B1 zeigt den Lizenzhinweis und wartet auf Bestätigung.
3. B3 holt über B4 die Release-Daten, lädt das Archiv, prüft es und entpackt es in den Build-Ordner.
4. B1 zeigt das Build in der Liste. B10 protokolliert.

**L2 Windows-Umgebung einrichten**
1. Nutzer wählt «Einrichten».
2. B9 prüft die Voraussetzungen. Bei einem Fehler endet der Ablauf mit Meldung.
3. Fehlt die Laufzeit, läuft L1 dafür. Fehlt Apples Datei, richtet Torkel ohne D3DMetal ein und sagt, was dann nicht läuft [V].
4. B6 legt die Windows-Umgebung an und setzt MSync oder ESync sowie den Grafik-Übersetzer.
5. B7 lädt den Steam-Installer und führt ihn in der Umgebung aus.
6. B1 zeigt den Zustand «Bereit». Scheitert ein Schritt, räumt B6 auf und B1 zeigt «Fehler».

**L3 Steam starten und beenden**
1. Nutzer wählt «Steam starten». B8 startet Windows-Steam mit der Umgebung.
2. Der Nutzer meldet sich in Steam an. Torkel sieht die Zugangsdaten nicht.
3. «Steam beenden» lässt B8 alle Prozesse der Umgebung sauber beenden.

**L4 Umgebung entfernen**
1. Nutzer wählt «Umgebung entfernen» und bestätigt.
2. B8 beendet laufende Prozesse. B6 löscht den Ordner der Umgebung. Builds bleiben.

Die genauen Wine-Aufrufe und Einstellungen liefert der Machbarkeitsnachweis (O11) [P].

## 7. Verteilungssicht

- **App:** `Torkel.app`. Paketierung offen (O8).
- **Datenordner [V]:** `~/Library/Application Support/Torkel/` mit
  - `builds/runtime/`, `builds/d3dmetal/`
  - `environments/steam/` (die Windows-Umgebung)
  - `cache/`, `logs/`, `config.ini`
- **Tabu [E]:** App und Datenordner des nativen Steam. Genaue Pfade: O3.
- **Extern:** GitHub und Valve über HTTPS.

## 8. Querschnittliche Konzepte

- **Fehlerbehandlung:** Jeder Schritt meldet Erfolg oder Fehler. Fehlerfälle: kein Netz, Abfragelimit, abgebrochener Download, zu wenig Speicher, Rosetta 2 fehlt, Umgebung lässt sich nicht anlegen, Steam-Installer scheitert, Steam startet nicht. Teilzustände werden entfernt.
- **Protokoll:** Eine Datei pro Aktion in `logs/`, in der App anzeigbar.
- **Sicherheit und Datenschutz:** Keine Zugangsdaten in Torkel. Downloads nur über HTTPS von den in den Plugins festgelegten Quellen. Keine Administratorrechte. Keine Telemetrie.
- **Lizenzen:** Torkel unter GPL-3.0. D3DMetal wird nur von der Quelle geladen, mit Apples Lizenzhinweis.
- **Gatekeeper:** Prüfen, ob geladene Builds ein Quarantäne-Attribut erhalten [P]. Die App wird signiert und notarisiert (O6).
- **Nebenläufigkeit:** Downloads laufen wie bisher in eigenen Threads (`InstallWineThread`), die Oberfläche bleibt bedienbar.
- **Sprachen:** Bestehendes Übersetzungssystem mit 29 Sprachdateien in `i18n/`. Neue Texte auf Deutsch und Englisch.
- **Updates der Builds:** Release-Liste über die GitHub-API (`fetch_project_releases`). Der Dialog für ein GitHub-Token bleibt, gegen Abfragelimits.

## 9. Architekturentscheide

| ID | Entscheid | Begründung | Status |
|---|---|---|---|
| ADR-1 | Fork von ProtonUp-Qt | Plugin-System, Download und Oberfläche sind vorhanden | [E] |
| ADR-2 | Wine direkt auf macOS, keine virtuelle Maschine | Vorgabe von Max | [E] |
| ADR-3 | Eigene Windows-Umgebung, kein Sikarugir in v1 | Alles in einer App, Isolation prüfbar | [E] |
| ADR-4 | Start über einen Knopf in der App | Vorgabe von Max | [E] |
| ADR-5 | x86_64-Builds in v1, Architektur als Merkmal jedes Builds | Läuft heute, ARM64 später als Plugin | [E] |
| ADR-6 | D3DMetal als Standard, wenn Apples Datei eingebunden ist, sonst DXMT | DirectX 12 braucht D3DMetal, DXMT deckt DirectX 10/11 ab | [V] |
| ADR-7 | Ein Datenordner unter `Application Support` | Üblicher Ort für App-Daten, Isolation prüfbar | [V] |
| ADR-8 | Eine gemeinsame Windows-Umgebung für Steam und alle Steam-Spiele | Steam installiert Spiele in seine eigene Umgebung | [V] |
| ADR-9 | Paketierung | offen | O8 |
| ADR-10 | Fertige Laufzeit auf Basis von CrossOver statt eigenem Wine-Bau | D3DMetal braucht diese Variante, der Eigenbau ist sehr aufwendig | [E] |
| ADR-11 | D3DMetal nur aus Apples Datei, die der Nutzer auswählt | Apples Lizenz | [E] |

## 10. Qualitätsszenarien

- Ein Nutzer richtet Steam ein, ohne ein Terminal zu öffnen (ausser für Rosetta 2).
- Nach Einrichtung und Entfernen der Umgebung ist der Dateibestand des nativen Steam unverändert.
- Ein neues ARM64-Wine-Build wird als zusätzliches Plugin ergänzt, ohne bestehende Bausteine zu ändern.
- Fällt das Netz während eines Downloads aus, bleibt kein halb installiertes Build zurück.

## 11. Risiken

Siehe Risikoregister in `01-projektmanagement.md`. Für die Architektur am wichtigsten: R-01 (Steam unter Wine), R-03 (Rosetta-Ende), R-06 (Quellen ändern sich).

## 12. Geprüfte Fakten und Quellen

**ProtonUp-Qt** (Repo geklont, Commit c24d7d4 vom 10.12.2026)
- v2.16.0, Python ≥ 3.10, PySide6, GPL-3.0-only, in `pyproject.toml` als reines Linux-Projekt deklariert.
- Kern rund 5'500 Zeilen in `pupgui2/`. 24 Plugins.
- Hauptfenster: Auswahlfeld «Install for:», Liste «Installed compatibility tools:», Knöpfe «Add version», «Remove selected», «Show info», «Show game list», «Get tools from Flathub», «About», «Close».
- Das Auswahlfeld füllt sich aus `POSSIBLE_INSTALL_LOCATIONS` in `constants.py`.
- Quelle: https://github.com/DavidoTek/ProtonUp-Qt

**Quellen der Builds**, Tags geprüft am 25.12.2026
- Korrektur vom 25.12.2026: Das normale Wine aus `Gcenx/macOS_Wine_builds` kann D3DMetal nicht nutzen. Torkel übernimmt eine fertig gebaute Laufzeit auf Basis von CrossOver. Kandidaten: Laufzeit von Whisky (Version 4.8.11) oder eine Engine von Sikarugir. Festlegung am Mac (O22).
- D3DMetal: aus Apples Datei, die der Nutzer auswählt. Kein Download durch Torkel.
- DXMT 0.80 ist in der Laufzeit von Whisky enthalten.
- Einzelheiten: `08-rechercheergebnisse.md`. Dateinamen und Formate: O9.

**Elden Ring auf dem Mac**
- Läuft über Wine auf Apple Silicon, D3DMetal und ESync müssen aktiv sein. Nur offline, weil Easy Anti-Cheat nicht funktioniert.
- Quelle: https://www.applegamingwiki.com/wiki/Elden_Ring

**Apple-Lizenz für Game Porting Toolkit** (License.pdf zu D3DMetal 4.0, datiert 17.08.2023)
- Nutzung zum Entwickeln, Testen oder Evaluieren von Spielen auf Apple-Geräten.
- Verteilung nur nicht-kommerziell. `D3DMetal.framework` darf als Ganzes separat verteilt werden.
- Keine Rechtsberatung. Vor dem Release prüfen lassen.

**Rosetta 2**
- Laut Apple bis macOS 27 verfügbar, ab macOS 28 (2027) nur noch eingeschränkt für ältere Spiele.
- Quelle: https://www.macrumors.com/2025/06/10/apple-to-phase-out-rosetta-2/
- CrossOver baut auf ARM64-Wine mit FEX um: https://www.codeweavers.com/blog/mjohnson/2026/7/31/crossover-preview-the-right-to-bear-arm64-on-mac

**Proton auf macOS**
- Läuft nicht nativ. Anfrage bei Valve seit 2018 offen: https://github.com/ValveSoftware/Proton/issues/1344

**Sikarugir** (Repo geklont, Commit bfbd019 vom 21.12.2026), nicht Teil von v1
- Verlangt macOS 14.6 oder neuer und Rosetta 2. Renderer: DXMT (Standard), D3DMetal, DXVK, D9VK. `Creator.app` und `Sikarugir Launcher` sind proprietär.
- Quelle: https://github.com/Sikarugir-App/Sikarugir
