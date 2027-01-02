# Writing down a match

There is no standard notation for dominoes that we know of, so the game has its
own, in two forms. **Jogadas** in the app shows and copies both.

## To read

```
1. Você 6-6* | Esquerda 6-1 | Parceiro 1-2 | Direita 2-3 (+15)
2. Você 6-2 (+5) | Esquerda 3-3 | Parceiro 3-0 | Direita 6-4
3. Você 0-1 | Esquerda 1-4 (+10) | Parceiro 4-2 na 4-1 | Direita 2-2 na 4-2 (+10)
```

- Each numbered line is one trip around the table.
- The half that was joined comes first: `1-2` joined a 1 and left a 2 exposed.
- `na 4-1` names the tile it was joined to, when another end showed the same
  number. With that, the plays can only be read one way.
- `*` means nothing else could be played. It appears, with the hands, only once
  the round is over, because both tell what a player held.
- Points stand where they were awarded. Those for a pass come with the next tile.

## To replay

The engine's own form is exact. It is what the game saves, and the one to send
with a bug report.

```
am-domino 1
rules target=200 multiple=5 pass=20 galo=50 no-double=20 double-out=20 reshuffle=5 opening-scores=no
seed 7
66 61l 21l 32l 62r 33l 30l 64u 10l 41l 42l 22l 60d 54u 52u 20r 50r 40d 53r 43r x x x 44r
```

- After the version, the rules and the seed, each line is one round.
- The opening is a bare tile. Other tiles add their arm: `l` and `r` for the two
  main arms, `u` and `d` for the side ones. `x` is a pass.
- Players and points aren't written, because the rules settle both.
- The seed gives the deals **and with them every hidden hand**, even while the
  round is being played.

## Recording a real table

A round played with real tiles has no seed. Write who held what on a line before
its plays: seven tiles for each player, clockwise, with `/` between players.

```
am-domino 1
rules target=200 multiple=5 pass=20 galo=50 no-double=20 double-out=20 reshuffle=5 opening-scores=no
seed 0
hands 10 11 50 51 60 62 66 / 31 33 40 41 54 61 65 / 00 21 30 42 52 53 63 / 20 22 32 43 44 55 64
66 61l 21l 32l 62r
```

Nobody has to write the hands during the round: they are the tiles each player
laid plus the ones left at the end. The engine refuses hands that don't make a
full set, and plays the rules don't allow. The app can't open such a record yet.
