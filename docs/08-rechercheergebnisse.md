# Torkel: Rechercheergebnisse

Version 0.2, Stand 25.12.2026. Neu in 0.2: Abschnitt 11 (zweite Recherche am Mac). Alles hier stammt aus Quelltexten und Dokumenten, die ich gelesen habe. Zu jeder Quelle stehen Stand und Datum. Was am Mac noch zu prüfen ist, ist ausdrücklich vermerkt.

## 1. Die drei Bausteine

Damit ein Windows-Spiel aus Steam auf dem Mac startet, braucht es:

1. **Wine:** führt Windows-Programme auf dem Mac aus.
2. **Einen Grafik-Übersetzer:** übersetzt die Grafikbefehle des Spiels (DirectX) in die Grafiksprache des Macs (Metal).
3. **Windows-Steam:** läuft in Wine und startet das Spiel.

## 2. Wine: Es braucht eine besondere Variante

**Befund:** Apples Grafik-Übersetzer D3DMetal arbeitet nur mit einer Wine-Variante zusammen, die auf dem Quelltext von CrossOver beruht (kurz «winecx»). Das normale Wine kann D3DMetal nicht nutzen.

Belege:
- Whisky (Dokument `docs/DEPENDENCIES.md`): Die aktuelle Laufzeit nutzt Wine 11.19 auf Basis von CrossOver und ist «GPTK-fähig». Die ältere Laufzeit auf Basis des normalen Wine 11.0 von Gcenx «kann D3DMetal nicht ausführen» und kennt weder MSync noch ESync.
- Wyn (Dokument `Documentation/user/game-host.md`): D3DMetal braucht ein Wine mit einer bestimmten Einbindung aus dem CrossOver-Quelltext.
- Gcenx/macOS_Wine_builds (README): normales Wine von WineHQ, für 32- und 64-Bit-Programme, ohne Hinweis auf D3DMetal.

**Folge für Torkel:** Meine frühere Planung mit `Gcenx/macOS_Wine_builds` als Quelle war für D3DMetal falsch. Entscheid von Max: eine fertig gebaute CrossOver-basierte Variante übernehmen.

Kandidaten, am Mac zu prüfen:
- **Laufzeit von Whisky** (`Libraries.tar.gz`, Version 4.8.11): Wine 11.19 auf CrossOver-Basis, MSync eingeschaltet, DXVK 1.10.3, DXMT 0.80, MoltenVK 1.4.2, Korrekturen für Steam. Verlangt macOS 15. Etwa 480 MB.
- **Engines von Sikarugir** (`EngineList.txt`): WS12WineSikarugir11.0_2, WS12WineSikarugir10.0_8, WS12WineCX24.0.7_7, WS12WineCX23.7.1_4.

Begriffe:
- **MSync und ESync:** Wine-Einstellungen, die Spiele schneller und stabiler machen. MSync ist die Mac-Variante.
- **DXMT:** freier Grafik-Übersetzer für DirectX 10 und 11.
- **DXVK mit MoltenVK:** weiterer Weg für DirectX 10 und 11.

## 3. D3DMetal: Der Nutzer liefert Apples Datei

**Befund:** D3DMetal ist Teil von Apples Game Porting Toolkit. Die sorgfältigen Projekte laden es nicht automatisch.

- Whisky: Der Nutzer lädt Apples Datei bei Apple und wählt sie in den Einstellungen aus. Die App baut D3DMetal daraus ein. In der Laufzeit ist D3DMetal «nicht gebündelt».
- Wyn: lädt Apples Paket weder von Apple noch von fremden Quellen und legt es nie ins Repo.
- Apples Lizenz (von mir gelesen, Fassung vom 17.08.2023): Nutzung zum Entwickeln, Testen oder Evaluieren von Spielen. Weitergabe nur nicht-kommerziell und unverändert.
- Wyn hält nach eigener Prüfung der Lizenztexte fest: Ob die Nutzung als allgemeiner Spielestarter für Endnutzer unter die Lizenz fällt, ist nicht geklärt.

