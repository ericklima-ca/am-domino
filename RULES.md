# Amazonian dominoes: rules

This is the specification for `am-domino-core`. Every rule here has a test in
`crates/core/tests`. The numbers live in `Ruleset::AMAZONAS`, so other regional
variants can change them without touching the engine.

## Table

- Four players in two partnerships (*duplas*), partners facing each other.
- Play goes clockwise: after you, the player on your left.
- A double-six set, seven tiles each. No tiles are left over.
- A deal that gives anyone **five or more doubles** (*carroças*) is reshuffled.

## Opening a round

- **First round:** whoever holds the 6-6 (*carroça de sena*) opens with it.
- **After someone goes out:** that player opens, with any double they like.
  Without a double, the opponents score **20** and the turn passes to the next
  player, who is bound by the same rule.
- **After a blocked round:** whoever holds the 6-6 opens with it.

## Layout

- The opening double has **four arms**: two main arms and two side arms.
- The side arms open once **both** main arms have at least one tile.
- Every arm starts from the suit of the opening double.

## Playing

- A player who can play must play. Passing is allowed only when nothing fits.
- After each tile, add up the exposed ends. If the sum is a positive multiple of
  **five**, the partnership that played scores that sum.
- A double at an end counts **both halves**.
- The **opening tile never scores**, not even 5-5.
- From the next tile on, the opening double counts both halves too, until both
  main arms are covered. After that it adds nothing and only offers its two side
  arms.
- A side arm with no tiles counts nothing.

| Tiles played | Ends | Sum | Scores |
|---|---|---|---|
| 5-5 | opening | | – |
| 5-5, 5-3 | 10 + 3 | 13 | – |
| 5-5, 5-3, 5-2 | 3 + 2 | 5 | 5 |
| 6-6 | opening | | – |
| 6-6, 6-3 | 12 + 3 | 15 | 15 |
| 6-6, 6-3, 6-2 | 3 + 2 | 5 | 5 |
| 6-6, 6-4, 6-2, 4-4 on the 4 | 8 + 2 | 10 | 10 |

## Passing

- Each pass (*passe*) gives the opponents **20**.
- If the other three players all pass and the turn returns to whoever played
  last, that is a *galo* (*passe geral*): **50** to that player's partnership,
  **in place of** the points for those three passes.
- So the points for a run of passes are settled by the next tile, or by the galo.

## Ending a round

- **Going out** (*batida*) wins the sum of the pips in both opponents' hands,
  rounded down to a multiple of five: 37 becomes 35.
- **Going out with a double** wins **20 instead** of the opponents' pips.
- In both cases the last tile also scores its ends as usual.
- **Blocked round** (*jogo fechado*): when nobody can play, the round ends at
  once and no passes are charged. The partnership holding fewer pips wins the
  opponents' pips, rounded down. A tie scores nothing.

## Winning

- The first partnership to **200** wins, but the score is checked only **when a
  round ends**.
- If both are past 200, the higher score wins.
- If they are level, another round is played.
