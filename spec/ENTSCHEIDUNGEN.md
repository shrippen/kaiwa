# Entscheidungen und Erfahrungen

Antworten des Eigentümers mit ihren IDs (Code und Doku nennen sie) und was die Arbeit gelehrt
hat. Architektur steht in [`adr/`](adr/), Anforderungen in [`LASTENHEFT.md`](LASTENHEFT.md),
Pläne und offene Arbeit in den Issues auf Gitea.

## Meilensteine

Spec und ADRs nennen Arbeitspakete so: M0 Fundament und Spikes, M1 erstes Gespräch, M2
Lernmodell, M3 Aussprache (Stimme: #271), M4 Plasmoid und `kaiwad` (#272, vor 1.0, nach
M6), M5 Motivation und Lernpfad, M6 Plattformen und Daten (#273), M7 1.0 (#274).

## Fertig ist eine Funktion, wenn

- die Anforderung im Lastenheft verlinkt ist und Tests sie decken (Unit, QML, `kaiwa-sim`-Reise),
- die GUI nur aus Kante-Bausteinen besteht, ohne Rohwerte (`#hex`, eigene Größen),
- sie in System, Kante und Kante Light sowie auf Deutsch und Englisch funktioniert,
- sie, falls sichtbar, einen Demo-Screenshot pro Sprache für das Release-Log hat.

## Polish-Runde und Gestaltung

### 2026-12-22

- **Figuren und Orte als Pixelbilder** im Stil „Ladenlicht“ statt flacher SVG (ersetzt D-5 a und im Gespräch F-5 a): Konzept in [GESTALTUNG.md](GESTALTUNG.md), gebaut nach ADR-011.
- **Gesprächskopf „Variante B“:** das ganze Ortsbild links, Titel, Name und Ziele rechts; schmal steht das Bild oben über die ganze Breite.

### 2026-12-21

- **Polish-Runde** (Artefakt „Kaiwa: Polish-Runde“): bauen P-1, P-2, P-3, P-5, D-1 bis D-8, F-1 bis F-7, Q-1; nicht P-4, D-9, Q-2. Zu Gestaltung und Spaß (D-*, F-*) zuerst Skizzen zur Freigabe. **Skizzen** (Artefakt „Kaiwa: Skizzen zur Polish-Runde“, 21.12.2026): alle 15 passen; Fragen: D-5 a (Gesichter selbst als SVG), F-2 a/a (nur eigene Stichworte, höchstens 10 je Figur, löschbar; gehen auch an den Cloud-Tutor, „Was verlässt das Gerät?“ nennt sie), F-5 a (Ortsbilder selbst gezeichnet), F-6 a (Überraschung höchstens einmal am Tag, nur bei offenem Tagesziel), F-7 a (eigener Reiter „Wörter“). Anforderungen: Lastenheft 0.4. QA-Runden am laufenden Programm: Werkzeug `tools/qa-session.sh`, Personas und Aufgaben in `qa/ui/`.

## Audit und Sync

### 2026-11-25

- **E-8 (sechstes Audit):** Funde 1 bis 4 beheben, Fund 2 vor Sync-Schritt 4; von Fund 5 nur die Nähte im Speicher (`kaiwa-store`). Die Nähte in `app/src/conversation.rs` kommen mit M4.

### 2026-11-17

Im Artefakt der Nacht beantwortet:

- **E-1, E-2 (Sync):** Vorschläge angenommen, eingetragen in [ADR-010](adr/010-sync.md).
- **E-3:** Die Zeit nach dem letzten Zug zählt weiter nicht; der vorgeschlagene Knopf „Fertig“ unter der Bilanz entfällt.
- **E-4 (Gestaltung):** alle Vorschläge, vorher je eine Skizze als Artefakt: Lernpfad in Gruppen je Einheit mit den Namen der Sperren, die der Pfad zeigt; Japanisch im Gespräch größer; Demo-Banner verweist auf die Einstellungen; Aussprache-Hinweise ohne Modell als „Braucht Modell“ statt Schalter; „Kein Sprechen“ als ruhige Zeile; Heute in zwei Spalten; Fähigkeiten im Profil als Balken, Knöpfe auf Klick; Verlaufslinien mit Achse und Tooltip; dB an der Pegelskala. Die Wochenkarte behält Di, Do, Sa.
- **E-5 (Audit):** alle sechs Funde des vierten Audits beheben, 3 und 6 vor Sync-Schritt 2.

## Fragenpaket 14 (2026-11-13)

| ID | Entscheidung |
|---|---|
| V-01 | API-Schlüssel je Profil; Löschen nimmt ihn mit |
| V-02 | Verbesserungen nach der Einstufung setzen, solange nicht selbst gewählt |
| V-03 | Tagesziel nur in Minuten, Lastenheft anpassen |
| V-04 | Kostenstand im Export |
| V-05 | Markieren nach dem Ende korrigiert die Aufzeichnung |

## Fragenpaket 13 (2026-11-11)

| ID | Entscheidung |
|---|---|
| U-01 | /LL012/: 150 MB gelten als PSS |
| U-02 | Download: eigene Verbindung mit Zeitlimit je Lesevorgang |
| U-03 | App-Prüfungen in der CI |
| U-04 | /LF215/: Überspringen ohne Prüfgespräch, Lastenheft anpassen |

## Fragenpaket 12 (2026-11-10)

| ID | Entscheidung |
|---|---|
| S-01 | Mindestbreite 533 px (800 bei 150 %), alle Ansichten anpassen |
| S-02 | Profil, „Neu einstufen“: Knöpfe unter den Text, wenn die Zeile nicht reicht |
| S-03 | Profil: Zahlen umbrechen (2×2), Stellschrauben einspaltig |
| S-04 | Einstellungen: unter 700 px Bezeichnung oben, Bedienelement darunter |
| S-05 | Gespräch: unter 700 px zwei Zeilen, Sprechknopf oben über die ganze Breite, darunter Eingabe, Hilfe, Senden |
| S-06 | Lernpfad: Kann-Satz in normaler Schrift, umbrechend; Kennung bleibt Mono |
| S-07 | Profil: Heatmap mit Wochentagen, Wochen und Legende, im selben PR |

## Fragenpaket 11 (2026-11-10)

| ID | Entscheidung |
|---|---|
| T-01 | Freisprechen: Das Angebot „längere Pause“ kommt schon nach dem ersten erkennbar abgeschnittenen Zug und geht zwei Schritte weiter (1,2 → 3 → 5 s). Die Regel von `hinnerk_no_cutoff` wird entsprechend umgeschrieben: Nachdenken und Länge beenden keinen Zug; nach dem ersten erkennbar abgeschnittenen Zug kommt das Angebot; mit passender Pause wird keiner mehr abgeschnitten |
| T-02 | Das Angebot bekommt einen zweiten Knopf „So lassen“; danach zählt die App neu |
| T-03 | Schriftgröße 160 % (`hinnerk_font`): nur als lokales Skript, die CI bleibt, wie sie ist |
| T-04 | Freies Gespräch nennt der Figur das Sprechniveau aus dem Lernermodell (#69): so lassen, im lokalen Test mit ansehen |
| T-05 | Nächster Schwerpunkt: A, weiter Prüfregeln für Anforderungen ohne Prüfung und zweite Leser für Code ohne Tests (als Nächstes Wiederholen, Einstellungen, Einstufung, Modell-Downloads). Rest in #274; seit 23.12.2026 ist #262 der nächste Schritt |
| T-06 | Wiederholungen sperren den Lernpfad gar nicht mehr; sie werden nur empfohlen |
| T-07 | Auffrischung nach einer Pause: zehn sind zehn, der Rest wird beim Wiedereinstieg einmal auf die nächsten Tage verteilt; Wiederholen zählt als Übung |
| T-08 | Alle drei bauen: Import eines Exports in ein leeres Profil, ein Knopf „Überspringen“ am Hinweis des Lernpfads, „Pause beenden“ in den Einstellungen |
| T-09 | Modell-Download mit Zeitlimit je Lesevorgang (30 s ohne Daten gelten als abgerissen), „Abbrechen“ greift dann immer |
| T-10 | Anthropic: geringe Denktiefe für die Antwort der Figur, die Analyse wie voreingestellt; Ersatz bei abgelehnten Antworten einschalten. Beides nach dem ersten Live-Lauf des Eigentümers, mit Zeiten davor und danach |
| T-11 | Analyse des Tutors: reparieren, aber sichtbar. Der Zug zeigt, dass die Analyse unvollständig war, und zählt nicht für das Niveau (ändert ADR-004) |

## Fragenpaket 10 (2026-11-09)

| ID | Entscheidung |
|---|---|
| S-01 | `mara_success_band`: gleitend über 8 Sitzungen, 12 Seeds, mindestens 10 im Band; der Regler bleibt bei einem Schritt (ersetzt R-01) |
| S-02 | チーズ, テニス, うち als N5-Kernwörter (n5-05, n5-09, n5-11), raus aus `data/dict/level-exceptions.txt` |
| S-03 | Nächster Schwerpunkt: B, den lokalen Test vorbereiten (echter Tutor, Spracherkennung, Stimme; die nicht automatischen Prüfregeln), und C, Wiederholung als Mini-Gespräch (/LF230/, `emi_srs_keigo`). Das erste Paket (A) wartet |

## Fragenpaket 9 (2026-10-14)

| ID | Entscheidung |
|---|---|
| R-01 | `mara_success_band` über 12 Seeds prüfen (≥ 10 im Band), Regler zwei Schritte über 0,95 |
| R-02 | Simulation wiederholt, wenn alles gesperrt ist |
| R-03 | Ids müssen nicht stabil sein |
| R-04 | Kontras CI anpassen |

## Fragenpaket 8 (2026-10-13)

| ID | Entscheidung |
|---|---|
| Q-01 | tanos-Listen als eine Quelle der Kaiwa-Stufe neben Curriculum und Häufigkeit; Namensnennung in `NOTICE` und „Über“ |
| Q-02 | N5 auf 16 Einheiten erweitern (n5-03 bis n5-08) |
| Q-03 | Stufe in der App als „N4 · A2“, Hinweis „orientiert an JLPT und JF-Standard“, kein Bestehensversprechen |
| Q-04 | Eine Curriculum-Datei je Stufe; der Lader prüft den Gesamtgraphen |
| Q-05 | N4: feste Keigo-Formeln aktiv (申します, おります, 伺います, お〜ください), 尊敬語 nur verstehen; aktives Keigo ab N3 |
| Q-06 | N4 mit 14 Einheiten schon für 1.0 (n4-09 Feste, n4-12 Reklamation) |
| Q-07 | Optionale Felder `level`, `topics`, `review` und Grammatik-Katalog `data/grammar/`; ADR „Curriculum-Format v2“ |
| Q-08 | Muttersprachler-Review: später entscheiden |
| Q-09 | Jede zweite N4-Einheit bekommt zusätzlich ein Szenario in Freundesform, wo es im Leben vorkommt |
| Q-10 | JF-Can-do-Ids im Datensatz (Verweis; Kann-Sätze bleiben eigene Formulierung). n5-03, n5-04, n5-09, n5-15, n4-03 und n4-11 bis n4-14 haben keine, weil kein Eintrag passt |
| Q-11 | Dialekt erst ab N2 und nur zum Hören, ab N1 aktiv verstehen; bis dahin Standardsprache |
| Q-13 | Namen aus JMnedict in kaiwa-data 0.2 (Paket wird deutlich größer); der IPADIC-Entwurf auf `m3/namen` wird nicht gemergt |
| Q-14 | Reihenfolge: Curriculum-Format v2, N5 auf 16 Einheiten, danach `n4.json` nach dem Entwurf |
| Q-15 | Vor dem ersten Paket: Tutor-Einrichtung in den Einstellungen (lokal OpenAI-kompatibel, Anthropic), dann Demo hinter ein Build-Feature (standardmäßig aus), der Paketbau prüft das Binary |

## Fragenpaket 7 (2026-10-12)

| ID | Entscheidung |
|---|---|
| L-01 | Moren-Hinweise ohne Marge, standardmäßig an (59,7 % bei 4,8 % gelten als K-02) |
| L-02 – L-04 | 1.0 ohne Pitch-Bewertung; Kurve ohne Urteil mit akzenttreuer Stimme; Bewertung nach 1.0 |
| L-05 | Nächster Schwerpunkt: Wörterbuch und Wort nachschlagen |
| L-06 | Datenpaket als GitHub-Release des Repos `kaiwa-data` |
| L-07 | Kante Leinen: `positive` #3a6e4e (4,92:1), Prüfung `hinnerk_targets` aktiv |
| L-08 | Ersetzt durch G-11 und G-12 (Oktober 2026): kein Merge ohne Review, siehe `RULES.md` und `REVIEW.md` |
| L-09 | JLPT-Listen von tanos.co.uk nur mit im Webarchiv bestätigter Lizenz |

## Fragenpaket 4

| ID | Entscheidung |
|---|---|
| I-01 | Moren-Längen mit eigenem Kana-CTC-Aligner (ONNX); Julius und MFA als automatische Gegenprobe |
| I-02 – I-04 | Ruhen bis M4 (Plasmoid nahe 1.0) |
| I-05 | Claude prüft die Preise zu jedem Release |
| I-06 | Kein Kostenlimit voreingestellt |
| I-07 | Erinnerung mit freier Uhrzeit |
| I-08 | Kein Schutz für Profile |
| I-09 | `kaiwa-git` ins AUR mit 1.0 |
| I-10 | Nächster Schwerpunkt: Spike 0.6 nach I-01 |

## Tagplan (2026-10-13)

| ID | Entscheidung |
|---|---|
| M-01 | Bedeutungen in der UI-Sprache, wo JMdict sie hat, sonst Englisch mit Hinweis |
| M-02 | GitHub-Repo `kaiwa-data` (öffentlich), Push-Mirror von Gitea, Tag `v0.1.0` |
| M-03 | Wörterbuch nur nach Klick laden, angeboten im Wort-Popup und unter Einstellungen › Modelle |
| M-04 | Soll-Akzent im Popup ohne Urteil (Kanjium) |

## Erfahrungen

- **`read_dir` hat keine Reihenfolge.** Der Grammatik-Katalog war lokal n5-zuerst, im CI-Container n4-zuerst; ein Test hing daran. Alles, was aus Verzeichnissen zusammengesetzt wird, sortiert selbst.
- **Ein echter Paketbau findet, was die CI nicht sieht.** `makepkg` scheiterte an LTO (`options=(!lto)`), und `NOTICE` fehlte im Paket.
- **Eine Prüfung mit festem Seed ist nur eine Stichprobe.** `mara_success_band` war grün, fällt aber bei 4 von 12 Seeds durch. Vor dem Vertrauen in eine Simulations-Prüfung einmal über mehrere Seeds laufen lassen (`kaiwa-sim --root <Kopie>` mit geändertem `seed`).
- **Inhalte von einer zweiten Instanz lesen lassen.** Ein Durchgang durch alle neuen Szenarien fand 17 Punkte, vier echte Fehler (eine falsche Erklärung zu くれる, eine unberechtigte Korrektur). Für neue Inhalte vor dem PR einplanen; das Muttersprachler-Review (Q-08) ersetzt es nicht und umgekehrt.
- **Gestapelte Zweige mit `git rebase --onto`.** Ein einfaches `rebase` auf den neuen Basiszweig spielt die alten Commits noch einmal ab. Der Wörterbuch-Auszug ist binär: bei Konflikten eine Seite nehmen und danach neu bauen.
- **IPADIC liest Zahl und Zählwort oft falsch** (三日 さんにち, 九時 きゅうじ, 七時 ななじ). Das Popup nimmt die Wörterbuch-Lesung; in Hilfesätzen Zeiten wählen, die eindeutig sind.
- **tanos-Zellen trennen Varianten mit 、 ・ / und Leerzeichen.** Erst der Blick auf die Rohzeilen zeigte, warum 何 als N3 galt.
- **Kante zuerst abgleichen, dann die App starten.** Nutzt eine Seite eine neue Eigenschaft einer Kante-Komponente, die die Kopie unter `app/qml/Kante` noch nicht hat, lädt die Seite nicht, und der Shot-Modus wartet stumm bis zum Timeout. `tools/sync-kante.sh` gegen den Kante-Zweig, dann gegen `main` nach dessen Merge.
- **Qt schreibt ohne Terminal ins Journal.** Läuft die App mit umgeleiteter Ausgabe, landen QML-Fehler nicht in der Datei; `QT_FORCE_STDERR_LOGGING=1` holt sie zurück.
- **`grabToImage` sieht keine Popups.** Sie liegen im Overlay des Fensters, das keine QML-Engine hat; der Shot-Modus nimmt bei offenem Wort-Popup dessen Inhalt auf (`--say 'lookup:L:W'`).
- **Wörterbuch-Treffer an echten Sätzen prüfen.** Erst `examples/lookup.rs` über echte Zeilen zeigte, dass Partikeln gleichlautende Nomen trafen (は → 葉) und feste Ausdrücke als Verb nachgeschlagen wurden; die Wortart aus IPADIC als Hinweis und „erst wie geschrieben“ lösten beides.
- **Die Rückverfolgungstabelle auf einem ruhigen Rechner und mit leerem `KAIWA_MODELS` erzeugen.** Mit lokalem UniDic und unter Last (ein Build nebenher) kamen rote Zeilen hinein, die es in der CI nicht gibt; ein Skript, das vor dem Push alle Prüfungen fährt und beim ersten Fehler abbricht, fängt das.
- **Eine Prüfregel darf nicht grüner sein als ihr Satz.** `hinnerk_no_cutoff` lief grün, weil die Prüfung abgeschnittene Züge nur zählte; die Regel verspricht, dass es keine gibt. Vor dem Automatisieren den Satz der Persona gegen das halten, was der Lauf zeigt; passt es nicht, ist das eine Frage an den Eigentümer, kein Umschreiben.
- **Urteile über Zeiträume an Rändern prüfen.** Der Fehlerverlauf urteilte zweimal falsch: erst über Wochen ohne Übung, dann über angebrochene Kalenderwochen. Je Gespräch und je Zug zu vergleichen hat beide Fälle erledigt.
- **Einen zweiten Leser auf Code ohne Tests ansetzen.** `app/src/conversation.rs` hat keine Tests und lässt sich in der CI nicht mit Ton fahren. Ein neuer Agent, nur lesend, mit dem Auftrag „Abläufe, die hängen bleiben oder falsch zählen, mit Zeile und Ablauf belegen“ fand acht Fehler; jeder ließ sich am Code bestätigen. Was sich als reine Logik herauslösen lässt (`turn_of`, `Session::ask`), bekommt dabei Tests im Kern.
- **Tests mit eigenem `TMPDIR` laufen lassen** (`~/.cache/claude/…`); `/tmp` liegt im RAM. Ein eigenes Verzeichnis zeigt auch, was ein Lauf liegen lässt.
- **Eine Befehlskette mit `;` läuft weiter.** `cargo fmt --check && … ; git commit` committete trotz Formatfehler; lokal hilft der pre-commit-Hook mit `cargo fmt --all --check`.
- **Vor jedem Commit `cargo fmt --all --check`.** Ein unformatierter Push kostet einen ganzen CI-Lauf. Lokal hilft ein pre-commit-Hook.
- **Ein Runner, seriell.** Jeder Push stellt einen Lauf von etwa 12 Minuten in die Schlange; Läufe lassen sich über die API nicht abbrechen. Änderungen bündeln und selten pushen. Steht der Runner (wie am 2026-10-10 von 07:30 bis 07:55 UTC), wartet alles.
- **Kante bewegt sich.** Der Abgleich `tools/sync-kante.sh` hält Kantes Commit in `app/qml/kante.ref` fest, die CI prüft dagegen. Neues aus Kante kommt nur mit einem bewussten Abgleich.
- **Positive Signale prüfen.** „Keine Fehler im Log“ bewies nicht, dass das Plasmoid lief. Die strengere Prüfung (der Aufruf muss beim Dienst ankommen) schlug fehl und zeigte, dass es in der CI nie bis zum Dienst kam.
- **Prüfregeln finden echte Fehler.** Die neuen Prüfungen fanden deutsche Reste in der englischen Oberfläche, XP trotz ausgeschalteter Gamification und Felder ohne Namen. Prüfregeln früh automatisieren, auch statisch.
- **Spezifiziertes Verhalten nicht „verbessern“.** Die Freeze-Regel verbraucht Freezes Tag für Tag; das verlangt `jonas_freeze`. Ein Umbau wurde zurückgenommen, als die Prüfung fiel.
- **Demo-Daten wirken auf alles.** Zusätzliche Verlaufsdaten änderten Serie und „Willkommen zurück“. Nach jeder Änderung an `seed` die Startseite ansehen. Der Seed nutzt nie einen eingestellten Tutor.
- **Platz in der Session.** `target/` wächst auf über 20 GB; bei „No space left“ `target/debug` löschen und neu bauen.
- **Branch-Wechsel mit neuen Dateien:** `git stash -u`, sonst bleiben unversionierte Dateien liegen und stören den Build.
- **`tea pr edit` kann keinen Titel ändern;** dafür die API (`PATCH /repos/…/pulls/{n}`).
- **Synthetische Stimmen sind keine Wahrheit für Aussprache.** Kokoro spricht げんいん als げにん und ありがと als ありがとう; ein Teil der „Fehlalarme“ war die Stimme. Für Moren-Fehler OpenJTalk nehmen (spricht wie geschrieben), für die Abnahme eigene Aufnahmen.
- **Rohwerte ansehen, bevor ein Verfahren verworfen wird.** Die MFA-Dauern trennten einzelne Paare deutlich (`aː` 69 gegen 139 ms), die erste Auswertung zeigte trotzdem fast nichts. Erst der Blick auf die Einzelwerte zeigte, warum: Die Streuung über Sätze ist größer als der Fehler.
- **Synthetische Erfolge halten auf echten Stimmen nicht.** Dasselbe Verfahren erkannte synthetisch 58–74 %, auf Common Voice mit allen Fehlerarten unter 25 %. Früh an echten Aufnahmen messen; wo es keine Lerner-Aufnahmen gibt, Fehler in echte Muttersprachler hineinschneiden und mit einem Schein-Schnitt kontrollieren.
- **Wartende Shell-Schleifen mit `pgrep -f`** finden ihre eigene Befehlszeile, wenn das Muster darin steht, und warten ewig; `pkill -f` beendet so die eigene Shell.
- **Fragen gebündelt** im Artifact mit Vorschlag und Datenübergabe funktionierten gut: Antworten kamen schnell und ließen sich direkt einarbeiten.
- **Spike-Zahlen auf dem App-Weg nachmessen.** Die Moren-Prüfung hatte im Spike 4,8 % Fehlalarme mit OpenJTalks Lesung; mit der Lesung der App waren es 6,9 %. Erst `examples/mora_hints.rs` (derselbe Test, aber App-G2P, ein Hinweis je Zug, Resampling) zeigte das.
- **Was ein Regler steuern soll, auch dort ankommen lassen.** Das Sprechtempo war ein Knopf der Schwierigkeit, die Stimme sprach trotzdem fest mit 0,9; die Einstellung „Ende eines Zugs“ wurde gespeichert, aber nirgends benutzt. Bei jeder Einstellung prüfen, wer sie liest.
- **`io::copy` wiederholt `ErrorKind::Interrupted` endlos.** Ein Abbruch-Signal als `Interrupted` ließ den Download-Test mit 100 % CPU hängen; `io::Error::other` nehmen.
- **Beim Umschreiben von Dateien per Skript nie im selben Ausdruck lesen und zum Schreiben öffnen** (`open(p, "w").write(open(p).read())` leert die Datei). Ungesicherte Änderungen wären verloren gewesen; vorher committen hilft.
