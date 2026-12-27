use super::*;
use crate::{
    brand::{GOLD, MINT, MUTED, PAPER},
    canvas::{Canvas, rounded},
    render::{Gpu, Scene},
};
use game::FLOWER;
const COLORS: [(u32, u32); 6] = [
    (0x6ae4bf, 0x298878),
    (0xffb580, 0xc3694c),
    (0xb6a1ff, 0x6857b4),
    (0xff8fa9, 0xc64f7b),
    (0x7cd4fe, 0x4280bd),
    (0xffdc77, 0xc8913c),
];
fn flower(c: &mut Canvas, p: Vec2, r: f32) {
    for n in 0..6 {
        let q = p + Vec2::from_angle(n as f32 * std::f32::consts::TAU / 6.) * r * 0.6;
        c.dot(q.x, q.y, r * 0.37, PAPER, 255);
    }
    c.dot(p.x, p.y, r * 0.4, 0x954833, 255);
    c.dot(p.x, p.y, r * 0.28, 0xffcf50, 255);
}
fn block(c: &mut Canvas, p: Vec2, d: f32, tile: u8) {
    let (light, dark) = COLORS[(tile & 7) as usize - 1];
    let x = p.x - d * 0.5;
    let y = p.y - d * 0.5;
    let r = d * 0.22;
    c.fill(&rounded(x, y, d, d, r), dark, 255);
    c.fill(&rounded(x, y, d, d * 0.9, r), light, 255);
    c.line(
        &[(x + r, y + d * 0.1), (x + d - r, y + d * 0.1)],
        d * 0.05,
        0xffffff,
        92,
    );
    if tile & FLOWER != 0 {
        flower(c, p - Vec2::Y * d * 0.04, d * 0.34);
    }
}
pub fn marquee(c: &mut Canvas, x: f32) {
    for (i, row) in [
        [0, 3, 0, 0],
        [3, 3, 3, 0],
        [1, 0, 2, 2],
        [1, 1, 2 + FLOWER, 2],
    ]
    .iter()
    .enumerate()
    {
        for (j, &v) in row.iter().enumerate() {
            if v > 0 {
                block(
                    c,
                    vec2(x + (j as f32 - 1.5) * 87., 313. + (i as f32 - 1.5) * 86.),
                    81.,
                    v,
                );
            }
        }
    }
}
fn vine(c: &mut Canvas, x: f32, y: f32, sign: f32) {
    let mut p = vec2(x, y);
    for i in 0..10 {
        let a = i as f32 * 0.18;
        let q = p + vec2(sign * a.sin(), -a.cos()) * 32.;
        c.line(&[(p.x, p.y), (q.x, q.y)], 3., 0x39766b, 200);
        let d = vec2(sign * if i % 2 == 0 { 1. } else { -1. }, -0.8);
        let pts = [
            q,
            q + d * 15. + d.perp() * 9.,
            q + d * 33.,
            q + d * 12. - d.perp() * 8.,
        ];
        c.poly(
            &pts.map(|v| (v.x, v.y)),
            if i % 2 == 0 { 0x336e64 } else { 0x275858 },
        );
        if i == 4 || i == 9 {
            flower(c, q, 10.);
        }
        p = q;
    }
}
impl Bloom {
    fn paint(&self, gpu: &Gpu) {
        let mut c = Canvas::new(1200, 800, 2);
        let f = &gpu.fonts;
        let g = self.garden();
        let hot = self.target();
        let full = rounded(0., 0., 1200., 800., 0.);
        c.gradient(
            &full,
            0.,
            800.,
            &[(0., 0x10343e), (0.6, 0x102832), (1., 0x102339)],
        );
        vine(&mut c, 1192., 757., -1.);
        vine(&mut c, 6., 356., 1.);
        for i in 0..50 {
            c.dot(
                (i * 439 % 1200) as f32,
                (i * i * 29 % 800) as f32,
                1.5,
                GOLD,
                94,
            );
        }
        c.fill(&rounded(0., 0., 1200., 94., 0.), 0x0b212d, 255);
        HOME.draw(&mut c, hot == Some(Action::Home));
        c.text(&f.serif, "Bloom Blocks", 226., 46., 36., PAPER, -1.);
        flower(&mut c, vec2(378., 47.), 15.);
        c.text(&f.sans, "SCORE", 551., 28., 13., MINT, 2.);
        c.text(&f.sans, &g.score.to_string(), 551., 60., 30., PAPER, 0.);
        for (a, x, y, w) in BUTTONS {
            let best = format!("Best   {}", self.table().best());
            let label = match a {
                Action::Free => "Free Play",
                Action::Daily => "Daily",
                Action::Scores => &best,
                Action::Undo => "Undo",
                Action::New if g.over => "Play again",
                Action::New if g.daily => "Retry daily",
                Action::New => "New board",
                Action::Pause => "Pause",
                Action::Sound => {
                    if self.muted {
                        "FX off"
                    } else {
                        "FX on"
                    }
                }
                _ => continue,
            };
            let selected = matches!((a, self.mode), (Action::Daily, 1) | (Action::Free, 0));
            let rect = rounded(x - w * 0.5, y - 23., w, 46., 15.);
            c.fill(&rect, if selected { MINT } else { 0x264754 }, 255);
            if hot == Some(a) {
                c.stroke(&rect, 2.5, GOLD, 255);
            }
            c.text(
                &f.sans,
                label,
                x,
                y,
                18.,
                if selected {
                    0x102833
                } else if !self.enabled(a) {
                    0x82a1aa
                } else {
                    PAPER
                },
                0.,
            );
        }
        c.fill(&rounded(48., 112., 600., 600., 24.), 0x081d29, 255);
        for i in 0..9 {
            let p = center(i % 3 * 3 + i / 3 * 27 + 10);
            c.fill(
                &rounded(p.x - 94., p.y - 94., 188., 188., 15.),
                if i % 2 == 0 { 0x315463 } else { 0x254150 },
                255,
            );
        }
        for (i, &tile) in g.board.iter().enumerate() {
            let p = center(i);
            if tile == 0 {
                c.fill(&rounded(p.x - 29., p.y - 29., 58., 58., 11.), 0x091f2c, 116);
                c.dot(p.x, p.y, 2., 0x81b8bf, 105);
            } else {
                block(&mut c, p, 58., tile);
            }
        }
        let mut forecast = None;
        if !g.over
            && (!self.preview_hidden || self.cursor.is_some())
            && let Some(at) = self.aim()
            && let Some(piece) = g.tray[self.slot]
        {
            forecast = g.preview(self.slot, at).map(|v| v.1);
            let ok = forecast.is_some();
            for (n, &(dx, dy)) in piece.cells.iter().enumerate() {
                let p = center(at + dx + dy * SIDE);
                let rect = rounded(p.x - 28., p.y - 28., 56., 56., 11.);
                let ink = if ok {
                    COLORS[piece.color as usize - 1].0
                } else {
                    0xff7785
                };
                c.fill(&rect, ink, 105);
                c.stroke(&rect, 3., ink, 255);
                if ok && piece.tile(n) & FLOWER != 0 {
                    flower(&mut c, p, 16.);
                }
            }
            if let Some(result) = &forecast {
                for &i in &result.cleared {
                    let p = center(i);
                    c.stroke(&rounded(p.x - 29., p.y - 29., 58., 58., 11.), 3., GOLD, 255);
                }
            }
        }
        let heading = if g.over && g.turns() == DAILY_MOVES && g.daily {
            "Daily complete".into()
        } else if g.over {
            "No more moves".into()
        } else if g.daily {
            if g.turns() + 1 == DAILY_MOVES {
                "Last piece".into()
            } else {
                format!("{} pieces left", DAILY_MOVES - g.turns())
            }
        } else {
            "Your pieces".into()
        };
        c.text(&f.serif, &heading, PANEL, 227., 31., PAPER, -0.8);
        let subtitle = if g.over {
            format!("{} points in {} moves", g.score, g.turns())
        } else if g.daily {
            format!("Daily #{}    ·    Same pieces for everyone", g.seed)
        } else {
            "Use all three to get a fresh set".into()
        };
        c.text(&f.sans, &subtitle, PANEL, 265., 17., MUTED, 0.);
        for (i, slot) in g.tray.iter().enumerate() {
            let x = tray_x(i);
            let tile = rounded(x - 72., 299., 144., 144., 20.);
            let selected = i == self.slot && !g.over;
            c.fill(&tile, if selected { 0x355963 } else { 0x0e2632 }, 255);
            let enabled = self.enabled(Action::Piece(i));
            let edge = if hot == Some(Action::Piece(i)) {
                PAPER
            } else if selected {
                GOLD
            } else {
                0x426570
            };
            c.stroke(&tile, if selected { 3. } else { 1.5 }, edge, 255);
            if let Some(p) = slot {
                let (w, h) = p.size();
                let d = if w.max(h) == 4 { 28. } else { 33. };
                for (n, &(dx, dy)) in p.cells.iter().enumerate() {
                    let pos = vec2(x, 371.)
                        + d * vec2(
                            dx as f32 - (w - 1) as f32 * 0.5,
                            dy as f32 - (h - 1) as f32 * 0.5,
                        );
                    block(&mut c, pos, d - 2., p.tile(n));
                }
                if !enabled {
                    c.fill(&tile, 0x0e2632, 180);
                }
            } else {
                c.text(&f.sans, "Placed", x, 371., 15., 0x82a1aa, 0.);
            }
            if self.prompts == Prompts::Keyboard {
                c.text(
                    &f.sans,
                    &(i + 1).to_string(),
                    x,
                    463.,
                    14.,
                    if selected { GOLD } else { MUTED },
                    0.,
                );
            }
        }
        c.fill(&rounded(678., 492., 456., 139., 20.), 0x0b2230, 240);
        flower(&mut c, vec2(711., 526.), 15.);
        c.label(&f.sans, "Clear a flower for +75", 738., 526., 19., GOLD);
        c.label(
            &f.sans,
            "Fill rows, columns or 3 × 3 gardens.",
            702.,
            565.,
            18.,
            PAPER,
        );
        c.label(
            &f.sans,
            "Clear several together for a bigger bonus.",
            702.,
            598.,
            17.,
            MUTED,
        );
        let hint = self.prompts.choose(
            "1–3  Select     Arrows  Move     Space  Place     Z  Undo     D  Switch mode",
            "Stick  Move     A  Place     X  Next piece     Y  Undo     LB  Switch mode",
            "Tap a piece, then tap a cell. You can also drag a piece onto the board.",
        );
        c.text(&f.sans, hint, 411., 754., 16., MUTED, 0.);
        let feedback = if self.failed {
            "Save unavailable".into()
        } else if let Some(h) = forecast {
            format!("This move   +{} points", h.points)
        } else if self.harvest.points > 0 {
            format!(
                "+{} points   ·   Clears  {}   ·   Flowers  {}",
                self.harvest.points, self.harvest.groups, self.harvest.flowers
            )
        } else {
            "No timer   ·   Auto-save on".into()
        };
        c.text(
            &f.sans,
            &feedback,
            PANEL,
            754.,
            16.,
            if self.failed { GOLD } else { MINT },
            0.,
        );
        if self.confirm {
            c.fill(&full, 0x051623, 193);
            c.fill(&rounded(330., 290., 540., 220., 22.), 0x173948, 255);
            c.text(&f.serif, "Start over?", 600., 343., 32., PAPER, 0.);
            c.text(
                &f.sans,
                "This replaces your current board in this mode.",
                600.,
                391.,
                17.,
                MUTED,
                0.,
            );
            for (a, x, label) in [
                (Action::Cancel, 496., "Keep playing"),
                (Action::Confirm, 704., "Start over"),
            ] {
                let rect = rounded(x - 92., 425., 184., 50., 15.);
                c.fill(&rect, if a == Action::Cancel { MINT } else { GOLD }, 255);
                if hot == Some(a) {
                    c.stroke(&rect, 3., PAPER, 255);
                }
                c.text(&f.sans, label, x, 450., 17., 0x102833, 0.);
            }
        }
        self.table().draw(
            &mut c,
            f,
            if g.daily {
                "BLOOM BLOCKS   ·   DAILY"
            } else {
                "BLOOM BLOCKS   ·   FREE PLAY"
            },
            "MOVES",
            self.paused,
            self.prompts,
        );
        gpu.circuit(&c.img);
    }
    pub fn render(&mut self, gpu: &Gpu, w: u32, h: u32) -> Scene {
        if self.dirty || self.prompts != gpu.prompts {
            self.prompts = gpu.prompts;
            self.paint(gpu);
            self.dirty = false;
        }
        let mut s = Scene::arcade(w, h, true);
        if self.age < 0.55 && !self.paused && !self.confirm && !self.table().visible() {
            let u = self.age / 0.55;
            for &i in &self.harvest.cleared {
                let p = center(i);
                for j in 0..5 {
                    let dir = Vec2::from_angle(j as f32 * 1.257 + i as f32);
                    s.light(
                        p + dir * 32. * u,
                        8. * (1. - u),
                        25.,
                        if j % 2 == 0 { GOLD } else { MINT },
                        1. - u,
                    );
                }
            }
        }
        s
    }
}
