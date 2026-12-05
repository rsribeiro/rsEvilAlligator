# rsEvilAlligator

Rust reimplementation of Evil Alligator

* https://ricardo112358.itch.io/evil-alligator
* https://ricardo112358.itch.io/evil-alligator-2

## Running on desktop

```sh
cargo run
cargo run --release
```

## Running in the browser

The web build uses [Trunk](https://trunk-rs.github.io/trunk/):

```sh
rustup target add wasm32-unknown-unknown   # if not installed yet
cargo install --locked trunk               # or install it with your package manager
```

Then, from the repository root:

```sh
trunk serve                                          # development server at http://127.0.0.1:8080
trunk build --release --cargo-profile wasm-release
```
