# Torkel: Projektmanagement

Version 0.4, Stand 25.12.2026. Vorgehen: HERMES-angelehnt, schlank, klassischer Ablauf. Aktuelle Phase: **Initialisierung**.

Kennzeichnung in allen Torkel-Dokumenten: **[E]** = von Max entschieden, **[V]** = Vorschlag von Claude, noch nicht bestätigt, **[P]** = zu prüfen.

Dokumente:
- `01-projektmanagement.md` (dieses Dokument): Auftrag, Studie, Plan, Risiken, Entscheide, offene Punkte.
- `02-loesungsanforderungen.md`: Requirements Engineering nach IREB.
- `03-systemarchitektur.md`: Systems Engineering nach arc42.
- `04-testkonzept.md`: Teststufen, Testfälle, Abnahme.
- `05-speckit-und-umsetzungsplan.md`: Analyse von Spec Kit, Zusammenspiel mit HERMES, Pareto-Analyse, Inkremente, Schritte am Mac.
- `06-specs-entwurf.md`: Entwürfe für Verfassung und Spezifikationen im Aufbau von Spec Kit.
- `07-lueckenanalyse.md`: 79 Lücken in neun Bereichen mit Priorität und Art, dazu ungeprüfte Aussagen.
- `08-rechercheergebnisse.md`: Was die Recherche in den Quelltexten ergeben hat, verständlich erklärt, mit Quellen.
- `09-technik-evaluation.md`: Bewertung der vier Wege (A Python-Fork, B Rust-Kern mit Swift-Fenster, C Swift auf WhiskyKit, D alles in Rust) nach acht Kriterien, Version 0.3, ohne Tabellen. Entscheid von Max steht aus (O24).
- `nutzwert.py`: Rechenskript zur Evaluation in `09`. Mit `python3 nutzwert.py` nachrechenbar.
- `handoff-torkel.md`: Übergabe für die Arbeit am Mac. Stand, Regeln, Entscheide, Daten und nächste Schritte in einer Datei.

## 1. Projektinitialisierungsauftrag

- **Auftraggeber:** Max Rufener.
- **Auftrag [E]:** Eine Mac-App namens **Torkel** bauen, die für macOS das leistet, was ProtonUp-Qt unter Linux leistet, und darüber hinaus Windows-Steam einrichtet und startet. Hauptziel ist das Gegenstück zu ProtonUp-Qt. Erstes Testspiel: Elden Ring, kein Muss.
- **Auslöser:** Max will Steam-Spiele auf dem MacBook Pro M4 Pro spielen, so wie mit Proton unter Linux.
- **Vorgaben [E]:** Sauberes Projektmanagement, Requirements Engineering und Systems Engineering. Keine Annahmen, offene Punkte werden als Auswahlfragen geklärt.
- **Vision [E]:** Das Spielen auf dem Mac spürbar einfacher machen, als sauberes Produkt, und zeigen, was ein kleines Team mit KI schaffen kann.
- **Arbeitsweise [E]:** Spec Kit einbeziehen. Pareto-Prinzip anwenden: zuerst die wenigen Teile mit dem grössten Nutzen, sauber und genau.

## 2. Studie

### 2.1 Situationsanalyse (geprüft)

- Proton läuft nicht nativ auf macOS. Steam für macOS hat kein Proton.
- ProtonUp-Qt (v2.16.0, Python, PySide6, GPL-3.0-only) ist rein für Linux gebaut. Plugin-System, Download-Logik und Oberfläche sind wiederverwendbar.
- Windows-Spiele laufen auf Apple Silicon über Wine mit den Übersetzern D3DMetal (Game Porting Toolkit, DirectX 11/12) und DXMT (DirectX 10/11). D3DMetal braucht eine Wine-Variante auf Basis von CrossOver, das normale Wine reicht nicht.
- Der Steam-Client läuft in Wine nicht von selbst zuverlässig. Andere Apps brauchten dafür eigene Korrekturen.
- Elden Ring läuft über Wine nur offline, weil Easy Anti-Cheat dort nicht funktioniert. Es braucht D3DMetal und ESync.
- Heutige Wine-Builds brauchen Rosetta 2. Apple schränkt Rosetta 2 ab macOS 28 (2027) stark ein.
- Details und Quellen: `08-rechercheergebnisse.md` und `03-systemarchitektur.md`, Abschnitt 12.

