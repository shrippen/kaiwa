#!/usr/bin/env python3
"""Draws the faces of the scenarios' characters (/LF118/): app/assets/faces/<face>-<mood>.svg.

Flat shapes in Kante colours only (Kante/tokens/palette.json, named per file in a comment).
The traits of each face are the table FACES; the face of a scenario is its field `face`.
Run `tools/gen-faces.py` after a change; the files are committed.
"""
import pathlib

OUT = pathlib.Path(__file__).resolve().parent.parent / "app/assets/faces"
MOODS = ("neutral", "happy", "thinking")

# Kante palette names -> values.
PALETTE = {
    "bg-void": "#141312",
    "bg0": "#282828",
    "bg1": "#3c3836",
    "bg2": "#504945",
    "fg0": "#fbf1c7",
    "fg1": "#ebdbb2",
    "fg2": "#d5c4a1",
    "fg3": "#a89984",
    "cyan": "#5ccfc4",
    "blue": "#83a598",
    "aqua": "#8ec07c",
    "green": "#b8bb26",
    "yellow": "#fabd2f",
    "orange": "#fe8019",
    "red": "#fb4934",
    "purple": "#d3869b",
    "blue-neutral": "#458588",
    "aqua-neutral": "#689d6a",
    "green-neutral": "#98971a",
    "cyan-neutral": "#3f9a94",
    "purple-neutral": "#b16286",
}

INK = "bg-void"
BACK = "bg1"
STROKE = 'stroke-linecap="round" fill="none"'

# face: (skin, hair style, hair colour, shirt, glasses)
FACES = {
    "kobayashi-mei": ("fg1", "long", "bg-void", "yellow", False),
    "nakamura-aki": ("fg2", "bob", "bg0", "blue", False),
    "sato-ken": ("fg1", "short", "bg-void", "aqua", False),
    "yamada-yui": ("fg1", "bun", "bg2", "orange", False),
    "morita-haruka": ("fg0", "long", "bg2", "cyan", False),
    "ishikawa": ("fg1", "bob", "bg-void", "fg0", True),
    "misaki": ("fg2", "long", "bg0", "purple", False),
    "okada": ("fg1", "short", "bg-void", "blue-neutral", True),
    "suzuki-father": ("fg2", "short", "fg3", "green", False),
    "yui": ("fg0", "bob", "bg-void", "yellow", False),
    "yamamoto": ("fg1", "bun", "bg-void", "aqua", True),
    "endo": ("fg2", "short", "bg2", "cyan", False),
    "fujii": ("fg1", "long", "bg-void", "orange", True),
    "ogawa": ("fg2", "bun", "fg3", "purple", False),
    "daiki": ("fg1", "short", "bg0", "red", False),
    "nishida": ("fg2", "short", "bg-void", "blue", True),
    "suzuki-mother": ("fg1", "bob", "fg3", "yellow", False),
    "aoi": ("fg0", "long", "bg2", "cyan", False),
    "nakajima": ("fg1", "bun", "bg-void", "blue-neutral", False),
    "hayashi": ("fg2", "short", "bg0", "aqua", True),
    "matsumoto": ("fg1", "bun", "fg3", "green", False),
    "kobayashi-shop": ("fg0", "bob", "bg0", "red", False),
    "takeda": ("fg1", "long", "bg-void", "purple", True),
    "uketsuke": ("fg2", "bun", "bg-void", "blue-neutral", False),
    "kenta": ("fg1", "short", "bg2", "orange", False),
    "yamada-elder": ("fg2", "short", "fg3", "aqua-neutral", True),
    "tanaka-yui": ("fg0", "long", "bg-void", "cyan", False),
    "kasse": ("fg1", "bob", "bg2", "green", False),
    "kellner": ("fg2", "short", "bg-void", "fg3", False),
    "schalter": ("fg1", "short", "bg0", "blue-neutral", True),
    "passantin": ("fg0", "bob", "bg2", "yellow", False),
    "ishida": ("fg2", "short", "bg-void", "green-neutral", False),
    "kimura": ("fg1", "short", "bg0", "cyan-neutral", False),
    "sakura": ("fg0", "long", "bg-void", "purple", False),
    "kellnerin": ("fg1", "bun", "bg0", "orange", False),
    "verkaeufer": ("fg2", "short", "bg2", "purple-neutral", False),
    "sato-colleague": ("fg1", "bob", "bg-void", "cyan", True),
    "tanaka-sensei": ("fg1", "short", "bg-void", "cyan", True),
}

# Hair behind the head, drawn before the shoulders.
BACK_HAIR = {
    "long": "M24 52 Q22 18 50 19 Q78 18 76 52 L82 96 H18 Z",
    "bob": "M23 56 Q21 18 50 19 Q79 18 77 56 Q77 68 70 70 H30 Q23 68 23 56 Z",
    "bun": "M41 22 A9 9 0 1 1 59 22 Z",
}
# Hair over the forehead.
FRONT_HAIR = "M26 50 Q24 20 50 21 Q76 20 74 50 Q66 36 50 36 Q34 36 26 50 Z"

