//! What people wear at work: name tag, pens, vest, bow tie, whistle, chain.

use super::canvas::{Canvas, paint};
use super::cast::Person;
use super::figure::{Part, Pose};
use super::look::Mat;

/// `sway` is how far the loose things have swung.
pub(super) fn draw(c: &mut Canvas, person: &Person, pose: &Pose, sway: f64) {
    match person.id {
        "kasse" => cashier(c, pose, sway),
        "kellner" => waiter(c, pose, sway),
        "schalter" => clerk(c, pose, sway),
        _ => {}
    }
}

fn area<const N: usize>(c: &mut Canvas, pose: &Pose, points: [f64; N], mat: Mat, light: f64) {
    let chest = |x, y| pose.chest(x, y);
    c.fill(
        &[points],
        paint(mat, light).on(pose.owner(Part::Clothes)),
        &chest,
    );
}

fn line(c: &mut Canvas, pose: &Pose, points: &[f64], width: f64, mat: Mat, light: f64) {
    let chest = |x, y| pose.chest(x, y);
    c.stroke(
        points,
        width,
        paint(mat, light).on(pose.owner(Part::Clothes)),
        &chest,
    );
}

fn button(c: &mut Canvas, pose: &Pose, round: [f64; 4], mat: Mat, light: f64) {
    let chest = |x, y| pose.chest(x, y);
    c.oval(
        round,
        paint(mat, light).on(pose.owner(Part::Clothes)),
        &chest,
    );
}

fn cashier(c: &mut Canvas, pose: &Pose, sway: f64) {
    // The name tag hangs loose.
    let tag = |x: f64, y: f64| pose.chest(x + 34.0 + (y - 188.0) * sway * 0.35, y);
    let card = [[-15.0, 188.0, 15.0, 188.0, 15.0, 206.0, -15.0, 206.0]];
    c.fill(
        &card,
        paint(Mat::White, 0.75).on(pose.owner(Part::Clothes)),
        &tag,
    );
    let stripe = [[-15.0, 188.0, 15.0, 188.0, 15.0, 193.0, -15.0, 193.0]];
    c.fill(
        &stripe,
        paint(Mat::Orange, 0.6).on(pose.owner(Part::Clothes)),
        &tag,
    );
    let name = [-9.0, 199.0, 8.0, 199.0];
    c.stroke(
        &name,
        1.0,
        paint(Mat::Ink, 0.5).on(pose.owner(Part::Clothes)),
        &tag,
    );
    let (x, y) = tag(-9.0, 202.0);
    c.point(x, y, paint(Mat::Ink, 0.5));

    button(c, pose, [-34.0, 222.0, 5.0, 5.0], Mat::Red, 0.7);

    // Apron straps darken the shirt.
    let chest = |x, y| pose.chest(x, y);
    c.crease(&[-46.0, 154.0, -30.0, 226.0], 1.2, &chest);
    c.crease(&[46.0, 154.0, 30.0, 226.0], 1.2, &chest);
}

fn waiter(c: &mut Canvas, pose: &Pose, sway: f64) {
    #[rustfmt::skip]
    let (left, right) = (
        [-72.0, 176.0, -34.0, 152.0, -6.0, 232.0, -72.0, 240.0],
        [72.0, 176.0, 34.0, 152.0, 6.0, 232.0, 72.0, 240.0],
    );
    area(c, pose, left, Mat::Dark, 0.42);
    area(c, pose, right, Mat::Dark, 0.32);

    let q = sway * 5.0;
    let shirt = [-26.0, 144.0, 26.0, 144.0, 16.0, 186.0, -16.0, 186.0];
    area(c, pose, shirt, Mat::White, 0.7);
    #[rustfmt::skip]
    let tie = [
        -24.0, 146.0 + q, 0.0, 156.0, 24.0, 146.0 - q, 24.0, 170.0 - q, 0.0, 160.0,
        -24.0, 170.0 + q,
    ];
    area(c, pose, tie, Mat::RedD, 0.6);
    button(c, pose, [0.0, 158.0, 5.0, 6.0], Mat::Red, 0.5);
    for y in [188.0, 206.0, 224.0] {
        let (x, y) = pose.chest(0.0, y);
        c.point(x, y, paint(Mat::Ink, 0.5));
    }
    let chain = [-52.0, 206.0, -40.0, 216.0 + sway.abs() * 3.0, -24.0, 204.0];
    line(c, pose, &chain, 1.0, Mat::Yellow, 0.8);
}

fn clerk(c: &mut Canvas, pose: &Pose, sway: f64) {
    let cord = [
        -26.0,
        160.0,
        -16.0 + sway * 8.0,
        206.0,
        -8.0 + sway * 12.0,
        208.0,
        18.0,
        166.0,
    ];
    line(c, pose, &cord, 1.0, Mat::White, 0.6);
    let (a, b) = (sway * 10.0, sway * 11.0);
    #[rustfmt::skip]
    let whistle = [-22.0 + a, 202.0, -6.0 + a, 202.0, -6.0 + b, 212.0, -22.0 + b, 212.0];
    area(c, pose, whistle, Mat::Yellow, 0.8);
    let badge = [42.0, 186.0, 66.0, 184.0, 66.0, 192.0, 42.0, 194.0];
    area(c, pose, badge, Mat::Yellow, 0.7);
    for y in [214.0, 232.0] {
        button(c, pose, [44.0, y, 4.0, 4.0], Mat::Yellow, 0.7);
    }
}
