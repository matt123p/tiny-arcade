//! The same little drawings in felt tip on the notes and in chalk on the board.
use super::*;

pub(super) fn flag(c: &mut Canvas, ink: u32) {
    c.line(&[(-10., 12.), (-13., -12.)], 2.6, ink, 255);
    let corner = |i: usize, j: usize| {
        let y = j as f32 * 5.;
        (
            i as f32 * 5. - 12. + y * 0.12,
            y - 11. + [0., -1., -1., 0., 2., 1.][i],
        )
    };
    for i in 0..5 {
        for j in 0..3 {
            c.poly(
                &[
                    corner(i, j),
                    corner(i + 1, j),
                    corner(i + 1, j + 1),
                    corner(i, j + 1),
                ],
                if (i + j) % 2 == 0 { ink } else { PAPER },
            );
        }
    }
    c.line(&[(-18., -5.), (-22., -6.)], 2., ink, 220);
    c.line(&[(17., -11.), (20., -15.)], 2., ink, 220);
}

pub(super) fn turn(c: &mut Canvas, ink: u32) {
    c.line(
        &[
            (-17., -8.),
            (-4., -9.),
            (3., -8.),
            (9., -4.),
            (11., 2.),
            (10., 11.),
        ],
        3.5,
        ink,
        246,
    );
    c.line(&[(3., 3.), (10., 12.), (18., 4.)], 3.5, ink, 246);
    c.line(&[(-14., -3.), (-5., -4.)], 1.6, ink, 196);
}

pub(super) fn racer(c: &mut Canvas, ink: u32, paint: u32) {
    let body = path(
        &[
            (-15., 4.),
            (-14., -4.),
            (-9., -4.),
            (-5., -11.),
            (4., -10.),
            (9., -4.),
            (16., -2.),
            (17., 4.),
            (-15., 4.),
        ],
        true,
    );
    c.fill(&body, paint, 190);
    c.stroke(&body, 1.8, ink, 250);
    c.line(&[(-9., -4.), (9., -4.)], 1.6, ink, 239);
    c.line(&[(0., -10.), (0., -4.)], 1.4, ink, 239);
    for x in [-9., 10.] {
        c.dot(x, 5., 4.6, ink, 253);
        c.dot(x, 5., 1.8, paint, 255);
    }
    c.line(&[(-18., -4.), (-25., -5.)], 2., ink, 219);
    c.line(&[(-19., 1.), (-23., 1.)], 1.6, ink, 190);
}

pub(super) fn cup(c: &mut Canvas, ink: u32) {
    for side in [-1., 1.] {
        c.line(
            &[
                (10. * side, -9.),
                (16. * side, -9.),
                (15. * side, -3.),
                (11. * side, 0.),
                (7. * side, 0.),
            ],
            2.,
            ink,
            249,
        );
    }
    let bowl = path(
        &[
            (-10., -12.),
            (10., -12.),
            (8., -1.),
            (3., 4.),
            (-3., 4.),
            (-8., 0.),
        ],
        true,
    );
    c.fill(&bowl, GOLD, 253);
    c.stroke(&bowl, 2., ink, 253);
    c.line(&[(0., 4.), (0., 11.)], 2.5, ink, 255);
    c.line(&[(-7., 12.), (7., 11.)], 2.5, ink, 255);
    c.star(0., -5., 4.5, PAPER);
}

pub(super) fn chalkboard(c: &mut Canvas, f: &Fonts) {
    let t = c.t;
    c.t = t
        .pre_translate(306., 237.)
        .pre_rotate(-8.)
        .pre_scale(2.35, 2.35);
    racer(c, PAPER, 0xf889a5);
    c.t = t.pre_translate(550., 211.).pre_rotate(-7.);
    c.text(&f.sans, "GO!", 0., 0., 24., GOLD, 2.);
    c.line(&[(-25., 13.), (10., 15.), (28., 14.)], 3., PAPER, 212);
    c.t = t
        .pre_translate(944., 229.)
        .pre_rotate(3.)
        .pre_scale(2.6, 2.6);
    turn(c, MINT);
    c.t = t.pre_translate(959., 518.).pre_rotate(6.);
    c.text(&f.sans, "EASY!", 0., 0., 26., PAPER, 1.5);
    c.t = t
        .pre_translate(965., 575.)
        .pre_rotate(90.)
        .pre_scale(2.4, 2.4);
    turn(c, 0xffaacc);
    c.t = t.pre_translate(249., 595.).pre_rotate(-8.);
    c.text(&f.sans, "3 LAPS", 0., 0., 21., PAPER, 2.);
    c.t = t
        .pre_translate(249., 546.)
        .pre_rotate(-5.)
        .pre_scale(1.9, 1.9);
    cup(c, PAPER);
    c.t = t;
}
