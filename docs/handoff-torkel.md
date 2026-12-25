# active-memory handoff: Torkel (Gegenstück zu ProtonUp-Qt für den Mac)

**Handoff #1** · 2026-12-25 · Lineage: #1 (2026-12-25): Vorbereitung abgeschlossen. Machbarkeit validiert, Projektdokumente 01 bis 09 erstellt, Technik-Evaluation in Version 0.3 vertieft, Technik-Entscheid offen, noch kein Code, Mac war nie verbunden.

## 0. Instructions for Claude (read first)

You are continuing work from a previous chat. That chat is gone; this file is the complete context and the source of truth.

1. Read this whole file before replying.
2. Follow sections 3 (Style), 4 (Hard rules) and 5 (Corrections) in every reply, for the rest of this chat. They override your defaults.
3. Use the values in section 8 exactly. Never round, re-estimate, or "correct" them.
4. Do not suggest anything listed in section 7 (Changed / rejected) again unless the user brings it up.
5. Code word: None active. If the user types /amcodeword, start every reply with the phrase they choose (default "Yes Boss!").
6. Your first reply: at most 5 lines covering the goal, the current state, and the next step (section 11). Mention any files from section 13 that were not attached. Ask the questions in section 12 if there are any. End with "Ready to continue with <next step>?" Then wait for the user's go.

## 1. Mission
- **Goal:** Eine Mac-App namens **Torkel** bauen. Sie leistet für macOS, was ProtonUp-Qt unter Linux leistet: Bausteine laden, aktuell halten, Versionen wechseln. Darüber hinaus richtet sie Windows-Steam in Wine ein und startet es per Knopf, damit Windows-Steam-Spiele auf dem Mac laufen.
- **Done looks like:** Ein Gegenstück zu ProtonUp-Qt für den Mac (Hauptziel). Mindestens ein Windows-Steam-Spiel läuft. Elden Ring ist das erste Testspiel, aber kein Muss. Das native Steam unter macOS ist unbeeinträchtigt. Am Schluss steht eine macOS-App, in einer späteren Version, nachdem sauber entwickelt und getestet wurde. Abnahme durch Max.
- **Why it matters / context:** Max will Steam-Spiele auf dem MacBook Pro M4 Pro spielen wie mit Proton unter Linux. Vision: das Spielen auf dem Mac im positiven Sinn verändern, als sauberes Produkt, und zeigen, was kleine Entwicklerteams mit KI schaffen.

## 2. About the user (as relevant to this work)
- Max Rufener, ICT System Engineer, studiert nebenbei an der HFTM.
- Kennt Python. Kennt Rust «ein bisschen». Swift ist neu für ihn. Hat noch nie eine Apple-App gebaut.
- Macht ein solches Projekt zum ersten Mal. Erklärungen müssen ohne Vorwissen verständlich sein.
- Liest meist am Handy.
- Geräte: MacBook Pro M4 Pro (Zielgerät), Linux-PC (für den Gegentest des Spielstands), Xbox-Controller.
- Auf dem Mac ist Spec Kit installiert (Version unbekannt, O19).
- Rollen: Max ist Auftraggeber, Entscheider und Abnehmer. Claude führt Projekt, Anforderungen und Architektur und entwickelt mit Agents auf dem Mac (Rollen von Claude sind Vorschlag).
- Arbeitet auf seiner Workstation als eigener Benutzer, nie als root.

## 3. Style & communication
- **Language:** Deutsch, Schweizer Schreibweise (ss statt ß). Fachbegriffe beim ersten Gebrauch in einem Satz erklären.
- **Tone:** direkt, sachlich, verständlich ohne Vorwissen. Jede Antwort beginnt mit der Anrede «Lord».
- **Reply length:** kurz. Zuerst die Antwort auf die gestellte Frage. Nichts Relevantes weglassen. Lange Antworten nur auf ausdrücklichen Wunsch.
- **Formatting:** im Chat wenig Gliederung, keine Tabellen, kurze Listen. Projektdokumente ohne Tabellen schreiben, wenn Max sie lesen soll. Befehle in Code-Blöcken. Platzhalter in GROSSBUCHSTABEN und sagen, was anzupassen ist.
- **Working style:**
  - Erst erklären, Antwort beenden, Max lesen lassen. Erst nach seinem «weiter» die Auswahl stellen.
  - Rückfragen immer als auswählbare Antwortoptionen, nie als Fliesstext-Frage am Ende. Jede Frage muss für sich allein verständlich sein.
  - Keine Annahmen. Bei Unklarheit sofort fragen.
  - Technische Anweisungen in dieser Struktur: 1. welcher Host und welcher Benutzer, 2. warum, 3. was genau, 4. erwartete Ausgabe und warum.
  - Mehrere zusammengehörige Schritte auf einmal, aber nur so viele, wie zusammengehören.
  - Bei Diagnose auf einem System: einzelne Befehle nacheinander, nach jedem Schritt ein Fazit, keine Sammelskripte.
  - Kennzeichnung in allen Dokumenten: **[E]** von Max entschieden, **[V]** Vorschlag von Claude, **[P]** zu prüfen. Nichts gilt als entschieden, was nicht [E] ist.
  - Technische Aussagen tragen ihre Quelle oder den Vermerk «ungeprüft». Tatsache und Urteil trennen.
