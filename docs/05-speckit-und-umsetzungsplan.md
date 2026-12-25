# Torkel: Spec Kit, Pareto und Umsetzungsplan

Version 0.3, Stand 25.12.2026. Kennzeichnung: **[E]** entschieden von Max, **[V]** Vorschlag von Claude, **[P]** zu prüfen.

**Hinweis vom 25.12.2026:** Die Schritte 5 und 6 in Abschnitt 5 und die Folgerung 3 in Abschnitt 3 gehen noch vom Fork von ProtonUp-Qt aus (D-02). Die Technik ist offen (O24, siehe `09-technik-evaluation.md`). Nach dem Entscheid wird dieses Dokument angepasst. Die Schritte 1 bis 4 gelten unabhängig von der Technik.

## 1. Spec Kit: Analyse

**Grundlage:** Offizielles Repo `github/spec-kit`, geklont am 25.12.2026 (Commit 571736d vom 22.12.2026, Stand 1.5.1 vom 15.12.2026). Die auf dem Mac von Max installierte Version konnte ich nicht ansehen, weil der Mac nicht verbunden war. Sie ist zu prüfen (O19) [P].

**Was Spec Kit ist:** Ein Werkzeug für Spec-Driven Development. Die Kommandozeile `specify` richtet ein Projekt ein. Die eigentliche Arbeit läuft als Befehle im Chat des Coding-Agents. Für Claude Code heisst die Integration `claude`, die Befehle werden als Skills unter `.claude/skills/speckit-<befehl>/` installiert und mit `/speckit-<befehl>` aufgerufen.

**Ablauf laut README:** Verfassung einmal pro Projekt, danach je Feature die restlichen Schritte, einzeln und mit Prüfung jedes Ergebnisses.

| Schritt | Befehl | Ergebnis |
|---|---|---|
| Grundsätze | `/speckit-constitution` | Verfassung des Projekts |
| Spezifikation | `/speckit-specify` | `spec.md`: Nutzergeschichten mit Priorität, Abnahmeszenarien, Anforderungen, Erfolgskriterien, Annahmen |
| Klärung | `/speckit-clarify` | Offene Stellen der Spezifikation werden geklärt |
| Plan | `/speckit-plan` | `plan.md`: technischer Kontext, Prüfung gegen die Verfassung, Projektstruktur |
| Prüfliste | `/speckit-checklist` | Prüfliste zur Qualität der Anforderungen |
| Aufgaben | `/speckit-tasks` | `tasks.md`: Aufgaben je Nutzergeschichte |
| Konsistenz | `/speckit-analyze` | Abgleich von Spezifikation, Plan und Aufgaben |
| Umsetzung | `/speckit-implement` | Code |
| Abgleich | `/speckit-converge` | Prüft den Code gegen Spezifikation, Plan und Aufgaben und ergänzt Fehlendes als Aufgaben, bis «Converged» |

**Für Torkel wichtig:**
- **Bestehendes Projekt:** Spec Kit lässt sich in ein vorhandenes Repo einbauen (`specify init --here --force --integration claude`). Vorher braucht es einen sauberen Stand in Git, weil `--force` Dateien an verwalteten Pfaden ersetzen kann. Spec Kit schreibt den vorhandenen Code nicht um und erfindet keine Spezifikation für Bestehendes.
- **Verfassung:** Sie soll nur Regeln enthalten, die bereits gelten oder ausdrücklich beschlossen sind.
- **Erster Schritt klein:** Die Anleitung empfiehlt eine abgegrenzte erste Änderung, nicht die Dokumentation des ganzen Systems.
- **Offene Stellen:** Die Vorlage markiert Unklares mit `[NEEDS CLARIFICATION]`. Das passt zur Vorgabe «keine Annahmen».
- **Zusätze:** Es gibt Erweiterungen für Fehlerbehebung (`bug`) und Ideenbewertung (`assess`) sowie Presets, die Vorlagen anpassen. Für Torkel in v1 nicht nötig [V].
- **Voraussetzungen:** Python 3.11 oder neuer, `uv`, ein unterstützter Coding-Agent.

