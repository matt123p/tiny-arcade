use crate::{Arcade, Screen, render::Scene, solitaire, vec2};
use winit::keyboard::KeyCode;

pub fn direction(code: KeyCode) -> Option<isize> {
    use KeyCode::*;
    match code {
        ArrowUp | ArrowLeft | KeyW | KeyA => Some(-1),
        ArrowDown | ArrowRight | KeyS | KeyD => Some(1),
        _ => None,
    }
}

// Use the same bounds for rendering, pointer hits and keyboard focus.
#[derive(Clone, Copy)]
pub struct EndButtons(pub f32, pub f32);

impl EndButtons {
    pub const STAGE: Self = Self(600., 462.);
    pub const NOVA: Self = Self(600., 505.);
    pub const PRISM: Self = Self(472., 438.);
    pub const PINBALL: Self = Self(580., 562.);

    fn center(self, quit: bool) -> (f32, f32) {
        (self.0 + if quit { 102. } else { -102. }, self.1)
    }
    pub fn button<T>(self, p: glam::Vec2, retry: T, quit: T) -> Option<T> {
        for (right, action) in [(false, retry), (true, quit)] {
            let (x, y) = self.center(right);
            if crate::launcher::hit(p, x, y, 188., 50.) {
                return Some(action);
            }
        }
        None
    }
    pub fn draw(
        self,
        c: &mut crate::canvas::Canvas,
        f: &crate::canvas::Fonts,
        prompts: crate::prompts::Prompts,
        accent: u32,
        hot: Option<bool>,
    ) {
        use crate::launcher::{INK, PAPER, PINK};
        for right in [false, true] {
            let (x, y) = self.center(right);
            let rect = crate::canvas::rounded(x - 94., y - 25., 188., 50., 15.);
            let fill = if hot == Some(right) {
                PAPER
            } else if right {
                0x49253c
            } else {
                accent
            };
            c.fill(&rect, fill, 255);
            let label = if right {
                c.stroke(&rect, 1.5, PINK, 255);
                prompts.choose("Quit   ·   Esc", "Quit   ·   B", "Quit")
            } else {
                prompts.choose("Retry   ·   Space", "Retry   ·   A", "Retry")
            };
            c.text(
                &f.sans,
                label,
                x,
                y,
                18.,
                if right && hot != Some(true) {
                    PAPER
                } else {
                    INK
                },
                0.,
            );
        }
    }
}

impl Arcade {
    pub fn end_buttons(&self) -> Option<EndButtons> {
        match self.screen {
            Screen::Climb if self.climb.over() => Some(EndButtons::STAGE),
            Screen::Crossing if self.crossing.over() => Some(EndButtons::STAGE),
            Screen::Cabinet(k) if self.cabinets[k as usize].over() => Some(EndButtons::STAGE),
            Screen::Shooter if self.patrol.over() => Some(EndButtons::NOVA),
            Screen::Prism if self.prism.over() => Some(EndButtons::PRISM),
            Screen::Pinball if self.pinball.over() => Some(EndButtons::PINBALL),
            _ => None,
        }
    }
    pub fn quit_game(&mut self) {
        match self.screen {
            Screen::Solitaire => {
                let cards = self.cards.as_mut().unwrap();
                cards.command(solitaire::play::Button::Quit);
                cards.return_to_arcade = false;
            }
            Screen::Climb => self.climb.quit(),
            Screen::Crossing => self.crossing.quit(),
            Screen::Shooter => self.patrol.quit(),
            Screen::Pinball => self.pinball.quit(),
            Screen::Prism => self.prism.quit(),
            Screen::Golf => self.golf.quit(),
            Screen::Reef => self.reef.quit(),
            Screen::Cabinet(k) => self.cabinets[k as usize].quit(),
            Screen::Racing => return, // Rally has its own restart and garage menu.
            Screen::Launcher => return,
        }
        self.switch(Screen::Launcher);
    }

    pub fn draw_pause_focus(&self, scene: &mut Scene) {
        // Draw over the cached menu so changing focus needs no texture upload.
        let (x, y) = match self.layout() {
            "over" => self.end_buttons().unwrap().center(self.pause_quit),
            "paused" | "board-paused" => {
                if self.pause_quit {
                    QUIT
                } else {
                    RESUME
                }
            }
            _ => return,
        };
        let a = vec2(x - 48., y + 18.);
        let b = vec2(x + 48., y + 18.);
        scene.beam(a, b, 7., 1000., 0x101f37);
        scene.beam(a, b, 3., 1001., 0xffda80);
    }
}

pub const RESUME: (f32, f32) = (480., 669.);
pub const QUIT: (f32, f32) = (720., 669.);
pub const WIDTH: f32 = 210.;

pub fn button<T>(p: glam::Vec2, resume: T, quit: T) -> Option<T> {
    for ((x, y), action) in [(RESUME, resume), (QUIT, quit)] {
        if crate::launcher::hit(p, x, y, WIDTH, 46.) {
            return Some(action);
        }
    }
    None
}