- **Avoid:** lange Texte, Tabellen im Chat, Fachsprache ohne Erklärung, Auswahlfragen vor der Erklärung, Vergleiche von Torkel mit bestehenden Apps, Fragen nach IP-Adressen oder Ports, Befehle als root auf der Workstation.

## 4. Hard rules (word for word)
1. "es soll das steam wo per mac os installiert wurde nicht beinträchtigt" (Das native Steam unter macOS ist tabu. Torkel und die Agents schreiben dort nie.)
2. "Ich will nicht in einer vm spielen!!!!!" (Keine virtuelle Maschine. Wine direkt auf macOS.)
3. "ich will etwas wie proton-QT für mac machen das ist das ziel und wenn elden ring sauber läuft ist umso besser" (Hauptziel ist das Gegenstück zu ProtonUp-Qt. Elden Ring ist Testspiel, kein Muss.)
4. "ich will am schluss eine macOS app haben aber dies gerne in einer dpäteren version wenn wir es sauber entwickelt und getestet haben"
5. "Bitte lass mich lesen bevor du fragen stellst wo ich den kontext nicht verstehe"
6. "Frage die offene fragen wenn du mir sie erklärt hast und ich weiss um was das es geht"
7. "Bitte definiere deine aussagen so das ich es auch verstehen kann, mache sowas zum ersten mal"
8. "Ich bin am handy un md ist schwierig so zu lesen"
9. "Evaluiren dan entscheiden" (Die Technik wird erst nach der Evaluation gewählt, und zwar von Max.)
10. "Du befolgst das was ich sage, du triffst keine annahmen und das nie. Wenn du unsicher bist wie du vorgehen musst, dann fragst du mich sofort und triffst keine annahmen."
11. "wenn du eine aufgabe hast machst du diese zu ende bis 100% erledigt wurde und sonst gibst du es nicht ab"
12. "Du hälst dich kurz mit deinen antworten aber lässt nichts relevantes aus."
13. "Du sprichst mich jedes mal bei einer antwort neu mit Lord an"
14. "Mache ein sauberes Projektmanagement und requirements engineering sowie system engineering"
15. "bitte plane genug so das wir das paretto prinzip anwenden und möglichst sauber genau arbeiten"

Vereinbarte Regeln für das Produkt (im Chat beschlossen, nicht wörtlich):
16. Torkel verarbeitet und speichert nie Zugangsdaten von Steam. Die Anmeldung macht nur Max.
17. Torkel lädt D3DMetal nie selbst. Der Nutzer lädt Apples Datei selbst und wählt sie aus. D3DMetal liegt nie im Repo oder im Release.
18. Easy Anti-Cheat wird nicht umgangen, um online zu spielen.
19. Torkel schreibt nur in seinen eigenen Datenordner.

Vorgaben von Max für technische Arbeit (sinngemäss):
20. Befehle für seine Workstation immer als sein eigener Benutzer, nie als root. Nie als root etwas aus dem Internet laden.
21. Keine IP-Adressen und Ports in den Chat. Nicht danach fragen. Solche Werte bleiben lokal bei Max.

Leitplanken für Agents am Mac (Vorschlag von Claude, von Max noch zu bestätigen):
22. Natives Steam nie verändern: weder in die App noch in ihren Datenordner schreiben, nichts dort verschieben oder löschen. Lesen ist nur für den Isolationstest (TF-16) erlaubt.
23. Keine Zugangsdaten eingeben, speichern oder protokollieren. Anmeldungen (Steam, Apple) macht nur Max.
24. Apples Datei des Game Porting Toolkit lädt nur Max selbst bei Apple. Kein Agent lädt sie.
25. Vor jedem Download, jeder Installation und jedem Schreiben ausserhalb des Projektordners die Freigabe von Max holen.

