# Code-Audit Kaiwa, 23.12.2026, Stand 9aa6beb

## Urteil

Das Projekt ist gut wartbar, und es steht besser da als beim letzten Mal. Der Code ist seitdem um rund drei Viertel gewachsen (von rund 45.000 auf rund 79.000 Zeilen, vor allem durch die gezeichneten Orte und Figuren), die Liste der zu großen Stellen ist trotzdem von 85 auf 83 Einträge geschrumpft. Von den fünf Funden des letzten Audits sind drei ganz und zwei zum größeren Teil behoben. Was jetzt auffällt, sind vor allem Dinge, die an zwei Stellen stehen und auseinanderlaufen können, und eine Funktion, die nur in der Simulation existiert.

## Kennzahlen

| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 190 (Zählung der Strukturprüfung) | 344 (Zählung der Strukturprüfung) |
| Einträge in der Bestandsliste | 85 | 83 (8 Werte darin könnten kleiner eingetragen werden) |
| größte Datei (Zeilen) | 1461 (`app/src/conversation.rs`) | 1424 (dieselbe; danach `crates/kaiwa-core/src/session.rs` 1279, `crates/kaiwa-sim/src/days.rs` 1165) |
| längste Funktion (Zeilen) | 391 (`simulate` in `crates/kaiwa-sim/src/days.rs`) | 391 (dieselbe) |

## Funde

### 1. Ein neues Szenario muss von Hand in zwei Listen im Code eingetragen werden, und nicht jedes vergessene fällt auf.

Behoben: #253

Die Architekturbeschreibung verspricht, dass neue Inhalte ohne Code auskommen. Tatsächlich steht jedes Szenario einzeln in einer Liste im Programm, und seine aufgezeichneten Antworten stehen in einer zweiten (die 4 freien Gespräche haben keine). Ein vergessenes Gespräch, das im Lehrplan steht, fällt in anderen Tests auf. Ein neues freies Gespräch, das nicht eingetragen ist, fällt nicht auf: Es fehlt in der App, und alle Tests bleiben grün. Heute sind alle 43 eingetragen.

**Was das teurer macht:** jedes neue Gespräch. Außerdem hat die Datei mit den Listen 790 Zeilen bei einer Grenze von 800; zwei weitere Szenarien erreichen sie.

**Vorschlag:** Die Listen beim Bauen aus den Ordnern erzeugen oder sie mindestens in eine eigene Datei legen, mit einem Test, der Ordner und Liste vergleicht.

**Aufwand:** klein. **Risiko:** gering; Tests für die Inhalte gibt es, der vollständige Abgleich mit der Liste fehlt.

Belege: `crates/kaiwa-backend/src/lib.rs:90-135`, `:142-299`; `ARCHITECTURE.md:81`; Tests am Ordner: `crates/kaiwa-core/src/scenario.rs:167`, `:196`, `crates/kaiwa-core/tests/places_lint.rs:15`, `crates/kaiwa-backend/src/face.rs:82`; was ein vergessenes bemerkt: `crates/kaiwa-sim/src/pathway.rs:18-25`, `crates/kaiwa-backend/src/flow/tests.rs:60-74`, `crates/kaiwa-backend/src/views.rs:731-741`

### 2. Dieselben Lernzahlen werden an mehreren Stellen berechnet und kommen verschieden heraus.

Behoben: #257

- **Minuten der Woche:** Der Wochenrückblick am Montag rundet jeden Tag einzeln ab, das Profil zählt erst die Sekunden zusammen. Sieben Tage mit je anderthalb Minuten ergeben im Rückblick 7 und im Profil 10 Minuten.
- **Fehler je Gespräch:** Rückblick und Fehlerauswertung enthalten fast dieselbe Schleife. Die eine lässt Gespräche ohne auswertbaren Satz weg, die andere zählt sie mit.
- **„Sicher“:** Das Profil nennt ein Wort nach einer anderen Regel sicher als die Wörterliste. Die Regel des Profils steht in der Anzeige, obwohl Lernregeln laut Architektur nur im Kern stehen sollen.

**Was das teurer macht:** jede Änderung an Statistik, Rückblick oder Wiederholung. Wer eine Stelle anpasst, muss die anderen kennen.

**Vorschlag:** Eine gemeinsame Auswertung von Tagen und Gesprächen im Kern, die alle Ansichten abfragen; einzelne angezeigte Zahlen ändern sich dadurch leicht.

**Aufwand:** mittel. **Risiko:** gering bis mittel; für Statistik, Rückblick und Fehlerauswertung gibt es Tests.

