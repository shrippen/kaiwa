#!/usr/bin/env bash
# Makes app/src/pixel/glyphs.rs: the letters of the pixel places as dots, rasterised from
# DotGothic16 (SIL Open Font License) by headless Chromium, so the app needs neither the
# font nor a text rasteriser. A new text or size in a place goes into PAIRS.
#
#   tools/pixel-glyphs.sh          needs network, curl, chromium, rustfmt
set -euo pipefail

# text and size in dots, as the places draw them
PAIRS='["会",7],["会",17],["お",9],["で",9],["ん",9],["にゃ！",9],["ATM",8],["キンコン",9],["ラーメン",7]'
# the classroom's chalk, letter by letter
PAIRS="$PAIRS,"'["よ",13],["く",13],["で",13],["き",13],["ま",13],["し",13],["た",13],["あ",13],["い",13],["う",13],["え",13],["お",13]'
# the street: bath house, sweet shop, ice flag, post box, its cat
PAIRS="$PAIRS,"'["ゆ",7],["ゆ",12],["だがしや",10],["氷",8],["〒",7],["にゃ",9]'
# the restaurant: drinks machine, call button, robot
PAIRS="$PAIRS,"'["ドリンク",7],["ピンポン",9],["にゃん",9]'
# the inn: bamboo, raccoon dog, scroll
PAIRS="$PAIRS,"'["コン",9],["ポン",9],["花",8],["月",8]'
# the festival: its stalls and the drum
PAIRS="$PAIRS,"'["たこやき",9],["わたあめ",10],["お面",10],["ドン",9]'
# the clinic's eye chart and what is said there
PAIRS="$PAIRS,"'["よ",8],["くみ",7],["えた",7],["カタカタ",9],["いたい",9]'
# the station's signs
PAIRS="$PAIRS,"'["キヨスク",7],["かいわ",11],["あおば",11],["みどり",7],["さくら",7],["のりば",8]'
# the classroom's motto and the rest of its chalk
PAIRS="$PAIRS,"'["なかよく",10],["か",13]'
# the greengrocer's signs
PAIRS="$PAIRS,"'["パン",7],["花",7],["百円",7],["百円",9],["や",7],["お",7],["福",7],["くじ",7],["大当たり",9]'
# the clothes shop's price tag
PAIRS="$PAIRS,"'["半額",9],["新作",9]'
# the izakaya: its curtain, lantern, barrel and the menu, letter by letter
PAIRS="$PAIRS,"'["居",9],["酒",9],["屋",9],["酒",14],["寿",16]'
PAIRS="$PAIRS,"'["や",9],["き",9],["と",9],["り",9],["え",9],["だ",9],["ま",9],["め",9],["さ",9],["し",9]'
PAIRS="$PAIRS,"'["み",9],["か",9],["ら",9],["あ",9],["げ",9]'
CSS='https://fonts.googleapis.com/css2?family=DotGothic16'

root=$(cd "$(dirname "$0")/.." && pwd)
out="$root/app/src/pixel/glyphs.rs"
# Not in /tmp unless TMPDIR says so.
work=$(mktemp -d -p "${TMPDIR:-$HOME/.cache}")
trap 'rm -rf "$work"' EXIT

# Without a browser's user agent the service names one TrueType file with every glyph.
url=$(curl -fsS "$CSS" | grep -o 'https://[^)]*\.ttf' | head -1)
curl -fsS -o "$work/font.ttf" "$url"

{
  printf '<!doctype html><meta charset=utf-8><body><pre></pre><script>\nconst PAIRS=[%s];\n' "$PAIRS"
  printf "const FONT='data:font/ttf;base64,%s';\n" "$(base64 -w0 "$work/font.ttf")"
  cat <<'JS'
new FontFace('DotGothic16', `url(${FONT})`).load().then((face) => {
  document.fonts.add(face);
  const c = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
  const rows = PAIRS.map(([text, px]) => {
    const w = px * text.length + 4, h = px + 6;
    c.canvas.width = w; c.canvas.height = h;
    c.font = `${px >= 9 ? '' : 'bold '}${px}px DotGothic16`;
    c.textBaseline = 'top'; c.fillStyle = '#fff'; c.fillText(text, 0, 1);
    const d = c.getImageData(0, 0, w, h).data, dots = [];
    for (let i = 0; i < w * h; i++) if (d[i * 4 + 3] > 105) dots.push(i % w, Math.floor(i / w));
    return `    ("${text}", ${px}, &[${dots.join(', ')}]),`;
  });
  document.querySelector('pre').textContent = [
    '//! Made by `tools/pixel-glyphs.sh`; do not edit.',
    '//!',
    '//! Letters of DotGothic16 (c) The DotGothic16 Project Authors, SIL Open Font License 1.1.',
    '',
    '/// Text, size, and the set dots as `x, y` pairs.',
    '// One line a glyph, so that the file stays within the structure limits.',
    '#[rustfmt::skip]',
    "pub(super) const GLYPHS: &[(&str, u32, &[u8])] = &[",
    ...rows,
    '];',
  ].join('\n');
});
JS
  printf '</script>\n'
} > "$work/page.html"

env -u DISPLAY -u WAYLAND_DISPLAY timeout 60 chromium --headless=new --disable-gpu --mute-audio \
  --user-data-dir="$work/chromium" --virtual-time-budget=5000 --dump-dom "file://$work/page.html" \
  2>/dev/null \
  | sed -n '/<pre>/,/<\/pre>/p' \
  | sed -e 's/.*<pre>//' -e 's/<\/pre>.*//' -e 's/&amp;/\&/g' > "$out"

grep -q GLYPHS "$out"
rustfmt "$out"