**Entscheid von Max:** Der Nutzer lädt Apples Datei selbst und wählt sie in Torkel aus. Torkel lädt D3DMetal nie selbst.

Bezug: Apples Entwicklerseite zum Game Porting Toolkit, mit kostenloser Apple-ID.

## 4. Steam in Wine ist heikel

**Befund:** Der Steam-Client läuft in Wine nicht von selbst zuverlässig.

- Whisky: Das Änderungsprotokoll enthält viele Korrekturen nur für Steam. Die Laufzeit trägt eigene Anpassungen für Steam.
- Wyn: Je nach Bauweise von Wine bleibt die Steam-Anmeldung hängen. Vor Steam muss ein Zusatzpaket (Wine Mono) installiert werden.
- Mist verzichtet ganz auf den Steam-Client und begründet das mit schwarzen Fenstern und Abstürzen der Steam-Oberfläche in Wine.

**Folge für Torkel:** Das Risiko R-01 ist real. Eine fertige Laufzeit mit Steam-Korrekturen senkt es. Geprüft wird es am Mac.

## 5. Vergleichbare Apps

Keine dieser Apps ist ein Verwalter wie ProtonUp-Qt. Sie zeigen aber, wie die Bausteine zusammengesetzt werden.

| App | Lizenz | Bauweise | Was sie tut | Stand |
|---|---|---|---|---|
| Whisky (weitergeführt von frankea) | GPL-3.0 | Swift | Windows-Umgebungen, Steam, Epic und weitere Launcher, D3DMetal per Dateiauswahl, Diagnose | 15.12.2026 |
| Wyn | GPL-3.0 oder neuer | Swift | Steam einrichten und starten, D3DMetal freiwillig, signiert und notarisiert | 05.10.2026 |
| MacNCheese | Apache-2.0 | Swift-Oberfläche, Python im Hintergrund | Einrichtung mit einem Klick, Steam und Epic | 01.12.2026 |
| Mist | MIT | Swift | Lädt Steam-Spiele ohne Steam-Client | 13.07.2026 |
| CrossOver | kommerziell | – | Fertiges Produkt | – |

Nicht geprüft: wie gut diese Apps im Alltag laufen.

Entscheid von Max: Torkel wird nicht an diesen Apps gemessen. Torkel ist das fehlende Gegenstück zu ProtonUp-Qt.

## 6. Lizenzen der Bausteine

- **Wine:** LGPL-2.1 oder neuer.
- **DXMT:** Version 0.80 steht unter MIT. Spätere Versionen stehen unter LGPL-2.1 oder neuer. Whisky bleibt deshalb bei 0.80.
- **DXVK-macOS:** zlib-Lizenz. **MoltenVK:** Apache-2.0.
- **D3DMetal:** Apples Lizenz, siehe Abschnitt 3.

## 7. Nachfolger ohne Rosetta 2

- Rosetta 2 ist Apples Übersetzer für Programme, die für Intel-Prozessoren gebaut sind. Alle heutigen Wine-Varianten für den Mac brauchen ihn.
- Apple schränkt Rosetta 2 mit macOS 28 im Jahr 2027 stark ein.
- CrossOver hat im Juli 2026 eine Vorschau ohne Rosetta gezeigt. Darin fehlt D3DMetal, DirectX 12 ist «in Kürze» angekündigt. Sie braucht macOS 26.5 oder neuer. Fertig werden soll sie mit CrossOver 27 Anfang 2027.

**Folge für Torkel:** v1 läuft sicher bis macOS 27. Für die Zeit danach hängt DirectX 12 davon ab, dass Apple und CrossOver liefern.

## 8. Elden Ring

Quelle: AppleGamingWiki, letzte Prüfung dort am 12.05.2025.