### 2.2 Lösungsvarianten

| Variante | Beschreibung | Bewertung | Entscheid |
|---|---|---|---|
| V1 | Eigene App: Fork von ProtonUp-Qt, eigene Windows-Umgebung mit Wine | Erfüllt den Auftrag. Aufwand am höchsten. Offline-Grenze bei Elden Ring. | **Gewählt [E]** |
| V2 | SteamOS in einer virtuellen Maschine (FX Steam Launcher) | Echtes Proton, aber Spielen in einer VM. | **Ausgeschlossen [E]:** Max will nicht in einer VM spielen. |
| V3 | Bestehende Wine-Apps nutzen (z. B. MacNCheese, Wyn, Mist, Sikarugir) | Kein Eigenbau nötig. Funktionsumfang und Stand ungeprüft. | Nicht gewählt [E]. Als Referenz nutzbar [V]. |
| V4 | CrossOver (kommerziell) | Fertiges Produkt, kostenpflichtig. | Nicht gewählt [E]. |

### 2.3 Entscheid

Max hat am 25.12.2026 V1 gewählt. Torkel arbeitet mit Wine. Wine ist keine virtuelle Maschine: Windows-Aufrufe werden direkt auf macOS übersetzt.

## 3. Projektorganisation

| Rolle | Besetzung | Status |
|---|---|---|
| Auftraggeber, Entscheider | Max | [E] |
| Anwendervertreter, Abnahme | Max | [E] |
| Tester am Mac (Spiel, Controller, Steam-Anmeldung) | Max | [V] |
| Projektführung, Requirements Engineering, Architektur | Claude | [V] |
| Entwicklung | Claude mit Agents auf dem Mac | [V] |

## 4. Phasen und Meilensteine

Termine sind offen, weil Verfügbarkeit und Aufwand noch nicht bekannt sind (O15).

| Phase | Inhalt | Ergebnisse | Meilenstein und Entscheid durch Max | Status |
|---|---|---|---|---|
| Initialisierung | Auftrag, Studie, Anforderungen, Architekturentwurf, Machbarkeitsnachweis am Mac | Dokumente 01 bis 04, Protokoll Machbarkeitsnachweis | **M1 Durchführungsfreigabe** | läuft |
| Konzept | Detailspezifikation, offene Entscheide, Testkonzept fertig | Dokumente 02 bis 04 in Version 1.0 | **M2 Freigabe Realisierung** | offen |
| Realisierung | Fork, Plugins, Umgebung, Oberfläche, Tests | Lauffähige App, Testprotokolle | **M3 Vorabnahme** | offen |
| Einführung | Paketierung, Signierung, Abnahme Elden Ring, Veröffentlichung | Release 1.0, Abnahmeprotokoll | **M4 Abnahme** | offen |
| Abschluss | Schlussbeurteilung, Übergabe offener Punkte an v2 | Schlussbericht | **M5 Projektabschluss** | offen |

## 5. Arbeitspakete

Aufwandschätzung folgt nach dem Machbarkeitsnachweis [P]. Die Realisierung läuft in den Inkrementen I1 bis I4, siehe `05-speckit-und-umsetzungsplan.md`, Abschnitt 4 [V].

**Initialisierung**
- AP-0.1 Projektdokumente 01 bis 04 erstellen. Status: Version 0.3 erstellt.
- AP-0.2 Ist-Aufnahme am Mac: O1, O3.
- AP-0.3 Machbarkeitsnachweis mit einer bestehenden App (Whisky): Apples Datei auswählen, Windows-Steam starten, ein Spiel 30 Minuten spielen, Elden Ring zuerst. Klärt O4, O10, O11, O12, O14, O22.
- AP-0.4 Spec Kit auf dem Mac prüfen (O19), in den Fork einbauen, Verfassung erstellen.
- AP-0.5 Durchführungsfreigabe M1 vorbereiten.
- AP-0.6 Praxisproben am Mac für die Technik [V]: `libprotonup` bauen und testen (Wege B und D), WhiskyKit bauen und testen (Weg C). Befehle in `09-technik-evaluation.md`, Abschnitt 14.

