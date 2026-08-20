# keccak-selector

`keccak-selector` derives Ethereum 4-byte function selectors locally. It implements Keccak-256 in Rust and exposes a small CLI for one signature or a newline-delimited batch.

## Quick start

```sh
cargo run -- selector 'transfer(address,uint256)'
```

```text
0xa9059cbb  transfer(address,uint256)
```

Read signatures from a file:

```sh
cargo run -- batch --file signatures.txt
```

```text
0xa9059cbb  transfer(address,uint256)
0x095ea7b3  approve(address,uint256)
```

## How it works

The tool hashes the canonical signature text with Keccak-256, takes the first four bytes, and prints them as lowercase hex. No network calls, private keys, or external crates are involved.

Batch mode uses `BufReader` and accepts blank lines and lines starting with `#`. Each bad signature is reported with its line number; valid lines still produce output.

## Options

| Command | Purpose |
| --- | --- |
| `selector <signature>` | Compute one selector. |
| `batch` | Read signatures from standard input. |
| `batch --file <path>` | Read signatures from a file. |
| `--help` | Show usage. |

Exit codes: `0` success, `1` one or more batch lines failed, `2` usage or I/O error.

## Output format

Each result is one line:

```text
0x<8 hex chars>  <signature>
```

The signature is echoed after trimming surrounding whitespace.

## Project layout

```text
src/keccak.rs      Keccak-f[1600] permutation and Keccak-256 padding
src/selector.rs    Signature validation and selector extraction
src/main.rs        CLI and BufReader-based batch processing
tests/selectors.rs Known vectors and validation cases
```

## Development and tests

```sh
git clone https://github.com/hales-emanoel/keccak-selector.git
cd keccak-selector
cargo test
cargo run -- selector 'balanceOf(address)'
```

The crate uses only the Rust standard library. `Cargo.toml` has an empty `[dependencies]` table.

## Limitations

Signatures must be canonical and contain no whitespace. The tool does not resolve tuples, aliases, or ABI JSON. It prints selectors only and does not encode calldata.

## License

MIT. See `LICENSE`.
