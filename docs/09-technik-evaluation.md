# Torkel: Evaluation der Technik

Version 0.3, Stand 25.12.2026. Vertiefte Fassung. Sie ersetzt Version 0.2 vollständig. Ohne Tabellen geschrieben, damit sie am Handy lesbar ist.

## 1. Frage

Mit welcher Technik bauen wir Torkel?

## 2. Kurzfassung

- Ergebnis von 500 möglichen Punkten: Weg C 382, Weg D 368, Weg B 358, Weg A 268.
- Weg A (Python) ist in jeder der 15 Rechnungen Letzter.
- B, C und D sind alle machbar. Zwischen ihnen entscheiden die Gewichte, also was Max wichtiger ist.
- C liegt vorn, weil es für die Mac-Aufgaben einen fertigen und getesteten Kern in Swift gibt (WhiskyKit). Version 0.2 hatte das nicht berücksichtigt.
- B gewinnt, sobald «Mehrwert» mindestens ein Viertel der ganzen Wertung ausmacht. Bisher sind es 15 von 100.
- Der Entscheid liegt bei Max (O24).

## 3. Was gegenüber Version 0.2 neu ist

1. Die Ausgangsprojekte sind vermessen: Alter, Aktivität, Autoren, Tests, fremde Pakete.
2. 16 Aufgaben von Torkel sind einzeln geprüft: Wo gibt es dafür schon Code?
3. Die Noten für K2, K3, K4 und K5 werden nach festen Regeln aus Messwerten gerechnet und nicht mehr geschätzt.
4. Die Robustheit ist mit 100'000 Zufallsproben geprüft.
5. Weg C ist genauer gefasst: Er baut auf WhiskyKit auf, statt die Mac-Aufgaben neu zu schreiben.
6. Zu jedem Weg stehen die Risiken und was sich nur am Mac beweisen lässt.

Was davon Tatsache ist und was Urteil:
- Tatsache: alle Zählungen in Abschnitt 5 und die Fundstellen in Abschnitt 6.
- Urteil von Claude: die Einstufung jeder Aufgabe in eine Stufe, die Regeln für die Noten, die Noten für K1, K6, K7 und K8, die Gewichte.

## 4. Die vier Wege

**Weg A: Python-Fork, Swift-Fenster später**
Fork von ProtonUp-Qt. Fenster mit Qt von Anfang an. Später ein Fenster in Swift auf demselben Python-Kern.

**Weg B: Rust-Kern mit Swift-Fenster**
Der Kern ist ein Fork von `libprotonup` und läuft als eigenes Programm, auch im Terminal. Das Fenster in Swift ruft den Kern auf und zeigt dessen Antworten an.

**Weg C: Alles in Swift, auf WhiskyKit aufgebaut**
WhiskyKit ist der Kern der App Whisky, als eigenes Swift-Paket. Torkel übernimmt daraus die Mac-Aufgaben. Die Verwaltung mehrerer Versionen und das Fenster kommen neu dazu. Das ist erlaubt, weil WhiskyKit unter GPL-3.0 steht und Torkel auch.

**Weg D: Alles in Rust**
Kern wie bei B. Das Fenster entsteht mit einem Rust-Baukasten (`iced`), wie bei `protonup-rsui`. Es ist kein Fenster in Apples eigener Technik.

Wichtig: B und D haben denselben Kern. Wer mit dem Rust-Kern beginnt, kann das Fenster später wählen.

## 5. Messwerte der Ausgangsprojekte

Gezählt in den geklonten Quelltexten. «Autoren» zählt auch automatische Konten mit. «Testfunktionen» sind gezählt, nicht ausgeführt, ausser wo es steht.

**ProtonUp-Qt (Python), Ausgang für A**
- Seit August 2021. 789 Änderungen von 47 Autoren. Letzte Änderung 10.12.2026.
- In den letzten 12 Monaten 47 Änderungen, davon 24 vom Hauptautor.
- 70 Testfunktionen.
- Letzte Version 2.16.0 vom 11.10.2026.
- 8'074 Zeilen Python, davon 2'226 für das Fenster.
- Wurde nie auf macOS gestartet. Im Projekt als reines Linux-Programm deklariert.