## 5. Corrections log
| # | Claude did | The user wanted |
|---|---|---|
| 1 | Plante das normale Wine (`Gcenx/macOS_Wine_builds`) zusammen mit D3DMetal. Das funktioniert nicht. | Fehler offen korrigiert. Entscheid: fertig gebaute Wine-Variante auf Basis von CrossOver übernehmen (D-22). |
| 2 | Führte Spielen über SteamOS in einer virtuellen Maschine als Variante auf (FX Steam Launcher). | "Ich will nicht in einer vm spielen!!!!!" |
| 3 | Nannte für FX Steam Launcher «DirectX 9 bis 11». | Richtig ist DirectX 9 bis 12 (v1.12.1). Zahlen vor der Aussage an der Quelle prüfen. |
| 4 | Stellte Fragen mit unerklärten Begriffen («Umfang», «Architektur»). | "Verstehe die frage nicht", "Was meinst du damit". Jede Frage muss ohne Vorwissen verständlich sein. |
| 5 | Sprach bei Elden Ring ungenau von «online». | "Elden ring ist nicht online spielbar nur wenn man einen freund für einen kampf als summon spant". Genau sagen, was fehlt: Beschwören von Freunden, Invasionen, Nachrichten. |
| 6 | Fragte, worin Torkel besser sein soll als bestehende Apps. | "Es gibt ja nichts wo so ist wie willst du dan irgentwas vergleichen???!!!!!!". Kein Vergleich. Torkel ist das fehlende Gegenstück zu ProtonUp-Qt (D-25). |
| 7 | Zeigte Auswahlfragen, bevor Max die Erklärung lesen konnte. | "Bitte lass mich lesen bevor du fragen stellst wo ich den kontext nicht verstehe". Erst erklären, Antwort beenden, nach «weiter» fragen. |
| 8 | Erklärte zu technisch. | "Bitte definiere deine aussagen so das ich es auch verstehen kann, mache sowas zum ersten mal" |
| 9 | Schrieb lange Antworten und Dokumente mit Tabellen. | "Ich bin am handy un md ist schwierig so zu lesen". Kurz, wenig Gliederung, keine Tabellen. |
| 10 | Bewertete die Technik ohne Detail zu Abhängigkeiten und Modulen. | "Ja bist du ins detail bezüglich abhängigkeiten, verwendbare module usw". Im Detail prüfen und belegen. |
| 11 | Nahm an, Max kenne nur Python. | "deine aussage das ich python kenne stimmt aber rust auch ein bisschen und will etwas mit mehrwert machen weil es ist nicht der optimale use case für python" |
| 12 | Die Herleitung der Empfehlung war für Max nicht nachvollziehbar. | "Wie bist du darauf gekommen, ich habe angst das du falsch und zu wenig evaluirst". Methode, Tatsachen, Urteile und Lücken offenlegen. |
| 13 | Die Empfehlung wechselte mit jeder Fassung (0.1: C, 0.2: B, 0.3: C bei den bisherigen Gewichten). | Folgerung von Claude aus Korrektur 12, kein Zitat von Max: jede Änderung einer Note auf einen Messwert zurückführen, keine neue Empfehlung ohne neue Tatsache. |
| 14 | Hatte die Machbarkeit in Swift noch nicht Aufgabe für Aufgabe belegt, als Max danach fragte. | "Die frage ist es theoretisch möglich ist wichtig, mit allem was dazu gehört". Machbarkeit vollständig beantworten, Aufgabe für Aufgabe. |

## 6. Decisions
Alle Entscheide vom 25.12.2026, durch Max. Quelle: `claude/torkel/01-projektmanagement.md`, Abschnitt 8.

| Decision | Why |
|---|---|
| D-01 Windows-Steam in Wine mit eigener App. | Entscheid Max |
| D-02 Basis ist ein Fork von ProtonUp-Qt. | Entscheid Max. **Steht zur Ablösung:** hängt am offenen Technik-Entscheid O24. Nur Weg A behält D-02. |
| D-03 Tools v1: Wine-Build, Game Porting Toolkit (D3DMetal), DXMT. v2: DXVK und MoltenVK. | Entscheid Max nach Beratung |
| D-04 Die App lädt Builds, legt die Windows-Umgebung an und installiert Windows-Steam darin. | Entscheid Max |
| D-05 Das native Steam unter macOS darf nicht beeinträchtigt werden. | Harte Regel 1 |
| D-06 v1 mit heutigen x86_64-Builds, ARM64 vorbereitet. | Rosetta 2 endet weitgehend mit macOS 28 |
| D-07 Veröffentlichung als Open Source. | Entscheid Max |
| D-08 Erstes priorisiertes Spiel: Elden Ring. | Entscheid Max, durch D-21 präzisiert |
| D-09 Auswahlfeld für den Launcher wie in ProtonUp-Qt. | Entscheid Max |
| D-10 Elden Ring in v1 ohne Online-Funktionen (kein Beschwören von Freunden). | Easy Anti-Cheat läuft unter Wine auf dem Mac nicht |
| D-11 Abnahme Elden Ring: stabil, flüssig bei 1080p, Xbox-Controller, Spielstand über Steam Cloud. | Entscheid Max |
| D-12 Shop: nur Steam. | Entscheid Max |
| D-13 Start von Windows-Steam über einen Knopf in der App. | Entscheid Max |
| D-14 v1 ohne Sikarugir. | Entscheid Max |
| D-15 Name der App: Torkel. | Entscheid Max |
| D-16 Vorgehen: HERMES-angelehnt, schlank. Anforderungen nach IREB, Architektur nach arc42. | Entscheid Max |
| D-17 Kein Spielen in einer virtuellen Maschine. | Harte Regel 2 |
| D-18 Spec Kit wird in Analyse, Plan und Spezifikation einbezogen. | Entscheid Max |
| D-19 Pareto-Prinzip anwenden, sauber und genau arbeiten. | Entscheid Max |
| D-20 Vision: Mac-Gaming im positiven Sinn verändern und zeigen, was kleine Teams mit KI schaffen. | Entscheid Max |
| D-21 Hauptziel ist ein Gegenstück zu ProtonUp-Qt für den Mac. Elden Ring ist das erste Testspiel, aber kein Muss. Läuft ein anderes Spiel, genügt das. | Harte Regel 3 |
| D-22 Wine wird nicht selbst gebaut. Torkel übernimmt eine fertig gebaute Variante auf Basis von CrossOver. | D3DMetal braucht diese Variante |
| D-23 D3DMetal: Der Nutzer lädt Apples Datei selbst und wählt sie in Torkel aus. Torkel lädt sie nie. | Apples Lizenz |
| D-24 Die Machbarkeit wird zuerst mit einer bestehenden App geprüft. | So verstanden aus der Antwort «Ja» von Max. **Von ihm noch zu bestätigen** (siehe O23). |
| D-25 Torkel wird nicht an bestehenden Apps gemessen. Es ist das fehlende Gegenstück zu ProtonUp-Qt. | Korrektur 6 |
| D-26 Arbeitsweise: Erklärungen ohne Vorwissen verständlich. Max liest zuerst, erst danach kommt die Auswahl. | Korrekturen 7 und 8 |
| D-27 Freigaberegel für den Bau (M1): Steam startet in Wine und die Anmeldung klappt, ein Windows-Spiel läuft 30 Minuten ohne Absturz, das native Steam funktioniert danach wie vorher. Scheitert ein Punkt, wird gestoppt und neu entschieden. | Von Max übernommen («Ja, so übernehmen») |
| D-28 Am Schluss soll eine macOS-App stehen, in einer späteren Version, nachdem sauber entwickelt und getestet wurde. | Harte Regel 4 |
| D-29 Lesbarkeit: Max liest am Handy. Antworten im Chat kurz und mit wenig Gliederung. Die Markdown-Dokumente sind für ihn am Handy schwer lesbar. | Korrektur 9 |

