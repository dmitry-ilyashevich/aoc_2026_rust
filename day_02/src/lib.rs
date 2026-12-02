pub mod part1;
pub mod part2;

#[derive(Default)]
pub enum Waypoint {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const TOTAL: usize = 6;

    fn pos(&self) -> usize {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }

    fn dist(&self, next: &Self) -> usize {
        if next.pos() > self.pos() {
            next.pos() - self.pos()
        } else {
            Waypoint::TOTAL - self.pos() + next.pos()
        }
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => unreachable!("invalid color"),
        }
    }
}
