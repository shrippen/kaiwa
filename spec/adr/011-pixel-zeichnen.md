# ADR-011: Figuren und Orte werden in Rust gezeichnet

**Status:** Angenommen · **Bezug:** /LF118/, /LF119/

## Kontext

Die Pixelporträts wurden in QML-JavaScript gezeichnet. Gemessen kostete ein Bild dort 40 bis 74 ms, bei 25 Bildern pro Sekunde sind 40 ms da. Dazu kommen ganze Orte mit der Figur darin.

## Entscheidung

- Die Engine `app/src/pixel` (ohne Qt, ohne Dateien, ohne Uhr) zeichnet RGBA; ein Bild braucht unter 1 ms.
- `app/src/pixelview.rs` stellt sie als QML-Elemente `PixelStage` (Ort mit Figur) und `PixelHead` (Figur allein) bereit. Die Takte gibt QML vor; ohne Bewegung läuft kein Timer.
- Das Zeichnen übernimmt die kleine C++-Basisklasse `app/src/pixelitem.h`: Qt übergibt beim Malen einen rohen Zeiger, den Rust nur mit eigenem `unsafe` nutzen könnte.
- Ein noch nicht gezeichneter Ort behält das lebende Gesicht und das flache Ortsbild.

## Folgen

- Die Figuren werden mit `cargo test -p kaiwa-app` geprüft, die QML-Tests nur noch das Verhalten der Elemente.
- Ein einzelnes Gesicht bewegt nur noch den Mund; es blinzelt nicht.