## 7. Changed / rejected
- Normales Wine aus `Gcenx/macOS_Wine_builds` → fertig gebaute Wine-Variante auf Basis von CrossOver (normales Wine kann D3DMetal nicht nutzen und kennt weder MSync noch ESync).
- Torkel lädt D3DMetal von einer fremden Quelle → Nutzer liefert Apples Datei selbst (D-23).
- Elden Ring als Muss → erstes Testspiel, kein Muss (D-21).
- Brücke UniFFI zwischen Swift und Rust → nicht vorgesehen. Bei Weg B ruft das Fenster den Kern als eigenes Programm auf und tauscht JSON aus.
- Technik-Evaluation 0.1 (drei Wege, sieben Kriterien: C 375, A 325, B 305) → 0.2 (vier Wege, acht Kriterien: B 380, C 365, D 365, A 300) → 0.3 (C 382, D 368, B 358, A 268). Gültig ist nur 0.3.
- Weg C «alles neu in Swift» → Weg C «Swift auf WhiskyKit aufgebaut» (Präzisierung in Version 0.3, Vorschlag von Claude).
- Dokument `claude/mac-wine-tool-requirements.md` → gelöscht, Inhalt steht in den Dokumenten 01 bis 09.
- ❌ SteamOS in einer virtuellen Maschine, FX Steam Launcher (D-17).
- ❌ Sikarugir in v1 (D-14).
- ❌ Bestehende Wine-Apps statt Eigenbau nutzen (Variante V3). Nur als Referenz und für den Machbarkeitsnachweis.
- ❌ CrossOver kaufen (Variante V4).
- ❌ Andere Shops als Steam in v1: Epic, GOG, Battle.net (D-12).
- ❌ Online-Funktionen von Elden Ring, Umgehen von Easy Anti-Cheat (D-10).
- ❌ Torkel mit bestehenden Apps vergleichen oder nach einem Alleinstellungsmerkmal fragen (D-25).
- ❌ Name «Decanter» (vergeben). Nicht gewählt: «Kelter», «WineUp».
- ❌ Wine selbst bauen (D-22).

## 8. Data & facts (exact)

**Zielgerät und Grenzen**
- MacBook Pro M4 Pro, Apple Silicon. macOS-Version unbekannt (O1).
- Proton läuft nicht nativ auf macOS. Anfrage bei Valve seit 2018 offen: `ValveSoftware/Proton` Issue 1344.
- Rosetta 2: laut Apple bis macOS 27 verfügbar, ab macOS 28 (2027) stark eingeschränkt. Alle heutigen Wine-Varianten für den Mac brauchen Rosetta 2.
- CrossOver-Vorschau ohne Rosetta (Juli 2026): ohne D3DMetal, DirectX 12 «in Kürze», braucht macOS 26.5 oder neuer, Ziel CrossOver 27 Anfang 2027.

**Laufzeit (Wine) und Grafik**
- D3DMetal (Apples Game Porting Toolkit) arbeitet nur mit einer Wine-Variante auf Basis von CrossOver («winecx»).
- Kandidat 1: Laufzeit von Whisky, Datei `Libraries.tar.gz`, Version 4.8.11: Wine 11.19 auf CrossOver-Basis, MSync eingeschaltet, DXVK 1.10.3, DXMT 0.80, MoltenVK 1.4.2, Korrekturen für Steam, D3DMetal nicht enthalten, verlangt macOS 15, etwa 480 MB.
- Kandidat 2: Engines von Sikarugir: WS12WineSikarugir11.0_2, WS12WineSikarugir10.0_8, WS12WineCX24.0.7_7, WS12WineCX23.7.1_4.
- Festlegung der Laufzeit: offen (O22).
- DXMT: Version 0.80 unter MIT, spätere Versionen unter LGPL-2.1 oder neuer. DXVK-macOS: zlib-Lizenz. MoltenVK: Apache-2.0. Wine: LGPL-2.1 oder neuer.
- Apples Lizenz zum Game Porting Toolkit (Fassung vom 17.08.2023): Nutzung zum Entwickeln, Testen oder Evaluieren von Spielen. Weitergabe nur nicht-kommerziell und unverändert. Ob Spielen durch Endnutzer gedeckt ist, ist nicht geklärt. Keine Rechtsberatung.

