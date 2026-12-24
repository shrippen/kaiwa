# Kaiwa

*Arbeitstitel.* Japanisch sprechen und verstehen üben, im Gespräch mit einer KI, mit Verbesserungsvorschlägen und einer Schwierigkeit, die mitwächst. Vorbilder sind Jumpspeak (Gespräch zuerst) und Duolingo (kleine Schritte, Lernpfad). Desktop-App in Rust und Qt 6 / Kirigami, GUI aus [Kante](https://github.com/shrippen/Kante). Unter Linux gebaut und geprüft; Windows, macOS, Android und das Plasmoid für Kurzsitzungen gibt es noch nicht.

Pläne und offene Arbeit: Issues auf Gitea.

## Funktionen

- Einstufung per Gespräch, Lernpfad mit N5- und N4-Einheiten, freies Gespräch.
- Gespräch gesprochen (Push-to-Talk oder Freisprechen) oder getippt, mit Hilfe in Stufen und Korrekturen.
- Stimme der Figur (Übergangsstimme Kokoro) und Hinweise zu Moren-Längen.
- Wörter nachschlagen (Lesung, Bedeutung, Tonhöhenakzent) und wiederholen (FSRS).
- Tagesziel, Serie und Statistik.
- Tutor wählbar: Ollama, LM Studio, Anthropic, OpenRouter, OpenAI, Gemini, Mistral oder ein eigener OpenAI-kompatibler Server.
- Spracherkennung und Stimme laufen lokal; die Modelle lädt man in den Einstellungen.
- Abgleich zwischen Geräten über einen Ordner oder WebDAV, verschlüsselt, ohne Kaiwa-Server.

## Starten

```sh
./start.sh                # App mit dem eigenen Profil
./start.sh demo [de|en]   # App mit frischem Demo-Profil (temporär)
./start.sh sim            # QA-Personas im Textmodus (kaiwa-sim run)
./start.sh check          # Strukturgrenzen, fmt, clippy, Tests, Personas wie in der CI
```

Voraussetzungen und Sprachmodell: [app/README.md](app/README.md).

- [Aufbau](ARCHITECTURE.md)
- [Entscheidungen und Erfahrungen](spec/ENTSCHEIDUNGEN.md)
- [Lastenheft](spec/LASTENHEFT.md)
- [Gestaltung der Figuren und Orte](spec/GESTALTUNG.md)
- [QA-Personas](qa/README.md)

Lizenz: [MIT](LICENSE). Sprachdaten (JMdict, KANJIDIC2 u. a.) stehen unter eigenen Lizenzen, siehe `NOTICE`.
