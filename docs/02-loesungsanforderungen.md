# Torkel: Lösungsanforderungen

Version 0.3, Stand 25.12.2026. Requirements Engineering nach IREB. Kennzeichnung: **[E]** entschieden von Max, **[V]** Vorschlag von Claude, **[P]** zu prüfen. Priorität: **M** Muss, **S** Soll, **K** Kann.

## 1. Ziele

| ID | Ziel | Status |
|---|---|---|
| Z-1 | Ein Gegenstück zu ProtonUp-Qt für den Mac: Bausteine laden, aktuell halten, Versionen wechseln und für den gewählten Launcher bereitstellen, damit Windows-Steam-Spiele auf dem Mac laufen. | [E] |
| Z-2 | Mindestens ein Windows-Steam-Spiel läuft. Elden Ring ist das erste Testspiel, aber kein Muss. | [E] |
| Z-3 | Das native Steam unter macOS bleibt unbeeinträchtigt. | [E] |
| Z-4 | Bedienung so einfach wie ProtonUp-Qt: ein Auswahlfeld, wenige Knöpfe. | [E] |
| Z-5 | Die App ist öffentlich als Open Source nutzbar. | [E] |
| Z-6 | Die App übersteht das Ende von Rosetta 2 ohne Neubau. | [E] |

## 2. Stakeholder

| Stakeholder | Interesse |
|---|---|
| Max (Auftraggeber, Anwender) | Elden Ring und weitere Steam-Spiele auf dem Mac, einfache Bedienung |
| Spätere Open-Source-Nutzer | Funktionierende, signierte App mit Anleitung |
| ProtonUp-Qt (DavidoTek) | Einhaltung der GPL-3.0 |
| Quellen der Builds (Gcenx, 3Shain) | Korrekte Nennung, keine Umverteilung entgegen ihren Lizenzen |
| Apple | Lizenz des Game Porting Toolkit, Gatekeeper-Regeln |
| Valve | Unveränderter Steam-Client, Anmeldung nur durch den Nutzer |
| Hersteller von Elden Ring | Easy Anti-Cheat wird nicht umgangen, um online zu spielen |

## 3. Systemkontext

Torkel steht zwischen dem Nutzer und diesen Nachbarn:

- **GitHub:** liefert Release-Listen und Archive der Laufzeit.
- **Apples Datei:** Der Nutzer lädt das Game Porting Toolkit selbst bei Apple und wählt es in Torkel aus.
- **Valve:** liefert den Windows-Installer von Steam.
- **macOS:** Dateisystem, Rosetta 2, Gatekeeper, Controller-Anbindung.
- **Laufzeit und D3DMetal:** von Torkel verwaltete Bausteine. Die Laufzeit ist eine fertig gebaute Wine-Variante auf Basis von CrossOver und enthält DXMT.
- **Windows-Steam:** läuft in der Windows-Umgebung, die Torkel anlegt.
- **Natives Steam:** Tabu. Torkel schreibt dort nie.

Ausserhalb des Systems: Steam-Anmeldung, Kauf und Installation von Spielen, Spielserver, Easy Anti-Cheat.

## 4. Anwendungsfälle

| ID | Anwendungsfall | Akteur |
|---|---|---|
| UC-1 | Voraussetzungen prüfen | Nutzer |
| UC-2 | Build installieren | Nutzer |
| UC-3 | Build aktualisieren | Nutzer |
| UC-4 | Build entfernen | Nutzer |
| UC-5 | Windows-Umgebung einrichten, inklusive Windows-Steam | Nutzer |
| UC-6 | Steam starten | Nutzer |
| UC-7 | Steam beenden | Nutzer |
| UC-8 | Renderer wählen | Nutzer |
| UC-9 | Windows-Umgebung entfernen | Nutzer |
| UC-10 | Protokoll ansehen | Nutzer |
| UC-11 | Elden Ring offline spielen | Nutzer |

## 5. Funktionale Anforderungen

### 5.1 Launcher-Auswahl

| ID | Anforderung | Prio | Status | Test |
|---|---|---|---|---|
| FA-01 | Torkel muss dem Nutzer ein Auswahlfeld «Installieren für» bieten, wie in ProtonUp-Qt. | M | [E] | TF-01 |
| FA-02 | Das Auswahlfeld muss in v1 den Eintrag «Windows-Steam» enthalten. | M | [E] | TF-01 |
| FA-03 | Weitere Einträge müssen sich ergänzen lassen, ohne die Oberfläche umzubauen. | S | [V] | TF-02 |

### 5.2 Build-Verwaltung