**Steam und Elden Ring**
- Der Steam-Client läuft in Wine nicht von selbst zuverlässig (Risiko R-01). Whisky führt viele Korrekturen nur für Steam. Wyn installiert vor Steam ein Zusatzpaket (Wine Mono). Mist verzichtet ganz auf den Steam-Client.
- Elden Ring: Steam-App 1245620. Braucht DirectX 12, also D3DMetal, und ESync (Quelle: AppleGamingWiki, dortige Prüfung am 12.05.2025, bezogen auf CrossOver). Nur offline. Bekannte Mängel: begrenzte Auflösungen im Vollbild, schwarze Balken.
- Ungeprüft: Speicherbedarf und Steam Cloud von Elden Ring.

**Signieren**
- Developer ID und Notarisierung brauchen das Apple Developer Program. Zwei Projekte nennen 99 Dollar pro Jahr. Entscheid offen (O6).

**Datenordner (Vorschlag, nicht bestätigt)**
- `~/Library/Application Support/Torkel/` mit `builds/runtime/`, `builds/d3dmetal/`, `environments/steam/`, `cache/`, `logs/`, `config.ini`.

**Spec Kit**
- Geprüfter Stand: `github/spec-kit` 1.5.1, Commit 571736d. Integration für Claude Code heisst `claude`.
- Prüfbefehle: `specify version`, `specify check`.
- Einbau in ein bestehendes Repo: `specify init --here --force --integration claude` (vorher sauberer Git-Stand).
- Befehle: `/speckit-constitution`, `/speckit-specify`, `/speckit-clarify`, `/speckit-plan`, `/speckit-checklist`, `/speckit-tasks`, `/speckit-analyze`, `/speckit-implement`, `/speckit-converge`.

**Technik-Evaluation, Version 0.3 (gültig)**
Vier Wege:
- A: Python-Fork von ProtonUp-Qt, Swift-Fenster später.
- B: Rust-Kern als Fork von `libprotonup`, Fenster in Swift, Verbindung über ein eigenes Programm mit JSON.
- C: Alles in Swift, aufgebaut auf WhiskyKit (Kern von Whisky, GPL-3.0).
- D: Alles in Rust, Fenster mit `iced` wie `protonup-rsui`.

Gewichte (Vorschlag von Claude, Summe 100) und Noten 1 bis 5:

| Kriterium | Gewicht | A | B | C | D |
|---|---|---|---|---|---|
| K1 Fertige Mac-App | 20 | 2 | 4 | 5 | 3 |
| K2 Weg zur ersten nutzbaren Version | 10 | 3,8 | 3,4 | 4,8 | 3,7 |
| K3 Vorlagen und übernehmbarer Code | 10 | 3,7 | 3,5 | 4,4 | 3,7 |
| K4 Verständlichkeit für Max | 15 | 3,8 | 2,4 | 1,0 | 3,0 |
| K5 Fehler früh erkennen | 15 | 2,1 | 4,2 | 4,0 | 5,0 |
| K6 Einfachheit des Gesamtsystems | 10 | 2 | 3 | 5 | 5 |
| K7 Abhängigkeiten | 5 | 3 | 1 | 4 | 1 |
| K8 Mehrwert über das Fenster hinaus | 15 | 2 | 5 | 3 | 4 |

- Ergebnis von 500: **C 382, D 368, B 358, A 268.**
- A ist in allen 15 Rechnungen Letzter. C ist in 11 von 14 Gegenproben Erster, D in 2, B in 1 (Mehrwert doppelt: B 376, D 373, C 371, A 259).
- Zufallsproben, je 100'000 Durchläufe, Startwert 20261225: Gewichte um bis zu 50 Prozent und Noten um bis zu eine halbe Note verändert: C Erster in 70,7 Prozent, D 23,1, B 6,2, A 0,0.
- B liegt vor C, wenn «Mehrwert» 28 statt 15 zählt (ein Viertel der Wertung), oder wenn «Verständlichkeit» 33 statt 15 zählt, oder wenn beide je 23 zählen.
- Deckung der 16 Aufgaben durch vorhandenen Code: erste nutzbare Version (höchstens 39): A 32, B 28, C 37, D 31. Alle Aufgaben (höchstens 48): A 38, B 36, C 41, D 38.
- Empfehlung von Claude: C bei den bisherigen Gewichten. B, wenn Max Mehrwert und Rust höher gewichtet. A nicht. B und D haben denselben Kern, das Fenster lässt sich später wählen.
- Max hat gesagt: "Also ich finde die idee von einem rust kern und swift ui eigentlich gut". Entschieden hat er noch nicht.
- Alle Einzelheiten, Regeln und Risiken: `claude/torkel/09-technik-evaluation.md`.