**Konzept**
- AP-1.1 Detailspezifikation Oberfläche.
- AP-1.2 Detailspezifikation Einrichtung und Wine-Aufruf, aus dem Machbarkeitsnachweis.
- AP-1.3 Release-Formate der Quellen klären (O9).
- AP-1.4 Entscheide O6, O8, O10, O16 einholen.
- AP-1.5 Testkonzept fertigstellen.

**Realisierung**
- AP-2.1 Fork anlegen und bereinigen.
- AP-2.2 Plugins für Wine-Build, GPTK, DXMT.
- AP-2.3 Umgebungsverwaltung.
- AP-2.4 Steam-Einrichtung und Start.
- AP-2.5 Oberfläche anpassen.
- AP-2.6 Tests schreiben und ausführen.

**Einführung**
- AP-3.1 Paketierung als App.
- AP-3.2 Signierung und Notarisierung.
- AP-3.3 Abnahme Elden Ring.
- AP-3.4 Veröffentlichung und Anleitung.

**Abschluss**
- AP-4.1 Schlussbeurteilung und Liste für v2.

## 6. Risikoregister

Einstufungen sind Einschätzungen von Claude [V].

| ID | Risiko | Eintritt | Auswirkung | Massnahme |
|---|---|---|---|---|
| R-01 | Steam-Client startet unter Wine nicht oder instabil | mittel | hoch | Machbarkeitsnachweis AP-0.3 vor M1 |
| R-02 | Elden Ring erreicht das Leistungsziel nicht | mittel | mittel | Messung in AP-0.3, Mindestwert festlegen (O12) |
| R-03 | Rosetta-Ende mit macOS 28 macht heutige Builds unbrauchbar | hoch | hoch | Architektur-Feld je Build, ARM64-Plugin später |
| R-04 | GPTK-Lizenz: nur nicht-kommerzielle Verteilung, enger Nutzungszweck | tief | hoch | Nur von der Quelle laden, Lizenzhinweis, Prüfung vor Release |
| R-05 | Offline-Start von Elden Ring kollidiert mit Nutzungsbedingungen | mittel | mittel | O10 vor Release klären |
| R-06 | Quellen ändern Format oder verschwinden | mittel | mittel | Plugins entkoppelt, Tests je Plugin |
| R-07 | Überschneidung mit bestehenden Apps | hoch | tief | Abgrenzung in der Anleitung |
| R-08 | Kein Apple-Developer-Konto, Gatekeeper blockiert die App | offen | mittel | O6 klären |
| R-09 | Natives Steam und Windows-Steam stören sich im Parallelbetrieb | offen | mittel | Test in AP-0.3 (O4) |
| R-10 | Steam Cloud synchronisiert beim Offline-Start nicht | mittel | mittel | Test in AP-0.3 |
| R-11 | macOS-Updates brechen Wine | mittel | mittel | Getestete macOS-Versionen dokumentieren |

## 7. Qualitätssicherung und Änderungswesen

- Jede Anforderung hat eine Kennung, eine Priorität, einen Status und mindestens einen Testfall.
- Nichts gilt als entschieden, was nicht mit [E] markiert ist.
- Änderungen an [E]-Punkten nur durch Max. Jede Änderung kommt ins Entscheidungslog.
- Max prüft die Dokumente an jedem Meilenstein.
- Technische Aussagen tragen ihre Quelle oder den Vermerk «ungeprüft».

## 8. Entscheidungslog

Alle Entscheide vom 25.12.2026, durch Max.