## 2. Zusammenspiel von HERMES und Spec Kit [V]

HERMES führt das Projekt (Auftrag, Phasen, Meilensteine, Risiken, Entscheide). Spec Kit führt die Entwicklung je Feature. Damit nichts doppelt gepflegt wird:

| HERMES | Spec Kit | Quelle der Wahrheit |
|---|---|---|
| Projektauftrag, Studie, Risiken, Entscheide | keine Entsprechung | `01-projektmanagement.md` |
| Randbedingungen, Qualitätsziele | Verfassung | Verfassung im Repo, abgeleitet aus `02` |
| Lösungsanforderungen | `spec.md` je Feature | Ab M1 die `spec.md` im Repo. `02` bleibt Übersicht mit Rückverfolgbarkeit. |
| Systemarchitektur | `plan.md` je Feature | `03` für das Ganze, `plan.md` für das Feature |
| Arbeitspakete | `tasks.md` je Feature | `tasks.md` im Repo |
| Testkonzept | Abnahmeszenarien, `/speckit-converge` | `04` für die Abnahme, Szenarien in `spec.md` |

Phasen:
- **Initialisierung:** Machbarkeitsnachweis, Fork anlegen, Spec Kit einbauen, Verfassung. Endet mit M1.
- **Konzept und Realisierung:** laufen je Inkrement. Je Feature: Spezifikation, Klärung, Plan, Prüfliste, Aufgaben, Konsistenz, dann Umsetzung und Abgleich. Max prüft jedes Ergebnis.
- **Einführung:** Feature «Release», danach Abnahme M4.

## 3. Pareto-Analyse [V]

Leitfrage: Welche wenigen Teile bringen den grössten Teil des Nutzens für das Ziel «ein Gegenstück zu ProtonUp-Qt, mit dem ein Steam-Spiel auf dem Mac läuft»? Nutzen und Aufwand sind Einschätzungen.

| Teil | Nutzen für das Ziel | Aufwand | Einstufung |
|---|---|---|---|
| Machbarkeitsnachweis von Hand | sehr hoch, entscheidet über alles | tief | **Kern** |
| Fork bereinigen, App startet auf macOS | hoch, Voraussetzung | mittel | **Kern** |
| Einrichtung in einem Durchlauf: Laufzeit, D3DMetal aus Apples Datei, Umgebung, Steam | sehr hoch | hoch | **Kern** |
| Steam starten und beenden | sehr hoch | tief | **Kern** |
| Isolation samt Test | hoch, harte Bedingung | tief | **Kern** |
| Lizenzhinweis für GPTK | hoch, Pflicht | tief | **Kern** |
| Versionen wählen, aktualisieren, entfernen | hoch, das ist der Kern von «wie ProtonUp-Qt» | mittel | **Kern**, zweites Inkrement |
| Wahl des Grafik-Übersetzers | tief | mittel | Ausbau |
| Protokollansicht, feine Fehlermeldungen | mittel | mittel | Ausbau |
| Deutsch und Englisch | tief | tief | Ausbau |
| Paketierung, Signierung, Notarisierung | hoch für die Öffentlichkeit, keiner für das eigene Spielen | mittel | Release |
| ARM64-Builds | Zukunft | hoch | v2 |

Folgerungen:
1. **Risiko zuerst:** Der Machbarkeitsnachweis kommt vor jeder Zeile Code.
2. **Kürzester Weg zum Spiel:** Das erste Inkrement enthält nur die Kern-Teile.
3. **Wiederverwenden:** Plugin-System, Download und Oberfläche kommen aus dem Fork. Neu gebaut wird nur, was es dort nicht gibt.
4. **Genau, wo es zählt:** Automatische Tests zuerst für Isolation und Einrichtung.