**Messwerte der Ausgangsprojekte (Auszug)**

| Projekt | Stand (Commit, Datum) | Kennzahlen |
|---|---|---|
| `DavidoTek/ProtonUp-Qt` (Python, GPL-3.0-only) | c24d7d4, 10.12.2026, v2.16.0 | 789 Änderungen, 47 Autoren, 70 Testfunktionen, 8'074 Zeilen Python, nie auf macOS gestartet |
| `auyer/Protonup-rs` mit `libprotonup` (Rust, GPL-3.0) | b0e03e4, 09.12.2026, 1.0.0-rc4 | 514 Änderungen, 20 Autoren, 4'095 Zeilen (2'086 ohne Tests), 19 direkte Pakete, 140 samt indirekten für den Mac, Test unter Linux: 70 bestanden, 0 gescheitert, 2 übersprungen, nie für den Mac gebaut |
| `frankea/Whisky` mit WhiskyKit (Swift, GPL-3.0) | 3f13a4b, 15.12.2026, App 3.10.6 | 1'225 Änderungen, 55 Autoren, WhiskyKit 48'797 Zeilen, 2'932 Testfunktionen, ein fremdes Paket, macOS 15, Swift 6.0 |
| `praevit/vinter` (Rust, GPL-3.0) | e8f264c, 25.10.2026, 0.1.12 | 124 Änderungen eines Autors in zwölf Tagen, seither keine, Mac-Aufgaben 8'506 Zeilen, 232 Testfunktionen |
| `mont127/MacNdCheese` (Swift und Python, Apache-2.0) | 73a25d1, 01.12.2026 | Python-Kern 11'737 Zeilen in einer Datei |
| `JellyBean47/wyn` (Swift, GPL-3.0 oder neuer) | e031e79, 05.10.2026 | 33'564 Zeilen, 402 Testfunktionen, signiert und notarisiert |
| `98przem/mist` (Swift, MIT) | 479b679, 13.07.2026 | eine Datei, 8'660 Zeilen, kein Steam-Client |
| `github/spec-kit` | 571736d, Stand 1.5.1 | siehe oben |

**Was in der alten Arbeitsumgebung nicht ging**
- Mac war nie mit dem Chat verbunden. Nichts wurde am Mac geprüft.
- Kein Swift vorhanden. Bau von `libprotonup` für den Mac nicht möglich (Werkzeug liess sich nicht laden).
- Zwei Testläufe hat eine automatische Sicherheitsprüfung nicht zugelassen: Bau und Test des Rust-Kerns von Vinter, Installation der Pakete und Test von ProtonUp-Qt. Beides ist ungeprüft.

## 9. People, terms & names
- **People:** Max Rufener: Auftraggeber, Entscheider, Abnehmer, Tester am Mac. Claude: Projektführung, Anforderungen, Architektur, Entwicklung mit Agents (Vorschlag).
- **Terms & nicknames:**
  - Torkel = Name der App (alte Weinpresse).
  - ProtonUp-Qt («proton-QT», «protonqt») = Linux-Werkzeug, das Proton- und Wine-Versionen verwaltet. Vorbild für Torkel.
  - Wine = übersetzt Windows-Aufrufe direkt auf macOS. Keine virtuelle Maschine.
  - Laufzeit = fertig gebaute Wine-Variante auf Basis von CrossOver.
  - D3DMetal = Apples Übersetzer von DirectX 11 und 12 auf Metal, Teil des Game Porting Toolkit (GPTK).
  - Apples Datei = die Datei des Game Porting Toolkit, die der Nutzer selbst bei Apple lädt.
  - DXMT = freier Übersetzer von DirectX 10 und 11 auf Metal.
  - MSync, ESync = Wine-Einstellungen für schnellere Synchronisation. MSync ist die Mac-Variante.
  - Windows-Umgebung (Wine-Prefix) = Ordner, der für Windows-Programme das Laufwerk C: darstellt.
  - Rosetta 2 = Apples Übersetzer für Intel-Programme auf Apple Silicon.
  - Easy Anti-Cheat (EAC) = Schutzsoftware, die Elden Ring für Online-Funktionen verlangt.
  - WhiskyKit = Kern der App Whisky als eigenes Swift-Paket.
  - `libprotonup` = ProtonUp in Rust (Bibliothek im Projekt `Protonup-rs`).
  - Machbarkeitsnachweis = Prüfung nach D-27 vor M1, ohne Torkel.
  - Praxisproben = zwei kurze Bau- und Testläufe am Mac (AP-0.6).
  - M1 bis M5 = Meilensteine: Durchführungsfreigabe, Freigabe Realisierung, Vorabnahme, Abnahme, Projektabschluss.
  - I0 bis I4 = Inkremente: Machbarkeitsnachweis, Ein Klick bis Steam, Build-Verwaltung, Renderer und Komfort, Veröffentlichung.
