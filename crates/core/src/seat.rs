/// A place at the table. Play goes from each seat to its [`next`](Seat::next),
/// clockwise: the seat on its left.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Seat(u8);

impl Seat {
    /// All four seats, in playing order.
    pub const ALL: [Seat; 4] = [Seat(0), Seat(1), Seat(2), Seat(3)];

    /// Position in playing order, 0 to 3.
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    /// The seat `turns` places later in playing order.
    pub const fn after(self, turns: u8) -> Seat {
        Seat((self.0 + turns % 4) % 4)
    }

    /// The next seat to play.
    pub const fn next(self) -> Seat {
        self.after(1)
    }

    /// The seat across the table.
    pub const fn partner(self) -> Seat {
        self.after(2)
    }

    /// The partnership this seat belongs to.
    pub const fn team(self) -> Team {
        Team(self.0 % 2)
    }
}

/// A partnership (*dupla*): seats 0 and 2, or seats 1 and 3.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Team(u8);

impl Team {
    /// Both partnerships.
    pub const ALL: [Team; 2] = [Team(0), Team(1)];

    /// 0 or 1.
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    /// The other partnership.
    pub const fn opponent(self) -> Team {
        Team(1 - self.0)
    }

    /// The two partners.
    pub const fn seats(self) -> [Seat; 2] {
        [Seat(self.0), Seat(self.0 + 2)]
    }
}