| ID | Anforderung | Prio | Status | Test |
|---|---|---|---|---|
| FA-10 | Torkel muss die verfügbaren Versionen der Laufzeit auflisten. | M | [E] | TF-03 |
| FA-11 | Torkel muss dem Nutzer die Möglichkeit bieten, eine gewählte Version zu installieren. | M | [E] | TF-03 |
| FA-12 | Torkel muss anzeigen, wenn eine neuere Version verfügbar ist, und sie installieren können. | M | [E] | TF-04 |
| FA-13 | Torkel muss dem Nutzer die Möglichkeit bieten, ein installiertes Build zu entfernen. | M | [V] | TF-05 |
| FA-14 | Torkel muss das Entfernen eines Builds verweigern, das die Umgebung gerade nutzt, und den Grund nennen. | S | [V] | TF-05 |
| FA-15 | Torkel muss dem Nutzer die Möglichkeit bieten, Apples Datei des Game Porting Toolkit auszuwählen, und D3DMetal daraus in die Laufzeit einbauen. Torkel lädt D3DMetal nie selbst und zeigt vor dem Einbau Apples Lizenzhinweis. | M | [E] | TF-06 |
| FA-16 | Torkel muss die Checksumme eines Downloads prüfen, wenn die Quelle eine liefert. | S | [V] | TF-07 |
| FA-17 | Torkel muss zu jedem Build Art (Laufzeit, D3DMetal) und Architektur (x86_64, arm64) führen. v1 liefert nur x86_64. | M | [E] | TF-08 |
| FA-18 | Torkel sollte zu jeder Version die Release-Seite der Quelle öffnen können. | K | [V] | TF-03 |

### 5.3 Windows-Umgebung

| ID | Anforderung | Prio | Status | Test |
|---|---|---|---|---|
| FA-20 | Torkel muss vor der Einrichtung prüfen: Apple Silicon, macOS-Version, Rosetta 2, freier Speicher. | M | [V] | TF-09 |
| FA-21 | Torkel muss eine eigene Windows-Umgebung im Torkel-Datenordner anlegen. | M | [E] | TF-10 |
| FA-22 | Torkel muss in der Umgebung MSync oder ESync einschalten und D3DMetal, wenn Apples Datei eingebunden ist. Genaue Einstellungen: O11. | M | [V], [P] | TF-10 |
| FA-23 | Torkel muss den Steam-Installer von Valve laden und Windows-Steam in der Umgebung installieren. | M | [E] | TF-10 |
| FA-24 | Torkel muss die Einrichtung ohne Terminal durchführen. Ausnahme: Installation von Rosetta 2. | M | [V] | TF-10 |
| FA-25 | Torkel sollte dem Nutzer die Wahl des Renderers bieten: D3DMetal oder DXMT. | S | [V] | TF-11 |
| FA-26 | Torkel muss dem Nutzer die Möglichkeit bieten, die Umgebung zu entfernen. Dabei löscht es nur Daten im Torkel-Datenordner. | S | [V] | TF-12 |
| FA-27 | Torkel muss den Zustand der Umgebung anzeigen: nicht eingerichtet, wird eingerichtet, bereit, Fehler. | S | [V] | TF-10 |

### 5.4 Start

| ID | Anforderung | Prio | Status | Test |
|---|---|---|---|---|
| FA-30 | Torkel muss Windows-Steam über einen Knopf «Steam starten» starten. | M | [E] | TF-13 |
| FA-31 | Torkel sollte Windows-Steam über einen Knopf «Steam beenden» sauber beenden. | S | [V] | TF-13 |
| FA-32 | Torkel sollte den Offline-Start von Elden Ring ermöglichen. Methode und Grad der Automatisierung: O10. | S | [E], [P] | TF-20 |

### 5.5 Protokoll und Fehler

| ID | Anforderung | Prio | Status | Test |
|---|---|---|---|---|
| FA-40 | Torkel muss jede Aktion in eine Protokolldatei schreiben und das Protokoll anzeigen können. | S | [V] | TF-14 |
| FA-41 | Torkel muss bei jedem Fehler eine verständliche Meldung zeigen und Teilzustände aufräumen. | M | [V] | TF-15 |

## 6. Qualitätsanforderungen