- Braucht DirectX 12, also D3DMetal.
- Unter CrossOver müssen D3DMetal und ESync eingeschaltet sein, sonst stürzt das Spiel beim Start ab.
- Nur offline, weil Easy Anti-Cheat nicht funktioniert.
- Bekannte Mängel: begrenzte Auflösungen im Vollbild, schwarze Balken oben und unten, Vollbild lässt sich nicht auf einen zweiten Bildschirm legen.
- Keine Angaben zu Leistung, Controller und Spielständen.

Die Steam-Seite liess sich wegen der Altersabfrage nicht auslesen. Speicherbedarf und Steam Cloud sind deshalb weiter ungeprüft.

## 9. Signieren und Veröffentlichen

- Für eine App, die macOS ohne Warnung öffnet, braucht es eine Signatur mit «Developer ID» und die Prüfung durch Apple (Notarisierung).
- Dafür ist das Apple Developer Program nötig. Wyn und Crosswire nennen 99 Dollar pro Jahr.
- Ohne Signatur blockiert macOS die App beim ersten Start. Der Nutzer muss sie dann per Rechtsklick öffnen. So machen es Mist und MacNCheese.

## 10. Quellen

| Quelle | Stand |
|---|---|
| `frankea/Whisky` | Commit 3f13a4b, 15.12.2026 |
| `JellyBean47/wyn` | Commit e031e79, 05.10.2026 |
| `mont127/MacNdCheese` | Commit 73a25d1, 01.12.2026 |
| `98przem/mist` | Commit 479b679, 13.07.2026 |
| `Gcenx/macOS_Wine_builds` | Commit 29a01fb, 04.12.2026 |
| `Sikarugir-App/Engines` | Commit b8a9231, 19.12.2026 |
| `3Shain/dxmt` | Commit f9bff57, 14.12.2026 |
| AppleGamingWiki, Elden Ring | https://www.applegamingwiki.com/wiki/Elden_Ring |
| CodeWeavers, Vorschau ohne Rosetta | https://www.codeweavers.com/blog/mjohnson/2026/7/31/crossover-preview-the-right-to-bear-arm64-on-mac |

## 11. Zweite Recherche vom 25.12.2026 (am Mac, nur lesend)

Drei Recherchen durch Agents, danach Stichproben durch Claude an der Quelle. Kennzeichnung in diesem Abschnitt: **[G]** von Claude selbst an der Quelle geprüft, **[2]** aus zweiter Hand (Suchtreffer, Zusammenfassung, Nutzerbericht), **[U]** ungeprüft oder nicht auffindbar. Mehrere Seiten waren nicht direkt lesbar (PCGamingWiki, SteamDB, CodeWeavers, Apples Entwicklerforum).

### 11.1 Ist-Aufnahme am Mac [G]

- macOS 27.2.1 (Build 26B131), `arm64`, 393 GB frei.
- Rosetta 2 fehlt.
- Swift 6.4.2, cargo 1.96.0, git 2.98.0, `uv` 0.11.17.
- Nur Apples Befehlszeilen-Werkzeuge, kein Xcode. Darin vorhanden: Swift Testing, `notarytool`, `stapler`, `codesign`. Darin nicht vorhanden: `XCTest.framework`, `actool` (Werkzeug für App-Symbole).
- Spec Kit 1.3.3, Claude Code wird erkannt.

### 11.2 Laufzeit von Whisky (betrifft O9, O22)