| ID | Entscheid |
|---|---|
| D-01 | Windows-Steam in Wine mit eigener App. |
| D-02 | Basis ist ein Fork von ProtonUp-Qt. **Ersetzt durch D-30.** |
| D-03 | Tools v1: Wine-Build, Game Porting Toolkit (D3DMetal), DXMT. v2: DXVK und MoltenVK. |
| D-04 | Die App lädt Builds, legt die Windows-Umgebung an und installiert Windows-Steam darin. |
| D-05 | Das native Steam unter macOS darf nicht beeinträchtigt werden. |
| D-06 | v1 mit heutigen x86_64-Builds, ARM64 vorbereitet. |
| D-07 | Veröffentlichung als Open Source. |
| D-08 | Erstes priorisiertes Spiel: Elden Ring. |
| D-09 | Auswahlfeld für den Launcher wie in ProtonUp-Qt. |
| D-10 | Elden Ring in v1 ohne Online-Funktionen (kein Beschwören von Freunden). |
| D-11 | Abnahme Elden Ring: stabil, flüssig bei 1080p, Xbox-Controller, Spielstand über Steam Cloud. |
| D-12 | Shop: nur Steam. |
| D-13 | Start von Windows-Steam über einen Knopf in der App. |
| D-14 | v1 ohne Sikarugir. |
| D-15 | Name der App: Torkel. |
| D-16 | Vorgehen: HERMES-angelehnt, schlank. Anforderungen nach IREB, Architektur nach arc42. |
| D-17 | Kein Spielen in einer virtuellen Maschine. |
| D-18 | Spec Kit wird in Analyse, Plan und Spezifikation einbezogen. |
| D-19 | Pareto-Prinzip anwenden, sauber und genau arbeiten. |
| D-20 | Vision: Mac-Gaming im positiven Sinn verändern und zeigen, was kleine Teams mit KI schaffen. |
| D-21 | Hauptziel ist ein Gegenstück zu ProtonUp-Qt für den Mac. Elden Ring ist das erste Testspiel, aber kein Muss. Läuft ein anderes Spiel, genügt das. |
| D-22 | Wine wird nicht selbst gebaut. Torkel übernimmt eine fertig gebaute Variante auf Basis von CrossOver. |
| D-23 | D3DMetal: Der Nutzer lädt Apples Datei selbst und wählt sie in Torkel aus. Torkel lädt sie nie. |
| D-24 | Die Machbarkeit wird zuerst mit einer bestehenden App geprüft. So verstanden aus der Antwort «Ja» von Max, von ihm noch zu bestätigen. |
| D-25 | Torkel wird nicht an bestehenden Apps gemessen. Es ist das fehlende Gegenstück zu ProtonUp-Qt. |
| D-26 | Arbeitsweise: Erklärungen ohne Vorwissen verständlich. Max liest zuerst, erst danach kommt die Auswahl. |
| D-28 | Am Schluss soll eine macOS-App stehen, in einer späteren Version, nachdem sauber entwickelt und getestet wurde. |
| D-29 | Lesbarkeit: Max liest am Handy. Antworten im Chat kurz und mit wenig Gliederung. Die Markdown-Dokumente sind für ihn am Handy schwer lesbar. |
| D-27 | Freigaberegel für den Bau (M1): Steam startet in Wine und die Anmeldung klappt, ein Windows-Spiel läuft 30 Minuten ohne Absturz, das native Steam funktioniert danach wie vorher. Scheitert ein Punkt, wird gestoppt und neu entschieden. |
| D-30 | Technik (O24): Weg B. Kern in Rust als Fork von `libprotonup`, Fenster in Swift, Verbindung über ein eigenes Programm mit JSON. Ersetzt D-02. Lizenz bleibt GPL-3.0. |
| D-31 | Sprache im öffentlichen Repo (O18): alles Englisch. README sofort, die Dokumente 01 bis 09 werden später übersetzt. |
| D-32 | Git: Claude ändert nur Dateien. Commits und Push macht Max selbst. |

## 9. Offene Punkte

