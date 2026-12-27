//! Short, pre-trimmed Bronco recordings. See CREDITS.md and examples/prepare-pinball.mjs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mechanism {
    Launch,
    Flip(usize),
    Return(usize),
    Pop(usize),
    Drain,
    Reel,
    Tick,
}

impl Mechanism {
    fn pcm(self) -> &'static [u8] {
        macro_rules! clip {
            ($name:literal) => {
                include_bytes!(concat!("../../assets/pinball/", $name, ".pcm"))
            };
        }
        match self {
            Self::Launch => clip!("launch"),
            Self::Flip(0) => clip!("flip1"),
            Self::Flip(_) => clip!("flip2"),
            Self::Return(0) => clip!("return1"),
            Self::Return(_) => clip!("return2"),
            Self::Pop(n) => match n % 3 {
                0 => clip!("pop1"),
                1 => clip!("pop2"),
                _ => clip!("pop3"),
            },
            Self::Drain => clip!("drain"),
            Self::Reel => clip!("reel"),
            Self::Tick => clip!("tick"),
        }
    }

    pub fn mono(self, gain: f32) -> impl ExactSizeIterator<Item = f32> {
        self.pcm()
            .as_chunks::<2>()
            .0
            .iter()
            .map(move |b| i16::from_le_bytes(*b) as f32 * gain / 32768.)
    }

    // Keep some signal in both speakers even for the outer lanes.
    pub fn stereo(self, x: f32, gain: f32) -> Vec<f32> {
        let pan = ((x - 200.) / 200.).clamp(-1., 1.) * 0.55;
        let left = 1. - pan.max(0.);
        let right = 1. + pan.min(0.);
        self.mono(gain)
            .flat_map(|v| [v * left, v * right])
            .collect()
    }
}

#[test]
fn samples_have_prompt_attacks_faded_edges_and_headroom() {
    use Mechanism::*;
    for m in [
        Launch,
        Flip(0),
        Flip(1),
        Return(0),
        Return(1),
        Pop(0),
        Pop(1),
        Pop(2),
        Drain,
        Reel,
        Tick,
    ] {
        let a = m.stereo(200., 1.);
        assert_eq!(a[0], 0.);
        assert_eq!(a.last(), Some(&0.));
        let peak = a.iter().map(|x| x.abs()).fold(0., f32::max);
        assert!((0.09..0.24).contains(&peak), "{m:?}");
        assert!(
            a[..48].iter().any(|x| x.abs() >= peak * 0.2),
            "{m:?} delayed attack"
        );
    }
}