- [G] Adresse des Archivs: `https://github.com/frankea/Whisky/releases/download/v<version>/Libraries.tar.gz`. Version 4.8.11 antwortet mit 479'018'320 Byte.
- [G] Es gibt keine Liste aller Versionen. Eine kleine Datei nennt nur die aktuelle: `https://frankea.github.io/Whisky/WhiskyWineVersion-v4.plist`. Inhalt: Version 4.8.11, DXMT 0.80, SHA-256 `3eaf9e3679942b614ad7360ee99edbdb4fd4e053653d1adefa680b3d4307b852`.
- [2] Frühere Versionen laut `docs/DEPENDENCIES.md`: 4.8.7, 4.8.6, 4.8.5 (zurückgezogen), 4.8.3, 3.1.1, 3.1.0, 3.0.0. Im Repo `frankea/winecx-gptk` liegen die Bauten 4.8.7 bis 4.8.11 mit je einer Prüfsummen-Datei.
- [2] Die App prüft das Archiv gegen die SHA-256 und bricht bei Abweichung ab. Signaturen gibt es keine. Die Versionsdatei selbst ist nicht signiert, das Vertrauen ruht auf HTTPS.
- [2] Die Versionsdatei nennt zwei Ausweich-Server fremder Betreiber (`gh-proxy.com`, `ghfast.top`). Ihre Vertrauenswürdigkeit ist ungeprüft.
- Folge für Torkel: «Versionen auflisten» (FA-10) geht bei dieser Quelle nicht über eine fertige Liste. Mehrere Versionen müsste Torkel selbst führen oder aus den Releases von `frankea/winecx-gptk` lesen.

### 11.3 Engines von Sikarugir (betrifft O9, O22)

- [G] `EngineList.txt` ist reiner Text, ein Name pro Zeile, ohne Prüfsumme. Erste Einträge: WS12WineSikarugir11.0_2, WS12WineSikarugir10.0_8, WS12WineCX24.0.7_7, WS12WineCX23.7.1_4.
- [2] Alle Archive liegen in einem einzigen Release `v1.0` als `<Name>.tar.xz`, je etwa 108 bis 200 MB, 47 Dateien.
- [2] Prüfsummen gibt es nur über die GitHub-Abfrage und nur für neuere Archive. Ältere haben keine.
- Folge für Torkel: `libprotonup` entpackt `tar.xz` und `tar.gz`, beide Quellen passen also zum Format (betrifft Wege B und D).

### 11.4 DXMT

- [G] Aktuell ist v0.81 vom 08.12.2026, Datei `dxmt-v0.81.tar.gz`. Bis v0.80 hiess die Datei `dxmt-vX.YY-builtin.tar.gz`.
- [G] Lizenz: v0.80 steht unter MIT. v0.81 und der Hauptzweig stehen nicht mehr unter MIT (Text der LGPL, «for CodeWeavers»). Die Angabe in Abschnitt 6 ist damit an der Quelle bestätigt.

### 11.5 Weitere Quellen

- [G] `Gcenx/winecx` gibt es öffentlich nicht (Antwort 404).
- [2] `Gcenx/game-porting-toolkit` existiert und führt Archive bis «3.0-3». Für Torkel ohne Bedeutung, weil D3DMetal nur aus Apples Datei kommt (D-23).
- [G] Steam-Installer: `https://cdn.fastly.steamstatic.com/client/installer/SteamSetup.exe`, über HTTPS erreichbar, 2'380'800 Byte, zuletzt geändert am 20.05.2024.
- [U] Eine offizielle Prüfsumme von Valve wurde nicht gefunden. Die Signatur der Datei ist nicht geprüft (betrifft L-E04).
- [2] GitHub erlaubt ohne Anmeldung 60 Abfragen pro Stunde je Adresse, mit Anmeldung 5'000 (Doku von GitHub).

### 11.6 Elden Ring

