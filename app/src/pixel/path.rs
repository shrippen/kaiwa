//! Outlines written as SVG path data (`M`, `L`, `C`, `Q`, `Z`), flattened to points.

/// The points of one stroke: `x0, y0, x1, y1, …`.
pub(super) type Line = Vec<f64>;

// Straight pieces per curve.
const CUBIC_STEPS: u32 = 8;
const QUAD_STEPS: u32 = 6;

/// One line per `M`. Example: `"M0,0L4,0ZM1,1Q2,3 3,1"` gives two.
pub(super) fn parse(data: &str) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let mut pen = (0.0, 0.0);
    let is_command = |c: char| matches!(c, 'M' | 'L' | 'C' | 'Q' | 'Z');

    let starts: Vec<usize> = data.match_indices(is_command).map(|(i, _)| i).collect();
    for (n, &at) in starts.iter().enumerate() {
        let end = starts.get(n + 1).copied().unwrap_or(data.len());
        let values = numbers(&data[at + 1..end]);
        match &data[at..at + 1] {
            "M" => {
                lines.push(values.clone());
                pen = last_point(&values, pen);
            }
            "L" => {
                extend(&mut lines, &values);
                pen = last_point(&values, pen);
            }
            "C" => {
                for v in values.chunks_exact(6) {
                    pen = cubic(&mut lines, pen, v);
                }
            }
            "Q" => {
                for v in values.chunks_exact(4) {
                    pen = quad(&mut lines, pen, v);
                }
            }
            _ => {}
        }
    }
    lines
}

fn numbers(text: &str) -> Vec<f64> {
    text.split([',', ' '])
        .filter_map(|part| part.parse().ok())
        .collect()
}

fn last_point(values: &[f64], pen: (f64, f64)) -> (f64, f64) {
    match values {
        [.., x, y] => (*x, *y),
        _ => pen,
    }
}

fn extend(lines: &mut [Line], values: &[f64]) {
    if let Some(line) = lines.last_mut() {
        line.extend_from_slice(values);
    }
}

fn cubic(lines: &mut [Line], (x, y): (f64, f64), v: &[f64]) -> (f64, f64) {
    for k in 1..=CUBIC_STEPS {
        let t = f64::from(k) / f64::from(CUBIC_STEPS);
        let u = 1.0 - t;
        let px = u * u * u * x + 3.0 * u * u * t * v[0] + 3.0 * u * t * t * v[2] + t * t * t * v[4];
        let py = u * u * u * y + 3.0 * u * u * t * v[1] + 3.0 * u * t * t * v[3] + t * t * t * v[5];
        extend(lines, &[px, py]);
    }
    (v[4], v[5])
}

fn quad(lines: &mut [Line], (x, y): (f64, f64), v: &[f64]) -> (f64, f64) {
    for k in 1..=QUAD_STEPS {
        let t = f64::from(k) / f64::from(QUAD_STEPS);
        let u = 1.0 - t;
        let px = u * u * x + 2.0 * u * t * v[0] + t * t * v[2];
        let py = u * u * y + 2.0 * u * t * v[1] + t * t * v[3];
        extend(lines, &[px, py]);
    }
    (v[2], v[3])
}