EYES = {
    "neutral": '<circle cx="41" cy="52" r="3" fill="{ink}"/><circle cx="59" cy="52" r="3" fill="{ink}"/>',
    "happy": '<path d="M36 54 Q41 47 46 54 M54 54 Q59 47 64 54" stroke="{ink}" stroke-width="2.6" ' + STROKE + "/>",
    "thinking": '<circle cx="43" cy="50" r="3" fill="{ink}"/><circle cx="61" cy="50" r="3" fill="{ink}"/>',
}
BROWS = {
    "neutral": '<path d="M35 44 H47 M53 44 H65" stroke="{ink}" stroke-width="2.4" ' + STROKE + "/>",
    "happy": '<path d="M35 42 Q41 39 47 42 M53 42 Q59 39 65 42" stroke="{ink}" stroke-width="2.4" ' + STROKE + "/>",
    "thinking": '<path d="M35 45 H47 M53 40 Q59 37 65 41" stroke="{ink}" stroke-width="2.4" ' + STROKE + "/>",
}
MOUTHS = {
    "neutral": '<path d="M41 69 H59" stroke="{ink}" stroke-width="2.6" ' + STROKE + "/>",
    "happy": '<path d="M38 65 Q50 79 62 65 Z" fill="{ink}"/>',
    "thinking": '<path d="M44 70 Q50 67 58 69" stroke="{ink}" stroke-width="2.6" ' + STROKE + "/>",
}
# Three dots of a thought, over the head.
THOUGHT = (
    '<circle cx="70" cy="25" r="2" fill="{dot}"/><circle cx="75" cy="19" r="3" fill="{dot}"/>'
    '<circle cx="80" cy="13" r="3.5" fill="{dot}"/>'
)
GLASSES = (
    '<g stroke="{rim}" stroke-width="2" fill="none"><rect x="33" y="46" width="16" height="12" rx="3"/>'
    '<rect x="51" y="46" width="16" height="12" rx="3"/><path d="M49 51 H51"/></g>'
)


def hex_of(name):
    return PALETTE[name]


def draw(face, mood):
    skin, style, hair, shirt, glasses = FACES[face]
    used = {INK, BACK, skin, hair, shirt}
    ink = hex_of(INK)
    parts = [f'<circle cx="50" cy="50" r="50" fill="{hex_of(BACK)}"/>']
    parts.append('<g clip-path="url(#c)">')
    if style in BACK_HAIR:
        parts.append(f'<path d="{BACK_HAIR[style]}" fill="{hex_of(hair)}"/>')
    parts.append(f'<path d="M10 100 Q50 66 90 100Z" fill="{hex_of(shirt)}"/>')
    parts.append(f'<rect x="43" y="74" width="14" height="14" fill="{hex_of(skin)}"/>')
    parts.append(f'<ellipse cx="50" cy="53" rx="24" ry="28" fill="{hex_of(skin)}"/>')
    parts.append(f'<path d="{FRONT_HAIR}" fill="{hex_of(hair)}"/>')
    parts.append("</g>")
    parts.append(EYES[mood].format(ink=ink))
    parts.append(BROWS[mood].format(ink=ink))
    if glasses:
        # Rims in the shirt colour, as in the sketch; the cyan faces keep cyan.
        parts.append(GLASSES.format(rim=hex_of(shirt)))
    parts.append(MOUTHS[mood].format(ink=ink))
    if mood == "thinking":
        used.add("fg3")
        parts.append(THOUGHT.format(dot=hex_of("fg3")))
    names = ", ".join(f"{n} {hex_of(n)}" for n in sorted(used))
    return (
        f"<!-- {face}, {mood}. Kante colours: {names}. Made by tools/gen-faces.py. -->\n"
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" width="100" height="100">'
        '<defs><clipPath id="c"><circle cx="50" cy="50" r="50"/></clipPath></defs>'
        + "".join(parts)
        + "</svg>\n"
    )


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    files = []
    for face in FACES:
        for mood in MOODS:
            (OUT / f"{face}-{mood}.svg").write_text(draw(face, mood), encoding="utf8")
            files.append(f"faces/{face}-{mood}.svg")
    # Compiled in by app/build.rs, as qrc:/kaiwa/faces/<face>-<mood>.svg.
    lines = "".join(f"    <file>{f}</file>\n" for f in files)
    (OUT.parent / "faces.qrc").write_text(f'<RCC>\n  <qresource prefix="/kaiwa">\n{lines}  </qresource>\n</RCC>\n')


if __name__ == "__main__":
    main()