| ID | Anforderung | Prio | Status | Test |
|---|---|---|---|---|
| QA-01 | Isolation: Torkel schreibt nie in die App oder den Datenordner des nativen Steam. | M | [E] | TF-16 |
| QA-02 | Leistung: Das Testspiel läuft flüssig bei 1080p, Ziel 60 FPS. Mindestwert: O12. | S | [E] | TF-21 |
| QA-03 | Stabilität: Mindestens ein Spiel läuft 30 Minuten ohne Absturz. Elden Ring wird zuerst geprüft. Dauer ist Vorschlag. | M | [E], [V] | TF-20 |
| QA-04 | Controller: Das Testspiel ist vollständig mit dem Xbox-Controller spielbar. | S | [E] | TF-22 |
| QA-05 | Spielstand: Steam Cloud gleicht den Spielstand zwischen Linux und Mac ab. | S | [E] | TF-23 |
| QA-06 | Zukunftsfähigkeit: ARM64-Builds lassen sich als Plugin ergänzen, ohne die App umzubauen. | S | [E] | TF-08 |
| QA-07 | Sicherheit: Torkel verarbeitet und speichert keine Zugangsdaten, lädt nur über HTTPS von festgelegten Quellen und braucht keine Administratorrechte. | M | [V] | TF-17 |
| QA-08 | Sprache: Alle neuen Texte liegen auf Deutsch und Englisch vor. | S | [V] | TF-18 |
| QA-09 | Wartbarkeit: Plugins, Einrichtung und Isolation sind durch automatische Tests abgedeckt. | S | [V] | TF-19 |

## 7. Randbedingungen

| ID | Randbedingung | Status |
|---|---|---|
| RB-01 | Plattform: macOS auf Apple Silicon. Zielgerät: MacBook Pro M4 Pro. Mindestversion von macOS: O1. | [E], [P] |
| RB-02 | Basis: Fork von ProtonUp-Qt v2.16.0, Python ≥ 3.10, PySide6. | [E] |
| RB-03 | Lizenz: GPL-3.0, vorgegeben durch den Fork. | [E] |
| RB-04 | Game Porting Toolkit: Der Nutzer lädt Apples Datei selbst bei Apple und wählt sie in Torkel aus. Torkel lädt und verteilt D3DMetal nie. | [E] |
| RB-05 | Veröffentlichung als Open Source, für das Release signiert und notarisiert (O6). | [E], [P] |
| RB-06 | v1 nutzt x86_64-Builds mit Rosetta 2. | [E] |
| RB-07 | Shop: nur Steam. | [E] |
| RB-08 | v1 ohne Sikarugir. | [E] |
| RB-09 | Elden Ring ohne Online-Funktionen. Easy Anti-Cheat wird nicht umgangen, um online zu spielen. | [E] |
| RB-10 | Name der App: Torkel. | [E] |
| RB-11 | Keine virtuelle Maschine. Gespielt wird über Wine direkt auf macOS. | [E] |
| RB-12 | Start über einen Knopf in der App, keine eigene Spielebibliothek. | [E] |
| RB-13 | Wine wird nicht selbst gebaut. Torkel übernimmt eine fertig gebaute Variante auf Basis von CrossOver. | [E] |

## 8. Abgrenzung v1

Nicht Teil von v1: Online-Funktionen von Elden Ring, andere Shops (Epic, GOG, Battle.net), Sikarugir, Heroic, DXVK und MoltenVK, ARM64-Builds, eigene Spielebibliothek, virtuelle Maschinen.

## 9. Rückverfolgbarkeit

| Ziel | Anforderungen | Testfälle |
|---|---|---|
| Z-1 | FA-10 bis FA-27, FA-30, FA-31 | TF-03 bis TF-13 |
| Z-2 | FA-22, FA-32, QA-02 bis QA-05 | TF-20 bis TF-23 |
| Z-3 | QA-01, FA-21, FA-26 | TF-12, TF-16 |
| Z-4 | FA-01 bis FA-03, FA-24, FA-27 | TF-01, TF-02, TF-10 |
| Z-5 | RB-03 bis RB-05, FA-15, QA-07, QA-08 | TF-06, TF-17, TF-18, TF-24 |
| Z-6 | FA-17, QA-06 | TF-08 |

## 10. Glossar

- **Wine:** Übersetzt Windows-Aufrufe direkt auf macOS. Keine virtuelle Maschine, kein Windows nötig.
- **Wine-Build:** Eine fertig gebaute Wine-Version für macOS.
- **Windows-Umgebung (Wine-Prefix):** Ordner, der für Windows-Programme das Laufwerk C: darstellt.
- **Game Porting Toolkit (GPTK):** Apples Paket mit D3DMetal.
- **D3DMetal:** Übersetzt DirectX 11 und 12 auf Apples Grafikschnittstelle Metal.
- **DXMT:** Übersetzt DirectX 10 und 11 auf Metal. Open Source.
- **Renderer:** Der gewählte DirectX-Übersetzer.
- **ESync:** Wine-Einstellung, die Windows-Synchronisation schneller abbildet.
- **Rosetta 2:** Apples Übersetzer für Intel-Programme auf Apple Silicon.
- **FEX:** Freier Übersetzer für Intel-Code auf ARM, Grundlage künftiger ARM64-Wine-Builds.
- **Easy Anti-Cheat (EAC):** Schutzsoftware, die Elden Ring für Online-Funktionen verlangt.
- **Plugin (ctmod):** Modul in ProtonUp-Qt, das ein Tool herunterladen und installieren kann.