**libprotonup (Rust), Ausgang für B und D**
- Projekt `Protonup-rs` seit August 2022. 514 Änderungen von 20 Autoren. Letzte Änderung 09.12.2026.
- In den letzten 12 Monaten 279 Änderungen, davon 256 von einer Person.
- 4'095 Zeilen, davon 2'086 ohne Tests. 75 Testfunktionen.
- Von Claude gebaut und getestet unter Linux: 70 bestanden, 0 gescheitert, 2 übersprungen. Dauer 1 Minute 14 Sekunden.
- Das Projekt selbst testet nur unter Linux (12 automatische Abläufe, keiner auf macOS).
- Die Paketliste lässt sich für den Mac auflösen: 140 Pakete samt indirekten, gegenüber 138 unter Linux.
- Im Kern steht keine Weiche für ein Betriebssystem. Die Linux-Pfade stehen fast alle in einer Datei (`apps.rs`, 326 Zeilen).
- Quellen der Werkzeuge stehen in einer Liste (`sources.ron`, 139 Zeilen). Eine neue Quelle ist ein neuer Eintrag.
- Entpackt werden `tar.gz`, `tar.xz` und `tar.zst`. Zip wird nicht unterstützt.
- Das Terminal-Werkzeug `protonup-rs` (1'995 Zeilen) fragt den Nutzer im Dialog. Eine Ausgabe für andere Programme (JSON) gibt es nicht.
- Stand: 1.0.0-rc4 vom 07.12.2026.

**WhiskyKit (Swift), Ausgang für C**
- Projekt Whisky seit März 2023, weitergeführt von frankea. 1'225 Änderungen von 55 Autoren. Letzte Änderung 15.12.2026.
- In den letzten 12 Monaten 503 Änderungen, davon 434 von einer Person.
- WhiskyKit ist ein eigenes Swift-Paket: 48'797 Zeilen in 251 Dateien. Dazu 2'932 Testfunktionen in 258 Dateien.
- Das Projekt testet automatisch auf macOS.
- Ein einziges fremdes Paket (Versionsvergleich). Die Nutzungsstatistik und die Selbstaktualisierung stecken nur in der App von Whisky, nicht in WhiskyKit.
- Verlangt macOS 15 und Swift 6.0.
- Verwaltet genau eine Laufzeit. Mehrere Versionen nebeneinander kennt es nicht.
- 25 Stellen in 21 Dateien nennen die Kennung von Whisky, die meisten für das Protokoll. Der Datenordner richtet sich nach der Kennung der App, die WhiskyKit einbindet.
- App von Whisky: 26'047 Zeilen für das Fenster. Das sind 35 Prozent des Ganzen.

**Vinter (Rust), Vorlage für die Mac-Aufgaben bei B und D**
- 124 Änderungen eines einzigen Autors zwischen 14.10.2026 und 25.10.2026. Seither keine mehr.
- Kern 21'681 Zeilen. Die Mac-Aufgaben darin (Umgebung, Prozesse, Grafik, Laufzeit, Systemprüfung, Steam) umfassen 8'506 Zeilen ohne Tests.
- 232 Testfunktionen.
- Bindet D3DMetal aus der Datei ein, die der Nutzer selbst von Apple hat, und lädt sie nie. Das ist dieselbe Regel wie bei Torkel.
- Lizenz GPL-3.0. Version 0.1.12.

**Kern von MacNCheese (Python), Vorlage für die Mac-Aufgaben bei A**
- Seit 27.02.2026. 767 Änderungen von 10 Autoren. Letzte Änderung 01.12.2026.
- Eine einzige Datei mit 11'737 Zeilen. Eine Datei mit Tests.
- Lizenz Apache-2.0.

**Fenster `protonup-rsui` (Rust), Ausgang für D**
- Seit April 2026. 54 Änderungen. Laut Projekt noch in Arbeit.
- 10'719 Zeilen. Mit dem Fenster steigt die Paketliste für den Mac von 140 auf 339.

**Weitere Swift-Apps als Vorlage**
- Wyn: 222 Änderungen eines Autors, August bis Oktober 2026. 33'564 Zeilen, 402 Testfunktionen. Lädt und installiert den Steam-Installer. Signiert und notarisiert.
- Mist: 89 Änderungen zwischen 04.07.2026 und 13.07.2026. Eine Datei mit 8'660 Zeilen. Baut über ein Makefile mit Apples Befehlszeilen-Werkzeugen, ohne die App Xcode.

**Grösse der beiden Hälften**
Torkel besteht aus zwei Hälften: der Verwaltung (Versionen auflisten, laden, prüfen, entpacken) und den Mac-Aufgaben (Apples Datei, Umgebung, Steam).
- Die Verwaltung braucht in `libprotonup` 2'086 Zeilen.
- Die Mac-Aufgaben brauchen in Vinter 8'506 Zeilen.
- Die Mac-Aufgaben sind also die grössere Hälfte. Sie sind auch die heiklere: Dort liegt das Risiko R-01 (Steam in Wine).

## 6. Die 16 Aufgaben: Wo gibt es schon Code?

Jede Aufgabe ist je Weg in eine Stufe eingeteilt:
- **Stufe 3:** im Ausgangsprojekt vorhanden.
- **Stufe 2:** Code in derselben Sprache in einem anderen Projekt, die Lizenz passt.
- **Stufe 1:** nur als Vorlage in einer anderen Sprache.

Die Aufgaben:
1. Fenster mit Auswahlfeld, Liste und Knöpfen
2. Versionen bei GitHub auflisten
3. Laden mit Fortschritt
4. Prüfsumme prüfen
5. Entpacken und installieren
6. Mehrere Versionen nebeneinander, wechseln, entfernen
7. Apples Datei einbinden (D3DMetal)
8. Voraussetzungen prüfen (Apple Silicon, macOS, Rosetta 2, Speicher)
9. Windows-Umgebung anlegen und einstellen
10. Steam-Installer laden und installieren
11. Steam starten und beenden
12. Einstellungen und Zustand speichern
13. Protokoll
14. Automatische Tests als Grundlage
15. Als Mac-App bauen und signieren
16. Verbindung zwischen Fenster und Kern

**Weg A**
- Stufe 3: Aufgaben 1 bis 6, 12 und 14 (aus ProtonUp-Qt).
- Stufe 2: Aufgaben 7 bis 11 und 16 (aus dem Kern von MacNCheese).
- Stufe 1: Aufgaben 13 und 15.

**Weg B**
- Stufe 3: Aufgaben 2 bis 6 und 14 (aus `libprotonup`).
- Stufe 2: Aufgabe 1 (Swift-Apps), Aufgaben 7 bis 12 (Vinter), Aufgabe 15 (Wyn, Mist).
- Stufe 1: Aufgaben 13 und 16.

**Weg C**
- Stufe 3: Aufgaben 3 bis 5, 7 bis 9, 11 bis 14 (aus WhiskyKit). Aufgabe 16 entfällt und zählt deshalb voll.
- Stufe 2: Aufgabe 1 (App von Whisky, Mist), Aufgabe 10 (Wyn), Aufgabe 15 (Wyn, Mist).
- Stufe 1: Aufgaben 2 und 6. Das ist genau der Teil «wie ProtonUp-Qt».
- Hinweis zu Aufgabe 7: Der Einbau steht in WhiskyKit. Das Öffnen von Apples Datei steht in der App von Whisky.

**Weg D**
- Stufe 3: Aufgaben 1 bis 6 und 14. Aufgabe 16 entfällt und zählt deshalb voll.
- Stufe 2: Aufgaben 7 bis 12 (Vinter).
- Stufe 1: Aufgaben 13 und 15.

**Was das zeigt**
- A, B und D bringen die Verwaltung mit und müssen die Mac-Aufgaben ergänzen.
- C bringt die Mac-Aufgaben mit und muss die Verwaltung ergänzen.
- Für die erste nutzbare Version (Inkrement I1: einrichten, Steam starten, ein Spiel läuft) braucht es die Aufgaben 1, 3 bis 5, 7 bis 14 und 16. Die Aufgaben 2, 6 und 15 kommen erst später.

Deckung in Punkten (Stufe mal Aufgabe, höchstens 3 je Aufgabe):
- Erste nutzbare Version, 13 Aufgaben, höchstens 39: A 32, B 28, C 37, D 31.
- Alle 16 Aufgaben, höchstens 48: A 38, B 36, C 41, D 38.

## 7. Das Raster und die Noten

Acht Kriterien wie in Version 0.2. Die Gewichte sind unverändert und ergeben zusammen 100. Sie sind ein Vorschlag von Claude, abgeleitet aus den Aussagen von Max. Max kann sie ändern. Jede Note geht von 1 bis 5.

**K1 Fertige Mac-App, Gewicht 20**
Raster: 5 ist der Standardweg von Apple ohne Zusatzwerkzeuge. 3 ist möglich mit Zusatzschritten. 1 geht nur mit grossen Zusatzpaketen und bekannten Problemen beim Signieren.
- A: 2. Python muss mit in die App. Solange das Fenster in Qt ist, auch Qt: 116,2 MB als Paket für den Mac. Im Entwicklerforum von Apple berichten Entwickler von Problemen beim Signieren.
- B: 4. Fenster nach Apples Standard. Der Kern ist eine zweite Datei, die mitgeliefert und mitsigniert wird. Im Bereich Wine gibt es dafür noch kein Beispiel.
- C: 5. Standardweg von Apple. Whisky, Wyn und Mist sind so gebaut.
- D: 3. Lässt sich als App verpacken, das Fenster ist aber nicht in Apples Technik gebaut.
- Unverändert gegenüber Version 0.2.

**K2 Weg zur ersten nutzbaren Version, Gewicht 10**
Regel: Note = 1 + 4 mal Anteil der Deckung für die erste nutzbare Version. Abzug von 0,5, wenn das Ausgangsprojekt noch nie auf dem Mac gelaufen ist.
- A: 3,8 (32 von 39, mit Abzug).
- B: 3,4 (28 von 39, mit Abzug).
- C: 4,8 (37 von 39, ohne Abzug).
- D: 3,7 (31 von 39, mit Abzug).
- Version 0.2: A 4, B 3, C 3, D 3.

**K3 Vorlagen und übernehmbarer Code, Gewicht 10**
Regel: Note = 1 + 4 mal Anteil der Deckung für alle 16 Aufgaben. Abzug von 0,5, wenn der Code für die Mac-Aufgaben aus einem Projekt stammt, das jünger als ein Jahr ist.
- A: 3,7 (38 von 48, mit Abzug wegen MacNCheese).
- B: 3,5 (36 von 48, mit Abzug wegen Vinter).
- C: 4,4 (41 von 48, ohne Abzug).
- D: 3,7 (38 von 48, mit Abzug wegen Vinter).
- Version 0.2: A 5, B 4, C 4, D 4.
- K2 und K3 stützen sich auf dieselbe Zählung. Eine Gegenprobe halbiert deshalb beide Gewichte.

**K4 Verständlichkeit für Max, Gewicht 15**
Regel: Python gilt als gut bekannt (5), Rust als Grundkenntnis (3), Swift als neu (1). Neu zählt der Anteil jeder Sprache am Code. Für das Fenster sind 30 Prozent angesetzt. Gemessen sind 28 Prozent bei ProtonUp-Qt und 35 Prozent bei Whisky.
- A: 3,8 (70 Prozent Python, 30 Prozent Swift).
- B: 2,4 (70 Prozent Rust, 30 Prozent Swift).
- C: 1,0 (alles Swift).
- D: 3,0 (alles Rust).
- Version 0.2 zählte nur die Sprache der Logik: A 5, B 3, C 1, D 3.

**K5 Fehler früh erkennen, Gewicht 15**
Regel: Python prüft vor dem Start wenig (2), Swift streng (4), Rust sehr streng (5). Es zählt wieder der Anteil. Abzug von 0,5, wenn Fenster und Kern über eine Verbindung sprechen, die kein Prüfprogramm der Sprache überwacht.
- A: 2,1.
- B: 4,2.
- C: 4,0.
- D: 5,0.
- Version 0.2: A 2, B 5, C 4, D 5.

**K6 Einfachheit des Gesamtsystems, Gewicht 10**
Raster: 5 ist eine Sprache und eine Werkzeugkette. 3 sind zwei Sprachen mit einfacher Verbindung. 1 sind zwei Sprachen mit aufwendiger Brücke und zusätzlichem Packwerkzeug.
- A: 2. B: 3. C: 5. D: 5.
- Unverändert.

**K7 Abhängigkeiten, Gewicht 5**
Raster: 5 ist kein fremdes Paket. 3 sind wenige, unter zehn direkte. 1 sind viele, über fünfzehn direkte.
- A: 3. Zwei bis vier direkte Pakete, darunter das sehr grosse Qt.
- B: 1. 19 direkte Pakete im Kern, 140 samt indirekten.
- C: 4. Zwei direkte: WhiskyKit und dessen Versionsvergleich. In Version 0.2 stand hier 5, weil WhiskyKit noch nicht eingerechnet war.
- D: 1. 27 direkte Pakete, 339 samt indirekten.

**K8 Mehrwert über das Fenster hinaus, Gewicht 15**
Raster: 5 heisst, der Kern ist eigenständig nutzbar, im Terminal und durch andere Programme, auch auf anderen Systemen. 3 heisst eigenständig nutzbar, aber nur auf dem Mac. 1 heisst nur in der App nutzbar. Diese Deutung von «Mehrwert» stammt von Claude.
- A: 2. B: 5. C: 3. D: 4.
- Unverändert.

## 8. Ergebnis

Von 500 möglichen Punkten:

- Weg C, alles in Swift auf WhiskyKit: 382
- Weg D, alles in Rust: 368
- Weg B, Rust-Kern mit Swift-Fenster: 358
- Weg A, Python-Fork: 268

Version 0.2 hatte B 380, C 365, D 365, A 300.

**Warum sich die Reihenfolge verschoben hat**
1. Für Swift gibt es einen fertigen Kern für die Mac-Aufgaben. Das hebt C bei K2 und K3.
2. Bei B ist ein Teil des Codes in Swift, das für Max neu ist. Das senkt B bei K4.
3. Bei B überwacht kein Prüfprogramm die Verbindung zwischen Fenster und Kern. Das senkt B bei K5.
4. Die einzige Rust-Vorlage für die Mac-Aufgaben (Vinter) ist zwei Monate alt und stammt von einer Person. Das senkt B bei K3.

## 9. Gegenproben mit anderen Gewichten und Regeln

- Alle Kriterien gleich: C 390, D 354, B 331, A 279.
- Ohne das Kriterium Mehrwert: C 397, D 363, B 333, A 280.
- Mehrwert doppelt: B 376, D 373, C 371, A 259.
- Fertige Mac-App doppelt: C 402, B 365, D 357, A 257.
- Verständlichkeit doppelt: D 360, C 345, B 342, A 283.
- Einfachheit und Abhängigkeiten doppelt: C 393, D 368, B 341, A 263.
- Fehler früh erkennen doppelt: D 386, C 384, B 366, A 260.
- K2 und K3 je halbiert: C 373, D 369, B 359, A 256.
- Bei K4 zählt nur die Sprache der Logik: C 382, D 368, B 367, A 286.
- Bei K5 kein Abzug für die Verbindung: C 382, D 368, B 365, A 275.
- Beide Regeln zugunsten von B: C 382, B 374, D 368, A 293.
- C als Neubau ohne WhiskyKit: C 369, D 368, B 358, A 268.
- Fensteranteil 10 Prozent statt 30: C 382, D 368, B 367, A 274.
- Fensteranteil 35 Prozent statt 30: C 382, D 368, B 355, A 266.

**Lesart**
- A ist in allen 14 Rechnungen Letzter.
- C ist in 11 von 14 Rechnungen Erster, D in 2, B in 1.
- B gewinnt, wenn Mehrwert doppelt zählt. D gewinnt, wenn Verständlichkeit oder frühe Fehlererkennung doppelt zählen.

## 10. Zufallsproben

Je 100'000 Durchläufe. In jedem Durchlauf werden die Gewichte und die Noten zufällig verändert. Gezählt wird, wer Erster wird.

- Gewichte um bis zu 50 Prozent verändert, Noten um bis zu eine halbe Note: C 70,7 Prozent, D 23,1, B 6,2, A 0,0. A ist in 100 Prozent Letzter.
- Gewichte völlig frei, Noten fest: C 72,5 Prozent, D 20,2, B 5,7, A 1,6.
- Gewichte völlig frei, Noten um bis zu eine halbe Note: C 71,5 Prozent, D 20,3, B 6,3, A 1,9.
- Gewichte um bis zu 50 Prozent, Noten um bis zu eine ganze Note: C 56,6 Prozent, D 27,9, B 15,5, A 0,0.

B liegt je nach Probe in 12 bis 24 Prozent der Durchläufe vor C.

## 11. Ab wann B vor C liegt

- Wenn «Mehrwert» 28 statt 15 zählt und der Rest gleich bleibt. Das ist ein Viertel der ganzen Wertung.
- Oder wenn «Verständlichkeit für Max» 33 statt 15 zählt. Das sind 28 Prozent der ganzen Wertung.
- Oder wenn beide zusammen von je 15 auf je 23 steigen.

## 12. Risiken je Weg

**Weg A**
- Signieren einer Python-App ist laut Berichten heikel.
- ProtonUp-Qt lief nie auf macOS. Zwei grosse Dateien (`util.py`, `pupgui2.py`) sind mit Linux-Teilen verflochten.
- Python prüft vor dem Start wenig. Der Code stammt von KI-Agents.

**Weg B**
- Die Mac-Aufgaben müssen in Rust neu entstehen. Das ist die grössere und heiklere Hälfte.
- Die einzige Rust-Vorlage dafür ist jung und ungeprüft. Ihre Tests konnte Claude nicht ausführen.
- `libprotonup` wurde nie für den Mac gebaut.
- Zwei Sprachen und eine Verbindung dazwischen. Ein Beispiel im Bereich Wine fehlt.
- 140 fremde Pakete müssen geprüft und aktuell gehalten werden.
- 256 von 279 Änderungen des letzten Jahres stammen von einer Person.

**Weg C**
- Swift ist für Max neu.
- WhiskyKit ist gross (48'797 Zeilen) und für Whisky gemacht. Ob es sich in einer fremden App sauber nutzen lässt, ist nicht bewiesen.
- 434 von 503 Änderungen des letzten Jahres stammen von einer Person.
- Torkel wäre an die Laufzeit von Whisky und an macOS 15 gebunden.
- Der Teil «wie ProtonUp-Qt» (mehrere Versionen verwalten) muss neu entstehen.
- Weniger Mehrwert: Der Kern läuft nur auf dem Mac.

**Weg D**
- Kein Fenster in Apples eigener Technik.
- Das Rust-Fenster ist noch in Arbeit und lief nie auf macOS.
- 339 fremde Pakete.
- Für das Verpacken und Signieren fehlt eine Vorlage.
- Dazu alle Risiken des Kerns von B.

## 13. Was hier nicht bewiesen werden konnte

- Ob `libprotonup` auf dem Mac baut. Das Werkzeug dafür liess sich in dieser Arbeitsumgebung nicht laden.
- Ob WhiskyKit baut und seine Tests besteht. Swift gibt es in dieser Arbeitsumgebung nicht.
- Ob die Tests von Vinter und von ProtonUp-Qt bestehen. Eine automatische Sicherheitsprüfung dieser Arbeitsumgebung hat beide Testläufe nicht zugelassen.
- Wie viel Arbeit jeder Weg in Tagen bedeutet. Eine ehrliche Schätzung ist erst nach dem Machbarkeitsnachweis möglich.
- Ob Steam in Wine auf dem Mac von Max zuverlässig läuft. Das hängt nicht von der Sprache ab.

## 14. Praxisproben am Mac

Zwei kurze Proben. Die Befehle sind nicht am Mac geprüft. Nichts davon braucht Administratorrechte.

**Probe Rust, für B und D**
- Wo: Mac, eigener Benutzer, in einem leeren Arbeitsordner.
- Warum: zeigen, ob `libprotonup` auf dem Mac baut und seine Tests besteht.
- Was: `git clone https://github.com/auyer/Protonup-rs.git`, dann `cd Protonup-rs`, dann `git checkout b0e03e4`, dann `cargo test -p libprotonup --lib`.
- Erwartet: wie unter Linux «70 passed; 0 failed; 2 ignored». Dann läuft die Basis auf dem Mac.
- Voraussetzung: Rust ist installiert (`cargo --version`). Fehlt es, wird es nur mit Freigabe von Max installiert.

**Probe Swift, für C**
- Wo: Mac, eigener Benutzer, in einem leeren Arbeitsordner.
- Warum: zeigen, ob WhiskyKit baut und seine Tests besteht.
- Was: `git clone https://github.com/frankea/Whisky.git`, dann `cd Whisky`, dann `git checkout 3f13a4b`, dann `cd WhiskyKit`, dann `swift build`, dann `swift test`.
- Erwartet: Bau ohne Fehler, Tests bestanden.
- Voraussetzung: Swift 6.0 oder neuer (`swift --version`) und macOS 15.
- Danach: ein Miniprogramm, das WhiskyKit einbindet und in einem eigenen Ordner arbeitet. Das zeigt, ob WhiskyKit ausserhalb von Whisky nutzbar ist.

Der Machbarkeitsnachweis mit der App Whisky (D-24, D-27) prüft nebenbei auch WhiskyKit: Läuft dort Steam und ein Spiel, ist der Kern von Weg C auf dem Mac von Max bewiesen.

## 15. Empfehlung von Claude

- Mit den bisherigen Gewichten: Weg C.
- Wenn Max Mehrwert und Rust höher gewichtet als bisher, also Mehrwert mit mindestens einem Viertel: Weg B.
- Wer B wählt, beginnt mit dem Rust-Kern. Das Fenster (Swift wie bei B oder Rust wie bei D) lässt sich später festlegen.
- Weg A ist nicht zu empfehlen.

Die Empfehlung hat sich mit jeder Fassung geändert (0.1: C, 0.2: B, 0.3: C bei den bisherigen Gewichten). Der Grund: B und C liegen nah beieinander, und jede Vertiefung verschiebt wenige Punkte. Sicher ist nur: A scheidet aus, und zwischen B und C entscheidet die Gewichtung von Max, nicht ein fehlender Messwert.

## 16. Folgen eines Entscheids

- **Bei B oder D:** D-02 (Fork von ProtonUp-Qt) wird ersetzt durch «Fork von `libprotonup`». Die Lizenz bleibt GPL-3.0.
- **Bei C:** D-02 wird ersetzt durch «Swift-App auf Basis von WhiskyKit». Die Lizenz ist GPL-3.0, weil WhiskyKit darunter steht. Die Laufzeit ist dann die von Whisky (betrifft O22). Mindestversion ist macOS 15 (betrifft O1).
- **Bei A:** D-02 bleibt.
- In jedem Fall werden die Dokumente 02 bis 06 angepasst, vor allem die Systemarchitektur. Sie sind heute für den Python-Fork geschrieben.

## 17. Machbarkeit in Swift, Aufgabe für Aufgabe

Geprüft in den Quelltexten von Whisky, Wyn, Mist und MacNCheese. Das gilt für Weg C ganz und für Weg B beim Fenster.

1. Fenster mit Auswahlfeld, Liste und Knöpfen: SwiftUI von Apple. Whisky, Mist, MacNCheese.
2. Versionen bei GitHub abfragen: URLSession und JSONDecoder von Apple. In den Swift-Apps nur für eine einzige Laufzeit umgesetzt.
3. Grosse Dateien laden, mit Fortschritt und Wiederaufnahme: URLSession. Whisky.
4. Prüfsumme prüfen: CryptoKit von Apple. Whisky, Wyn, Mist.
5. Archive entpacken: das Programm `tar`, das zu macOS gehört. Whisky, Wyn, Mist.
6. Apples Datei öffnen und D3DMetal herauskopieren: das Programm `hdiutil`, das zu macOS gehört. Whisky, Wyn, Mist, MacNCheese.
7. Windows-Umgebung anlegen, Wine und Steam starten und beenden: `Process` von Apple. Whisky, Wyn, Mist.
8. Dateien und Ordner verwalten, Isolation prüfen: FileManager von Apple. Alle vier.
9. Einstellungen und Zustand speichern: Codable mit JSON von Apple. Whisky, Wyn.
10. Protokoll: Logger von Apple. Whisky.
11. Voraussetzungen prüfen, Rosetta 2 installieren: Whisky macht das beim ersten Start.
12. Tests: XCTest und Swift Testing von Apple. Whisky hat Tests in 258 Dateien, Wyn in 43.
13. Übersetzungen: String Catalogs von Apple. Whisky.
14. Signieren und Notarisieren: `codesign` und `notarytool` von Apple. Wyn liefert eine notarisierte App.
15. Bauen per Befehl, ohne Xcode zu öffnen: Mist mit einem Makefile, MacNCheese und Wyn mit `Package.swift`.
16. Selbstaktualisierung, später: Sparkle, ein fremdes Paket. Whisky.

Jede Aufgabe ist in Swift lösbar und in mindestens einer bestehenden App gelöst.

## 18. Abhängigkeiten im Detail

**Swift**
- WhiskyKit: ein fremdes Paket (Versionsvergleich).
- App von Whisky: dazu Selbstaktualisierung, Befehle im Terminal, Nutzungsstatistik.
- Wyn: drei. Mist: keines. Oberfläche von MacNCheese: keines.

**Python**
- ProtonUp-Qt nennt acht Pakete. Vier fallen mit den Linux-Teilen weg: `vdf`, `steam`, `pyxdg`, `inputs`.
- Nötig bleiben PySide6 (Qt) und `requests`. `zstandard` und `PyYAML` werden in je einer Datei genutzt.
- Die Paketliste führt insgesamt 31 Pakete.
- Qt für den Mac (PySide6-Essentials 6.12.1): 116,2 MB.
- Der Kern von MacNCheese nutzt nur die Standardbibliothek von Python.

**Rust**
- `libprotonup`: 19 direkte Pakete, darunter `reqwest`, `tokio`, `serde`, `sha2` und Pakete zum Entpacken. Für den Mac 140 Pakete samt indirekten.
- Drei davon enthalten Code in C und brauchen beim Bauen Apples Entwicklerwerkzeuge: Verschlüsselung, `xz` und `zstd`.
- Fenster `protonup-rsui`: 8 weitere direkte Pakete, zusammen 339 samt indirekten.
- Das ganze Projekt `Protonup-rs`: 638 Pakete in der Paketliste.
- Kern von Vinter: 26 direkte Pakete.
- Die Brücke UniFFI (MPL-2.0, Stand 0.33.0) wäre nur nötig, wenn das Swift-Fenster den Kern nicht als Programm aufruft.

## 19. Beispiele für einen Kern mit Swift-Fenster

**Gross und professionell**
- Element X für das iPhone: Chat-App mit Fenster in SwiftUI auf einem Rust-Kern (`matrix-rust-sdk`).
- Firefox für das iPhone: Mozilla bindet Rust-Teile über UniFFI in die Swift-App ein.
- Ghostty: Terminal mit Swift-Fenster auf einem eigenen Kern. Der Kern ist dort in Zig geschrieben, nicht in Rust. Der Aufbau ist derselbe.

**Mac-Apps mit Rust-Kern und Swift-Fenster**
- Yenpo: Das SwiftUI-Fenster spricht mit einem eigenen Rust-Programm im Hintergrund. Genau diese Verbindung wäre für Torkel bei Weg B vorgesehen.
- Krust und SnippetCraft: Rust-Kern mit Fenster in Swift.
Das sind kleine Projekte einzelner Entwickler. Ihre Qualität ist nicht geprüft.

**Im Bereich Wine auf dem Mac**
- Vinter: Rust-Kern mit eigenem Terminal-Werkzeug. Das Fenster ist in Web-Technik gebaut (Tauri), nicht in Swift.
- Ein Projekt mit Rust-Kern und Swift-Fenster für Wine wurde nicht gefunden.

## 20. Quellen

- `frankea/Whisky`, Commit 3f13a4b, 15.12.2026
- `JellyBean47/wyn`, Commit e031e79, 05.10.2026
- `98przem/mist`, Commit 479b679, 13.07.2026
- `mont127/MacNdCheese`, Commit 73a25d1, 01.12.2026
- `DavidoTek/ProtonUp-Qt`, Commit c24d7d4, 10.12.2026
- `auyer/Protonup-rs` mit `libprotonup` 1.0.0-rc4, Commit b0e03e4, 09.12.2026
- `praevit/vinter`, Commit e8f264c, 25.10.2026
- `mozilla/uniffi-rs`, Commit 3c41e07, 23.12.2026
- Paketverzeichnis PyPI, Angabe zu PySide6-Essentials 6.12.1, gelesen am 25.12.2026
- Entwicklerforum von Apple, Beiträge zum Signieren von Python-Apps: https://developer.apple.com/forums/thread/779961 und https://developer.apple.com/forums/thread/725061
- Rechnung: Skript `nutzwert.py` von Claude, Zufallsproben mit festem Startwert 20261225