Belege: `crates/kaiwa-backend/src/lastweek.rs:34-59`, `:118-120`; `crates/kaiwa-backend/src/views.rs:234-236`, `:265`, `:358`; `crates/kaiwa-backend/src/mistakes.rs:38-64`; `crates/kaiwa-core/src/recap.rs:20-28`; `crates/kaiwa-core/src/srs.rs:243-257`; `app/qml/ProfilePage.qml:299`

### 3. Die Hilfe nach längerem Schweigen gibt es nur in der Simulation, die App bietet sie nie an.

Behoben: #252 (Entscheidung vom 23.12.2026: Stellgröße, Texte und dieser Teil der Prüfung entfallen)

Der Kern kann entscheiden, dass nach einigen Sekunden Stille Hilfe angeboten wird. Diese Entscheidung fragen nur die Simulation und Tests ab; die App hat dafür nur den Hilfe-Knopf. Die Prüfung der Testperson Mara ist trotzdem grün. Im Profil steht „Hilfe-Angebot“ als Stellgröße, und Lernende können lesen „Hilfe kommt nächstes Mal früher“, obwohl sich in der App dadurch nichts ändert. Nach einem Gespräch wird höchstens eine Stellgröße verändert; trifft es diese, bleibt die Anpassung wirkungslos. Die gesonderte Hilfe nach mehreren missglückten Sätzen ist davon nicht betroffen.

**Was das teurer macht:** jede Änderung an der Schwierigkeit. Sie muss eine Stellgröße mitführen, die nichts bewirkt, und die grüne Prüfung täuscht darüber hinweg.

**Vorschlag:** Du entscheidest: Entweder bietet die App die Hilfe nach Stille wirklich an, oder Stellgröße, Texte und dieser Teil der Prüfung entfallen.

**Aufwand:** mittel fürs Anschließen, klein fürs Entfernen. **Risiko:** gering; der Kern ist getestet, in der App fehlt ein Test dafür.

Belege: `crates/kaiwa-core/src/session.rs:465`; `crates/kaiwa-core/src/difficulty.rs:111`, `:167`, `:313-320`, `:357-393`; einziger Aufruf außerhalb von Tests: `crates/kaiwa-sim/src/steps.rs:71`; `crates/kaiwa-sim/src/run.rs:478`; `qa/personas/mara.json:222-226`; `app/qml/ConversationBar.qml:86-91`; `app/qml/ProfilePage.qml:196`

### 4. Welche Einstellungen nur für ein Gerät gelten, steht in zwei Listen, die niemand vergleicht.

Behoben: #254

Einstellungen wie das Mikrofon oder der Freihand-Modus sollen beim Abgleich zwischen Geräten nicht überschrieben werden. Eine Liste sagt, was nicht in den Abgleich geht, eine zweite, was danach zurückgeholt wird. Heute passen sie zusammen.

**Was das teurer macht:** jede neue Geräteeinstellung. Wer sie nur in die erste Liste einträgt, verliert ihren Wert beim nächsten Abgleich, ohne dass ein Test es meldet.

**Vorschlag:** Beide Aufgaben aus einer Liste ableiten oder einen Test ergänzen, der alle Geräteeinstellungen durch einen Abgleich schickt.

**Aufwand:** klein. **Risiko:** gering; für den Abgleich gibt es Tests, gefunden habe ich dort aber nur den Freihand-Modus.

Belege: `crates/kaiwa-backend/src/keys.rs:66-79`, `:84-92`; `crates/kaiwa-backend/src/settings.rs:196`; `crates/kaiwa-backend/src/merge.rs:185`, `:260-298`

### 5. Ob das Modell für Aussprache-Hinweise vorhanden ist, entscheidet die App nach zwei verschiedenen Regeln.

Behoben: #251

Alle Sprachmodelle stehen in einer gemeinsamen Liste, die prüft, ob jede nötige Datei da ist. Für die Aussprache-Hinweise gibt es daneben eine zweite Beschreibung, der die Hauptdatei allein genügt. Nach einem unvollständigen Herunterladen meldet die Einstellung das Modell deshalb als vorhanden, obwohl es sich nicht laden lässt und die gemeinsame Liste es als fehlend führt.

**Was das teurer macht:** jeden Wechsel und jede neue Fassung dieses Modells, weil Dateien und Lizenz doppelt zu pflegen sind.

**Vorschlag:** Die Einstellung nimmt ihre Angaben aus der gemeinsamen Modellliste.

**Aufwand:** klein. **Risiko:** gering; Tests für die Beschreibung und die Einstellungszeile gibt es.

