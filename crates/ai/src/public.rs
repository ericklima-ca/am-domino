use am_domino_core::{Action, Arm, Board, PlayerView, Seat, Tile, TileSet};

/// What everybody at the table knows at some point of a round.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Public {
    pub board: Board,
    /// Tiles each seat has shown, by passing, that they don't hold.
    pub lacking: [TileSet; 4],
    /// How many tiles each seat holds.
    pub sizes: [u8; 4],
    /// How often each seat left each suit open.
    pub led: [[u8; 7]; 4],
    /// How often each seat played on each suit, which closed it there.
    pub covered: [[u8; 7]; 4],
}

impl Public {
    /// The start of the round that `view` belongs to.
    pub fn start(view: &PlayerView<'_>) -> Self {
        let mut sizes = view.hand_sizes;
        for turn in view.history.iter().filter(|turn| turn.action != Action::Pass) {
            sizes[turn.seat.index()] += 1;
        }
        let (lacking, never) = ([TileSet::EMPTY; 4], [[0; 7]; 4]);
        Public { board: Board::default(), lacking, sizes, led: never, covered: never }
    }

    /// Where the round that `view` belongs to stands now.
    pub fn now(view: &PlayerView<'_>) -> Self {
        let mut public = Self::start(view);
        view.history.iter().for_each(|turn| public.see(turn.seat, turn.action));
        public
    }

    /// Takes in one turn.
    pub fn see(&mut self, seat: Seat, action: Action) {
        let board = self.board.after(action).unwrap_or(self.board);
        self.follow(seat, action, board);
    }

    /// Takes in one turn that led to `board`. Nobody draws tiles, so a pass is
    /// permanent proof: that player holds nothing that fitted then, now or later
    /// in the round.
    pub fn follow(&mut self, seat: Seat, action: Action, board: Board) {
        if action == Action::Pass {
            let wanted = self.wanted();
            let lacking = &mut self.lacking[seat.index()];
            *lacking = lacking.union(wanted);
        } else {
            self.sizes[seat.index()] -= 1;
        }
        if let Action::Play(_, arm) = action {
            for (counts, board) in [(&mut self.covered, &self.board), (&mut self.led, &board)] {
                if let Some(suit) = board.open_suit(arm) {
                    counts[seat.index()][usize::from(suit)] += 1;
                }
            }
        }
        self.board = board;
    }

    /// The tiles that can be played now, whoever holds them.
    pub fn wanted(&self) -> TileSet {
        match self.board.opening() {
            Some(_) => self.board.fitting().difference(self.board.played()),
            None => TileSet::DOUBLES,
        }
    }

    /// Every distinct way to play one of `tiles`, and the layout it leads to.
    /// Joining a tile to two arms that are alike in every way counts once.
    pub fn actions(&self, tiles: TileSet) -> impl Iterator<Item = (Tile, Action, Board)> + use<> {
        let board = self.board;
        let arms = Arm::ALL.map(|arm| {
            let twin = |other: &Arm| board.same_play(*other, arm);
            board.open_suit(arm).is_some() && !Arm::ALL[..arm as usize].iter().any(twin)
        });
        tiles.iter().flat_map(move |tile| {
            let open = board.opening().is_none().then_some(Action::Open(tile));
            let join = Arm::ALL.into_iter().filter(move |arm| arms[*arm as usize]);
            let all = open.into_iter().chain(join.map(move |arm| Action::Play(tile, arm)));
            all.filter_map(move |action| Some((tile, action, board.after(action)?)))
        })
    }

    /// The tiles `seat` might hold, as far as somebody without tiles can tell.
    pub fn possible(&self, seat: Seat) -> TileSet {
        TileSet::FULL.difference(self.board.played()).difference(self.lacking[seat.index()])
    }
}