DXMT ist in der fertigen Laufzeit enthalten (D-22). Offen bleibt nur die Auswahl in der Oberfläche, sie liegt in einem späteren Inkrement von v1.

## 4. Inkremente und Features [V]

| Inkrement | Inhalt | Spec-Kit-Features | Prüfung durch Max |
|---|---|---|---|
| I0 | Machbarkeitsnachweis von Hand | keine | M1 Durchführungsfreigabe |
| I1 | Ein Klick bis Steam, ein Spiel spielbar (Elden Ring zuerst) | 001 macOS-Basis, 002 Ein-Klick-Steam | TF-10, TF-13, TF-16, TF-20 bis TF-23 |
| I2 | Vollständige Build-Verwaltung | 003 Build-Verwaltung | TF-03 bis TF-08 |
| I3 | Renderer und Komfort | 004 Renderer und DXMT, 005 Komfort | TF-11, TF-12, TF-14, TF-15, TF-18, danach M3 |
| I4 | Veröffentlichung | 006 Release | TF-17, TF-24, danach M4 |

Die Spezifikationen stehen in `06-specs-entwurf.md`.

## 5. Schritte für die Sitzung am Mac

Reihenfolge der Vorbereitung. Befehle stammen aus der Spec-Kit-Dokumentation. Ausgaben sind beschrieben, nicht wörtlich bekannt.

| Nr. | Host und Benutzer | Warum | Was | Erwartet |
|---|---|---|---|---|
| 1 | Mac, eigener Benutzer | Installierte Spec-Kit-Version kennen (O19) | `specify version` | Versionsnummer |
| 2 | Mac, eigener Benutzer | Prüfen, ob Voraussetzungen und Agent erkannt werden | `specify check` | Liste der gefundenen Werkzeuge |
| 3 | Mac, eigener Benutzer | macOS-Version und Rosetta 2 kennen (O1) | wird in der Sitzung festgelegt | macOS-Version, Rosetta 2 vorhanden oder nicht |
| 4 | Mac, eigener Benutzer | Machbarkeit beweisen (AP-0.3) | Bestehende App (Whisky) installieren, Apples Datei auswählen, Windows-Steam starten, ein Spiel 30 Minuten spielen, Elden Ring zuerst | Ein Spiel läuft, Angaben für O11, O12 und O22 |
| 5 | Mac, eigener Benutzer | Sauberer Stand vor dem Einbau von Spec Kit | Fork von ProtonUp-Qt klonen, eigenen Zweig anlegen | Repo mit sauberem Stand |
| 6 | Mac, eigener Benutzer, im Repo | Spec Kit in das bestehende Projekt einbauen | `specify init --here --force --integration claude` | Ordner `.specify/` und Skills unter `.claude/skills/`, sichtbar im Git-Diff |
| 7 | Claude Code im Repo | Grundsätze festlegen | `/speckit-constitution` mit dem Entwurf aus `06` | Verfassung, von Max geprüft |
| 8 | Claude Code im Repo | Erstes Feature spezifizieren | `/speckit-specify` mit Feature 001, danach `/speckit-clarify` | `spec.md`, offene Stellen geklärt |
| 9 | Claude Code im Repo | Weiter je Feature | `/speckit-plan`, `/speckit-checklist`, `/speckit-tasks`, `/speckit-analyze`, `/speckit-implement`, `/speckit-converge` | je Schritt ein von Max geprüftes Ergebnis |

## 6. Offene Punkte aus diesem Dokument

- **O18** Sprache der Dokumente im öffentlichen Repo: Deutsch oder Englisch. Entscheid Max.
- **O19** Installierte Spec-Kit-Version, Integration und Erweiterungen auf dem Mac. Prüfen am Mac.
- **O20** Reihenfolge der Inkremente und Zuordnung von DXMT bestätigen. Entscheid Max.