- [2] Laut Steam-Seite: Steam Cloud ja, DirectX 12, 60 GB. Das schliesst die Punkte «Steam Cloud» und «Speicherbedarf» aus Abschnitt 8, soweit eine Zusammenfassung der Seite reicht.
- [2] Mit der Erweiterung Shadow of the Erdtree etwa 80 GB (Presseberichte).
- [2] Spielstand unter Windows: `AppData\Roaming\EldenRing\<Kennung>\` (Ratgeberseiten).
- [2] Leistung: Eine Sammlung von 25 Nutzerberichten (macgamingdb) nennt im Mittel 60 Bilder pro Sekunde. Ein Bericht für M4 Pro: 1080p, hohe Einstellungen, 60 Bilder pro Sekunde, MSync eingeschaltet. Genannte Mängel: Ruckeln in offenen Gebieten, einzelne Abstürze, Einbruch nach langer Spielzeit, DXMT startet das Spiel nicht.
- [U] Offline-Start ohne Easy Anti-Cheat: Eine vom Hersteller oder von Steam vorgesehene Methode wurde nicht gefunden. Es gibt nur Anleitungen aus der Community. Zwei davon ersetzen oder verändern Spieldateien, eine startet `eldenring.exe` direkt. O10 bleibt offen und ist ein Entscheid von Max.
- [U] Controller, Erfolge und Steam Cloud ohne Easy Anti-Cheat: keine belastbare Quelle.

### 11.7 Steam-Client in Wine

- [2] Der Windows-Client von Steam ist seit dem Update vom Dezember 2025 ein 64-Bit-Programm. Die Sorge aus L-A02 (32-Bit-Teile) ist damit kleiner, aber nicht am Mac geprüft.
- [2] Bekannte Fehler: Fenster bleibt schwarz, Anmeldung hängt. Die bekannten Abhilfen (Startparameter, Grafikbeschleunigung in Steam abschalten) stammen von 2023 und 2024. Ob sie noch passen, ist nicht belegt.
- [2] Natives Steam und Windows-Steam gleichzeitig: nur Einzelberichte. Einer beschreibt, dass Windows-Steam erst nach dem Beenden des nativen Steam startete. O4 bleibt eine Prüfung am Mac.
- [2] Nutzungsbedingungen von Steam: Wine und das automatische Laden des Installers werden nicht erwähnt, also weder verboten noch erlaubt. Valves Markenregeln verbieten, Billigung durch Valve anzudeuten oder Steam-Marken zum Hauptmerkmal zu machen. Keine Rechtsberatung, Wortlaut nicht selbst geprüft.

### 11.8 Rosetta 2, Gatekeeper, Game Porting Toolkit

- [2] Rosetta 2 ist laut Apple unter macOS 27 voll verfügbar. Installation: `softwareupdate --install-rosetta`. Ab macOS 28 bleibt nur ein Teil für ältere, nicht mehr gepflegte Spiele.
- [2] Rosetta 2 übersetzt AVX und AVX2, nicht AVX-512 (Apples Entwicklerdoku). Das entschärft L-A17.
- [2] Gatekeeper: Dateien, die eine App ohne Sandbox selbst lädt, erhalten laut einer Fachquelle (Eclectic Light, macOS 26) kein Quarantäne-Attribut. Für Wine unter Rosetta auf macOS 27 ist das nicht belegt. L-A13 bleibt eine Prüfung am Mac.
- [2] Game Porting Toolkit: Aktuell ist Version 4. Apples Repo dazu nennt als Voraussetzung macOS 27 und Xcode 27. Der Download braucht eine Anmeldung mit Apple-ID.
- [U] Lizenztext der Version 4, Dateiformat und Ort von D3DMetal darin: nicht abrufbar. Unsere Lizenzangabe stammt weiter aus der Fassung vom 17.08.2023.
- [U] CrossOver ohne Rosetta: Nach dem 31.07.2026 wurde kein neuer Stand gefunden.

### 11.9 Spec Kit und Bauen ohne Xcode

- [2] Der dokumentierte Weg von 1.3.3 auf 1.5.1 ist `specify self upgrade`, zur Kontrolle `specify self check`. `/speckit-converge` nennt schon die Anleitung von 1.3.3.
- [G] Auf dem Mac fehlt `XCTest.framework`. Ob `swift test` für WhiskyKit ohne Xcode läuft, ist nicht ausgeführt und damit offen. Das betrifft die Praxisprobe für Weg C (O26).
- [U] Eine SwiftUI-App samt Signatur ganz ohne Xcode zu bauen: kein Beleg gefunden. Es fehlt mindestens das Werkzeug für App-Symbole.