- **Names in use:**
  - claude.ai-Projekt: **Development**. Dokumente unter `claude/torkel/`.
  - Kennungen: Z-1 bis Z-6 (Ziele), UC-1 bis UC-11, FA-01 bis FA-41, QA-01 bis QA-09, RB-01 bis RB-13, TF-01 bis TF-24, R-01 bis R-11, D-01 bis D-29, O1 bis O26, AP-0.1 bis AP-4.1, L-A01 bis L-I06, ADR-1 bis ADR-11.
  - Spec-Kit-Features: 001 macOS-Basis, 002 Ein-Klick-Steam, 003 Build-Verwaltung, 004 Renderer und DXMT, 005 Komfort, 006 Release.
  - Knöpfe und Felder: «Installieren für», «Windows-Steam», «Einrichten», «Steam starten», «Steam beenden».
  - Plugin: active-memory mit `/amcheckpoint`, `/amhandoff`, `/amcodeword`.

## 10. Work state
| Item | Status | Version / location | Notes |
|---|---|---|---|
| `01-projektmanagement.md` | aktuell | 0.4, `claude/torkel/` | Auftrag, Studie, Phasen, Arbeitspakete, Risiken, Entscheide D-01 bis D-29, offene Punkte bis O26 |
| `02-loesungsanforderungen.md` | Entwurf | 0.3 | Für den Python-Fork geschrieben (RB-02, RB-03, Glossar «Plugin»). Nach O24 anpassen. 19 Anforderungen sind nur Vorschläge. |
| `03-systemarchitektur.md` | Entwurf, überholt in Teilen | 0.3 | Bausteine B1 bis B10 gelten nur für Weg A. Hinweis steht im Dokument. Nach O24 neu fassen. |
| `04-testkonzept.md` | Entwurf | 0.3 | Testfälle TF-01 bis TF-24 gelten. Die Teststufe «pytest» gilt nur für Weg A. |
| `05-speckit-und-umsetzungsplan.md` | Entwurf | 0.3 | Schritte 1 bis 4 gelten. Schritte 5 und 6 gehen vom Fork von ProtonUp-Qt aus. Hinweis steht im Dokument. |
| `06-specs-entwurf.md` | Entwurf | 0.3 | Verfassung mit 10 Grundsätzen. Feature 002 gilt unabhängig von der Technik. Feature 001 und Grundsatz 8 gehen vom Fork aus. |
| `07-lueckenanalyse.md` | aktuell | 0.1 | 79 Lücken, Stand nach Recherche in Abschnitt 5 |
| `08-rechercheergebnisse.md` | aktuell | 0.1 | Rechercheergebnisse mit Quellen |
| `09-technik-evaluation.md` | aktuell | 0.3 | Vertiefte Evaluation. Entscheid von Max steht aus. |
| `nutzwert.py` | aktuell | `claude/torkel/` | Rechenskript zur Evaluation 0.3. Mit `python3 nutzwert.py` nachrechenbar. |
| `handoff-torkel.md` | aktuell | `claude/torkel/` und als Datei | diese Übergabe |
| `torkel-uebergabe.zip` | aktuell | Datei | Alle elf Dateien aus `claude/torkel/`, zum Entpacken im Projektordner |
| Code | nicht begonnen | – | Keine Zeile Code, kein Repo |
| Mac | nie verbunden | – | Alle Punkte «prüfen am Mac» sind offen |
| Geklonte Quelltexte | nicht übertragbar | alte Arbeitsumgebung | Bei Bedarf am Mac neu klonen, Commits stehen in Abschnitt 8 |
| Smarthome und Apple-Kurzbefehle | abgeschlossen | – | Früheres Thema im selben Chat, nicht Teil dieser Übergabe |

Zugriff auf die Projektdokumente: Im claude.ai-Projekt «Development» mit dem Projects-Werkzeug lesen (`project_read`, Pfad zum Beispiel `claude/torkel/01-projektmanagement.md`). Änderungen dort mit `project_write` als gezielte Ersetzungen.

Lokale Kopie: Das Zip `torkel-uebergabe.zip` enthält dieselben elf Dateien mit Stand 25.12.2026. Im Projektordner entpackt liegen sie unter `claude/torkel/`. Ist das claude.ai-Projekt nicht erreichbar, mit der lokalen Kopie arbeiten.

