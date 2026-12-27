//! Clockwise circuits. Each bend joins two straights with a tangent arc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    Desktop,
    Dining,
    Bedroom,
    Snooker,
    Vinyl,
    Backseat,
    Beach,
    Blackboard,
    Candy,
    Space,
}

#[derive(Clone, Copy)]
pub enum Road {
    Smooth,
    Loose,
    Sticky,
    Damp,
}

impl Road {
    pub fn name(self) -> &'static str {
        match self {
            Self::Smooth => "Smooth",
            Self::Loose => "Loose",
            Self::Sticky => "Sticky",
            Self::Damp => "Damp",
        }
    }
}

impl Location {
    pub fn road(self) -> Road {
        match self {
            Self::Desktop | Self::Snooker | Self::Vinyl => Road::Smooth,
            Self::Beach | Self::Blackboard | Self::Space => Road::Loose,
            Self::Bedroom | Self::Candy => Road::Sticky,
            Self::Dining | Self::Backseat => Road::Damp,
        }
    }

    // Scale the painted tabletop and its landmarks together. Cars, road width
    // and jump distance stay fixed, so short circuits have tighter bends.
    pub fn scale(self) -> f32 {
        match self {
            Self::Desktop => 2.42,
            Self::Dining => 2.74,
            Self::Bedroom => 2.82,
            Self::Snooker => 2.36,
            Self::Vinyl => 2.66,
            Self::Backseat => 2.80,
            Self::Beach => 2.76,
            Self::Blackboard => 3.05,
            Self::Candy => 2.42,
            Self::Space => 3.34,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obstacle {
    Fork,
    Books,
    Train,
    Bricks,
    Pencils,
    Belt,
    Inlet,
    Spade,
    Chocolate,
}

pub struct Course {
    pub name: &'static str,
    pub palette: [u32; 2],
    pub location: Location,
    /// Centre of each obstacle as a percentage of the lap. Keep the
    /// approach and landing on a straight, independent of animal paths.
    pub jumps: &'static [(f32, Obstacle)],
    pub tip: &'static str,
    /// Distances around the lap in percent, in animal and gate order.
    pub crossings: [u8; 3],
    pub gates: [u8; 4],
    /// Table x, y and bend radius. The first point is the finish stripe.
    pub corners: &'static [(i32, i32, i32)],
}

pub const BEACH_SAND: [u32; 2] = [0xffebaf, 0xefaf61];

pub const TRACKS: &[Course] = &[
    Course {
        name: "Desktop Dash",
        palette: [0xf1ba7a, 0xcc7545],
        location: Location::Desktop,
        jumps: &[],
        tip: "Sweep right, then switch left",
        crossings: [24, 53, 72],
        gates: [7, 34, 60, 84],
        corners: &[
            (570, 170, 0),
            (1080, 170, 141),
            (1080, 460, 131),
            (861, 460, 92),
            (712, 658, 96),
            (131, 658, 165),
            (131, 311, 133),
            (351, 170, 134),
        ],
    },
    Course {
        name: "Dinner Dash",
        palette: [0xfff3d9, 0xf7cda6],
        location: Location::Dining,
        jumps: &[(47.7, Obstacle::Fork)],
        tip: "Clear the fallen fork",
        crossings: [21, 49, 70],
        gates: [8, 35, 60, 84],
        corners: &[
            (570, 160, 0),
            (1080, 160, 85),
            (1080, 365, 82),
            (958, 470, 99),
            (1117, 665, 52),
            (793, 665, 70),
            (628, 332, 78),
            (471, 332, 70),
            (390, 642, 78),
            (125, 642, 94),
            (125, 428, 63),
            (298, 263, 78),
            (298, 160, 51),
        ],
    },
    Course {
        name: "Bedroom Floor",
        palette: [0xe7b386, 0xb67758],
        location: Location::Bedroom,
        jumps: &[
            (20.7, Obstacle::Books),
            (42.1, Obstacle::Train),
            (49.7, Obstacle::Bricks),
            (68.2, Obstacle::Pencils),
            (76.8, Obstacle::Books),
        ],
        tip: "Five jumps over books and toys",
        crossings: [22, 52, 70],
        gates: [6, 31, 57, 81],
        corners: &[
            (570, 142, 0),
            (880, 142, 90),
            (1080, 278, 96),
            (1080, 662, 82),
            (748, 662, 82),
            (748, 282, 54),
            (452, 282, 64),
            (452, 665, 108),
            (118, 665, 91),
            (118, 158, 62),
            (323, 255, 67),
            (440, 142, 50),
        ],
    },
    Course {
        name: "Snooker Table",
        palette: [0x23996e, 0x086250],
        location: Location::Snooker,
        jumps: &[],
        tip: "Flick left through the dogleg",
        crossings: [18, 55, 70],
        gates: [8, 27, 59, 78],
        corners: &[
            (570, 174, 0),
            (1072, 174, 97),
            (1072, 652, 107),
            (816, 652, 49),
            (682, 527, 60),
            (522, 652, 90),
            (117, 652, 92),
            (117, 174, 122),
        ],
    },
    Course {
        name: "Vinyl Valley",
        palette: [0xa75895, 0x4a285f],
        location: Location::Vinyl,
        jumps: &[],
        tip: "Dive into the centre hairpin",
        crossings: [16, 46, 67],
        gates: [9, 34, 59, 81],
        corners: &[
            (570, 143, 0),
            (786, 143, 65),
            (803, 325, 58),
            (1089, 325, 95),
            (1089, 669, 120),
            (609, 669, 72),
            (609, 371, 63),
            (481, 371, 63),
            (481, 669, 90),
            (117, 669, 130),
            (117, 143, 97),
        ],
    },
    Course {
        name: "Backseat Rally",
        palette: [0x456487, 0x182939],
        location: Location::Backseat,
        jumps: &[(43.7, Obstacle::Belt)],
        tip: "Jump the loose seat belt",
        crossings: [22, 45, 73],
        gates: [8, 30, 55, 82],
        corners: &[
            (570, 151, 0),
            (744, 151, 64),
            (869, 299, 60),
            (1089, 299, 80),
            (1089, 646, 104),
            (901, 646, 61),
            (734, 492, 63),
            (515, 665, 65),
            (332, 665, 74),
            (118, 517, 88),
            (118, 363, 64),
            (500, 363, 50),
            (500, 252, 49),
            (228, 252, 46),
            (228, 151, 49),
        ],
    },
    Course {
        name: "Beach Break",
        palette: BEACH_SAND,
        location: Location::Beach,
        jumps: &[(49.6, Obstacle::Inlet), (62.6, Obstacle::Spade)],
        tip: "Clear the inlet and the spade",
        crossings: [26, 51, 64],
        gates: [7, 33, 54, 81],
        corners: &[
            (570, 149, 0),
            (866, 149, 130),
            (1096, 309, 87),
            (985, 547, 96),
            (816, 498, 57),
            (738, 668, 75),
            (346, 668, 68),
            (346, 378, 65),
            (103, 378, 105),
            (103, 149, 103),
        ],
    },
    Course {
        name: "Chalk Chase",
        palette: [0x417674, 0x163c42],
        location: Location::Blackboard,
        jumps: &[],
        tip: "Thread the chalk switchbacks",
        crossings: [21, 52, 78],
        gates: [7, 31, 62, 81],
        corners: &[
            (570, 157, 0),
            (1093, 157, 69),
            (1093, 653, 74),
            (828, 653, 58),
            (828, 311, 49),
            (683, 311, 45),
            (683, 492, 50),
            (489, 492, 53),
            (489, 675, 61),
            (130, 675, 72),
            (130, 474, 46),
            (300, 474, 40),
            (300, 322, 53),
            (130, 322, 49),
            (130, 157, 65),
        ],
    },
    Course {
        name: "Candy Curl",
        palette: [0xffbfda, 0xd76197],
        location: Location::Candy,
        jumps: &[(48.7, Obstacle::Chocolate)],
        tip: "Leap over the chocolate bar",
        crossings: [60, 50, 78],
        gates: [7, 28, 54, 70],
        corners: &[
            (570, 132, 0),
            (1088, 132, 125),
            (1088, 665, 119),
            (330, 665, 55),
            (330, 535, 56),
            (940, 535, 56),
            (940, 270, 61),
            (494, 270, 44),
            (494, 359, 40),
            (122, 359, 71),
            (122, 132, 108),
        ],
    },
    Course {
        name: "Star Circuit",
        palette: [0x34336d, 0x0f1839],
        location: Location::Space,
        jumps: &[],
        tip: "Turn late at each star point",
        crossings: [25, 55, 73],
        gates: [8, 30, 51, 77],
        corners: &[
            (570, 103, 0),
            (695, 103, 53),
            (786, 302, 61),
            (1160, 222, 40),
            (927, 454, 62),
            (1059, 735, 47),
            (695, 528, 60),
            (568, 548, 46),
            (137, 752, 43),
            (286, 476, 64),
            (41, 225, 42),
            (422, 308, 68),
            (468, 103, 53),
        ],
    },
];