| ID | Punkt | Art | Fällig |
|---|---|---|---|
| O1 | macOS-Version des Macs, Rosetta 2 installiert. **Geprüft am 25.12.2026:** macOS 27.2.1 (Build 26B131), `arm64`, Rosetta 2 **fehlt**, 393 GB frei, Swift 6.4.2 (nur Command Line Tools, kein Xcode), cargo 1.96.0. Offen bleibt: Rosetta 2 installieren (nur durch Max). | geprüft, Folgeschritt Max | AP-0.2 |
| O3 | Pfade des nativen Steam (App und Datenordner) | prüfen am Mac | AP-0.2 |
| O4 | Parallelbetrieb natives Steam und Windows-Steam | prüfen am Mac | AP-0.3 |
| O6 | Apple-Developer-Konto für Signierung und Notarisierung | Entscheid Max | Konzept |
| O8 | Paketierung der Python/Qt-App als `.app` | Entscheid | Konzept |
| O9 | Dateinamen und Formate der Releases aller Quellen | recherchieren | Konzept |
| O10 | Elden Ring offline: Methode, automatisiert oder nur dokumentiert, Nutzungsbedingungen | prüfen, Entscheid Max | AP-0.3, Konzept |
| O11 | Funktionierende Kombination aus Wine-Build, D3DMetal-Version und Einstellungen | prüfen am Mac | AP-0.3 |
| O12 | Messmethode und Mindestwert für «flüssig bei 1080p» | prüfen, Entscheid Max | AP-0.3 |
| O14 | Verhalten des Steam-Clients unter Wine | prüfen am Mac | AP-0.3 |
| O15 | Termine der Meilensteine | Entscheid Max | nach M1 |
| O16 | Ort des öffentlichen Repos | Entscheid Max | Konzept |
| O17 | Namensprüfung «Torkel» (Marken, GitHub, Homebrew) | recherchieren | Konzept |
| O18 | Sprache der Dokumente im öffentlichen Repo: Deutsch oder Englisch | Entscheid Max | vor AP-0.4 | **Erledigt 25.12.2026: D-31.**
| O19 | Installierte Spec-Kit-Version, Integration und Erweiterungen auf dem Mac. **Geprüft am 25.12.2026:** Spec Kit 1.3.3 (analysiert war 1.5.1), Claude Code wird erkannt, Python 3.11.15, `uv` 0.11.17. Offen bleibt: auf 1.5.1 aktualisieren oder mit 1.3.3 arbeiten (Entscheid Max). | geprüft, Entscheid Max | AP-0.4 |
| O20 | Reihenfolge der Inkremente und Zuordnung von DXMT bestätigen | Entscheid Max | vor M1 |
| O23 | Prüfweg für den Machbarkeitsnachweis bestätigen: mit der App Whisky oder von Hand im Terminal (D-24) | Entscheid Max | vor AP-0.3 |
| O24 | Technik festlegen, nach der vertieften Evaluation in `09-technik-evaluation.md` (Version 0.3). Vier Wege: A Python-Fork, B Rust-Kern als Fork von `libprotonup` mit Swift-Fenster, C alles in Swift auf WhiskyKit, D alles in Rust. Ergebnis: C 382, D 368, B 358, A 268 von 500. B liegt vor C, sobald «Mehrwert» mindestens ein Viertel der Wertung ausmacht. Empfehlung Claude: C bei den bisherigen Gewichten, B bei höherem Gewicht für Mehrwert und Rust, A nicht. Jeder Weg ausser A ändert D-02. | Entscheid Max | vor M1 | **Erledigt 25.12.2026: D-30.**
| O25 | Projektdokumente als gut lesbare Seite für das Handy aufbereiten | Entscheid Max | sofort |
| O26 | Praxisproben am Mac für die Technik (AP-0.6) durchführen und das Ergebnis festhalten | prüfen am Mac | vor M1 |
| O22 | Laufzeit festlegen: Laufzeit von Whisky oder Engine von Sikarugir | prüfen am Mac | AP-0.3 |

Erledigt: O2 (Sikarugir-Ordner, entfällt mit D-14), O5 (Startweg, D-13), O7 (Name, D-15), O13 (Sikarugir, D-14), O21 (Freigaberegel, D-27).

Weitere Lücken, die noch keine O-Nummer haben, stehen in `07-lueckenanalyse.md`. Die kritischen (Priorität K) sind vor M1 zu schliessen.

Hinweis vom 25.12.2026: Die Dokumente 02 bis 06 sind für den Python-Fork (D-02) geschrieben. Die Technik ist offen (O24). Nach dem Entscheid werden sie angepasst.
