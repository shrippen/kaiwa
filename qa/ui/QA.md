# Aufgaben für QA-Runden

Jede Aufgabe nennt ein Ziel in den Worten der Persona, nie den Weg und nie den Namen eines
Bedienelements. Die Testperson bekommt nur die Spalte „Aufgabe“. Endzustand und Bezug sind für
den Overseer. Ablauf der Runde: Skill `qa-personas`; Sitzung: `scripts/qa-session.sh`.
Berichte: `qa/ui/RUNDE-<n>.md`.

## Abdeckung

| Id | Persona | Aufgabe | Bezug | Endzustand |
|---|---|---|---|---|
| A-01 | Hinnerk | Du willst heute zum ersten Mal üben. Fang ein Gespräch an und stell dich mit deinem Namen vor. | /LF120/, /LF600/ | Ein Gespräch ist gespeichert, mit einem Zug des Lernenden. |
| A-02 | Hinnerk | Die Punkte und die Serie stören dich. Sorg dafür, dass du sie nicht mehr siehst. | /LF603/, /LF602/ | Gamification aus; nach Neustart keine XP auf Heute. |
| A-03 | Mara | Du hast vier Minuten. Wiederhol, was heute fällig ist. | /LF230/ | Fällige Karten beantwortet, Zähler auf dem Reiter gesunken. |
| A-04 | Mara | Mitten im Gespräch klingelt das Telefon. Hör auf und mach später genau dort weiter. | /LF103/ | Nach Neustart läuft dasselbe Gespräch mit allen Zügen weiter. |
| A-05 | Theo | Die Korrektur deines letzten Satzes stimmt nicht. Sag das dem Programm. | /LF305/ | Widerspruch gespeichert, Korrektur markiert. |
| A-06 | Theo | Finde heraus, was ein Wort in der Antwort der Figur heißt und wie man es betont. | /LF321/ | Popup mit Bedeutung und Akzent gesehen (Bild). |
| A-07 | Mara | Sieh nach, wie viel du diese Woche gesprochen hast und was du oft falsch machst. | /LF604/ | Bild der Seite mit Wochenzahlen und Fehlerarten. |
| A-08 | Theo | Lege eine Sicherung aller deiner Daten an. | /LF710/ | Exportdatei im Arbeitsordner der Sitzung. |

## Kette

| Id | Persona | Aufgabe | Bezug | Endzustand |
|---|---|---|---|---|
| K-01 | Mara | Mach ein Gespräch fertig, sieh dir an, was du dabei gelernt hast, wiederhole die neuen Wendungen und schau, ob dein Tagesziel erreicht ist. | /LF310/, /LF230/, /LF601/ | Bilanz gesehen, Wiederholung beantwortet, Tagesziel auf Heute aktualisiert. |
| K-02 | Hinnerk | Mach die Schrift größer, übe ein Gespräch und finde danach auf dem Lernpfad, was als Nächstes dran ist. | /LL202/, /LF600/ | Schrift 160 %, Gespräch gespeichert, nächste Einheit markiert. |

## Frei

| Id | Persona | Aufgabe |
|---|---|---|
| F-01 | jede | Zehn Minuten: Was würdest du als Nächstes versuchen? Sag laut, was du erwartest, bevor du klickst. |

## Probelauf (erste Runde)

Eine Persona (Mara), drei Aufgaben: A-03, A-04, K-01. Danach Briefing und Werkzeug nachschärfen.