Belege: `crates/kaiwa-backend/src/models.rs:75-88`, `:192-205`; `crates/kaiwa-speech/src/download.rs:86-93`, `:98-108`; `crates/kaiwa-speech/src/mora.rs:506-538`; `app/src/app.rs:332`; `app/qml/SettingsSpeech.qml:181-187`; `app/qml/tests/tst_speechrows.qml:33`

### 6. Zwei Teile der App übersetzen einen fehlgeschlagenen Speichervorgang je selbst in Worte.

Behoben: #255

Die Sätze stehen an einem gemeinsamen Ort, aber welcher Satz zu welchem Fehler gehört, entscheiden die Einstellungen und die Seite mit den Erinnerungen der Figuren jeweils selbst. Auch die Sprache der Oberfläche liest fast jeder Teil auf eigene Weise aus.

**Was das teurer macht:** jede neue Fehlerart und jede neue Seite, die etwas speichert; ebenso die Handy-App, die diese Zuordnung noch einmal bräuchte.

**Vorschlag:** Eine gemeinsame Funktion im Backend, die aus dem Fehler den Satz macht, und eine gemeinsame Stelle in der App für die Sprache.

**Aufwand:** klein. **Risiko:** gering; die Sätze sind getestet, die Zuordnung in der App nach meiner Durchsicht nicht eigens.

Belege: `app/src/app.rs:224`, `:426-442`; `app/src/memory.rs:53`, `:84-91`; `app/src/mic.rs:92`; `app/src/wordbook.rs:152`; `app/src/hearing.rs:134`, `:154`; `crates/kaiwa-backend/src/words.rs:17`, `:44`, `:52`, `:64`; `ARCHITECTURE.md:66`

### 7. Der Gesprächsteil der App und der simulierte Monat sind weiter die größten Brocken.

Teilweise behoben: #PRNR (der simulierte Monat); offen sind Mikrofon und Stimme.

In der größten Datei der App liegen Einstufung, Stimme der Figur, Mikrofon mit Spracherkennung und Hilfe nebeneinander. Einige Teile sind schon ausgelagert, die Datei ist aber nur um 37 Zeilen kleiner geworden. Die längste Funktion, die einen ganzen Monat Lernen nachspielt, ist unverändert 391 Zeilen lang und vergibt Punkte zum Teil selbst, statt das Backend zu fragen.

**Was das teurer macht:** die Handy-App, die denselben Gesprächsablauf braucht, sowie jede Änderung an Mikrofon, Stimme oder Punkten.

**Vorschlag:** Zuerst Mikrofon mit Erkennung und danach die Stimme der Figur herauslösen, und zwar gleich ins Backend, soweit die Handy-App sie braucht; den simulierten Monat in Tagesschritte teilen.

**Aufwand:** groß. **Risiko:** mittel; Kern und Backend sind gut getestet, das Zusammenspiel in der App deutlich dünner.

Belege: `app/src/conversation.rs:366-452` (Einstufung), `:732-811` (Stimme), `:1081-1277` (Mikrofon und Erkennung), `:1409` (Hilfe); ausgelagert: `app/src/conversation/`; `crates/kaiwa-sim/src/days.rs:167-557`, Punkte `:365`, `:389`

## Seit dem letzten Audit

**Behoben**

- Die Stufen der Kostengrenze stehen nur noch im Kern, die Einstellungsseite fragt sie ab (#204). Belege: `crates/kaiwa-core/src/choices.rs:25`, `app/qml/SettingsTutor.qml`
- Jedes Ereignis des Lernprotokolls wird an einer einzigen Stelle angewendet (#202). Beleg: `crates/kaiwa-backend/src/journal.rs:92`
- Im Code stehen keine Verweise auf Fundnummern alter Audits mehr (#201).

**Teilweise behoben, Rest offen**

- Die Simulation startet die Gespräche der Testpersonen jetzt über das Backend (#206). Einige andere Prüfungen bauen sich ihr Gespräch noch selbst; das ist in der Architekturbeschreibung als bekannte Abweichung vermerkt. Belege: `crates/kaiwa-sim/src/talk.rs:34`, `crates/kaiwa-sim/src/engine.rs:474`
- Von den großen Dateien ist die Datenablage aufgeteilt (#203); ihre Hauptdatei schrumpfte von 1154 auf 761 Zeilen. Offen sind der Gesprächsteil der App und der simulierte Monat, siehe Fund 7. Beleg: `crates/kaiwa-store/src/lib.rs`

**Abgelehnt**

- Keine. Im letzten Audit ist kein abgelehnter Fund vermerkt.
