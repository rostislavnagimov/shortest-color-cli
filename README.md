Markdown
# shortest-color-cli
[![Crates.io](https://img.shields.io/crates/v/shortest-color-cli.svg)](https://crates.io/crates/shortest-color-cli)

Ultra-fast, zero-dependency CLI tool to convert CSS colors to their shortest representation. Built on top of [`shortest-color`](https://bit.ly/42BNBbx).

### Usage

Pass colors as arguments:
```bash
shortest-color-cli "#ff0000" "rgb(0,255,0)"
# red
# #0f0
```
Or via stdin (pipes):

```bash
echo "#ffffff" | shortest-color-cli
# #fff
```
### Install
Install the binary directly from crates.io using Cargo:

```bash
cargo install shortest-color-cli
```