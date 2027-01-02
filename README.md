# Dominó Amazonense

Four-ended partnership dominoes as played in Amazonas, Brazil: you and a computer
partner against two computer opponents, in the browser and fully offline. The
rules are in [RULES.md](RULES.md), and the way to write down a match in
[NOTATION.md](NOTATION.md).

| Path | What it is |
|---|---|
| `crates/core` | Rules engine and replay notation |
| `crates/ai` | Computer players, which see only what a player could |
| `crates/arena` | Reproducible tournaments between them |
| `crates/wasm` | Browser bindings |
| `web` | The game: SvelteKit, installable as an app |

## Running it

You need Rust, [Bun](https://bun.sh) and, once:

```
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.132 --locked
```

Then, in `web`:

```
bun install
bun run dev     # play at http://localhost:5173
bun run build   # static site in web/build
bun test        # after a build, since it uses the engine
```

Compare the computer players with:

```
cargo run --release -p am-domino-arena -- greedy heuristic search --pairs 300
```