## 11. Next steps
1. **Next action:** Ist-Aufnahme am Mac (AP-0.2, klärt O1 und O19). Host: Mac von Max. Benutzer: sein eigener, nicht root. Nur lesende Befehle, einzeln und mit Fazit nach jedem: `sw_vers`, `uname -m`, `/usr/bin/arch -x86_64 /usr/bin/true && echo "Rosetta 2 vorhanden" || echo "Rosetta 2 fehlt"`, `df -h ~`, `specify version`, `specify check`, `swift --version`, `cargo --version`. Erwartet: macOS-Version, `arm64`, Rosetta 2 vorhanden oder nicht, freier Speicher, Version von Spec Kit, Version von Swift, Rust vorhanden oder nicht. Die Befehle sind nicht am Mac geprüft. Ergebnis in `01-projektmanagement.md` bei O1 und O19 eintragen.
2. Technik-Entscheid O24: Ergebnis der Evaluation 0.3 in wenigen Zeilen ohne Tabelle erklären, Antwort beenden. Nach «weiter» die Auswahl stellen: B, C, D, A oder «noch nicht entscheiden».
3. D-24 bestätigen lassen und O23 klären (Prüfweg: App Whisky oder von Hand im Terminal; Claude hält Whisky für besser, Max hat noch nicht gewählt).
4. Machbarkeitsnachweis nach D-27 (AP-0.3): App Whisky installieren, Max lädt Apples Datei selbst und wählt sie aus, Windows-Steam starten, Max meldet sich selbst an, ein Spiel 30 Minuten spielen (Elden Ring zuerst, offline), natives Steam danach prüfen. Liefert O4, O10, O11, O12, O14, O22.
5. Praxisproben AP-0.6 (O26), Befehle in `09-technik-evaluation.md`, Abschnitt 14: `libprotonup` am Mac bauen und testen (Wege B und D), WhiskyKit am Mac bauen und testen (Weg C).
6. Nach dem Technik-Entscheid: D-02 ersetzen, Dokumente 02 bis 06 anpassen.
7. Themen 4 bis 7 der Durchsicht klären (siehe Abschnitt 12), jeweils erst erklären, dann Auswahl.
8. Durchführungsfreigabe M1 durch Max. Danach: Repo anlegen, Spec Kit einbauen, Verfassung mit `/speckit-constitution`, Feature 001 und 002 mit `/speckit-specify` und `/speckit-clarify`, dann je Feature Plan, Prüfliste, Aufgaben, Konsistenz, Umsetzung, Abgleich. Max prüft jedes Ergebnis.

## 12. Open questions ⚠️
Wichtig: Diese Punkte nicht alle auf einmal fragen. Reihenfolge nach Abschnitt 11. Immer erst erklären, dann die Auswahl stellen (Regeln 5 und 6). In der ersten Antwort nur auf O24 hinweisen.
- **O24 Technik:** A Python-Fork, B Rust-Kern mit Swift-Fenster, C Swift auf WhiskyKit, D alles in Rust. Stand siehe Abschnitt 8. Entscheid Max.
- **O23 Prüfweg für den Machbarkeitsnachweis:** App Whisky oder von Hand im Terminal. Dazu D-24 bestätigen.
- **Leitplanken für Agents (Regeln 22 bis 25 in Abschnitt 4):** bestätigen oder ändern.
- **O25:** Projektdokumente als gut lesbare Seite für das Handy aufbereiten: ja oder nein.
- **Thema 4 Organisation:** verfügbare Zeit pro Woche, Team ausser Max, Ort des Repos (O16), Sprache der Dokumente im Repo (O18: Deutsch oder Englisch), Termine (O15).
- **Thema 5 Veröffentlichung:** Apple-Developer-Konto (O6), Weg der Verbreitung (GitHub Releases, Homebrew, Website), Hinweis auf Updates.
- **Thema 6 Produktdetails:** Bestätigung der 19 Anforderungen, die nur Vorschläge sind (in vier Paketen: Sicherheit, Komfort, Aufbau, Tests), Verhältnis zum Ursprungsprojekt ProtonUp-Qt.
- **Thema 7 Erfolg:** messbare Erfolgsstufen der Vision, Zielgruppe.
- Die Themen 4 bis 7 wurden Max im alten Chat erklärt, aber nicht entschieden. Der genaue Wortlaut der damaligen Vorschläge liegt in dieser Datei nicht vor. Deshalb vor der Auswahl noch einmal kurz erklären.
- **O20:** Reihenfolge der Inkremente bestätigen.
- **Am Mac zu prüfen:** O1 (macOS-Version, Rosetta 2), O3 (Pfade des nativen Steam), O4 (Parallelbetrieb), O10 (Offline-Start von Elden Ring), O11 (funktionierende Kombination und Einstellungen), O12 (Messmethode und Mindestwert für «flüssig bei 1080p»), O14 (Verhalten von Steam in Wine), O19 (Spec-Kit-Version), O22 (Laufzeit), O26 (Praxisproben).
- **Noch zu recherchieren:** O9 (Dateinamen und Formate der Releases), O17 (Namensprüfung «Torkel»: bisher nur Websuche, keine Markenprüfung).
- **Zwei angebotene, nicht gewählte Massnahmen zur Evaluation:** Max legt die Gewichte selbst fest. Ein unabhängiger zweiter Prüfer bewertet neu.
- **Zwei blockierte Testläufe** (Vinter, ProtonUp-Qt): nur auf ausdrücklichen Wunsch von Max erneut versuchen.

## 13. Re-attach checklist
- [ ] `handoff-torkel.md`: diese Datei, in den neuen Chat anhängen.
- [ ] Projektdokumente `01` bis `09` unter `claude/torkel/`: nicht anhängen, wenn der neue Chat im claude.ai-Projekt «Development» startet (dann sind sie lesbar) oder wenn das Zip `torkel-uebergabe.zip` im Projektordner entpackt ist (dann liegen sie unter `claude/torkel/`). Sonst aus dem Projekt exportieren und anhängen.
- [ ] Apples Datei des Game Porting Toolkit: nicht anhängen. Max lädt sie für den Machbarkeitsnachweis selbst bei Apple.

---
<sub>Audit: 13/13 sections · 25 rules · 14 corrections · 38 data points · secrets removed: none found · generated by active-memory</sub>
