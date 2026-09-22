# b64url-codec

`b64url` is a small Rust CLI that converts bytes between standard Base64 and URL-safe Base64. It reads a file or stdin, writes to stdout, and uses only the standard library.

## Quick start

```sh
cargo build --release
printf 'nginx access log: 10.0.0.1 - -' | target/release/b64url-codec encode --url-safe
```

Output:

```text
bmdpbnggYWNjZXNzIGxvZzogMTAuMC4wLjEgLSAt
```

Decode it back:

```sh
printf 'bmdpbnggYWNjZXNzIGxvZzogMTAuMC4wLjEgLSAt' | target/release/b64url-codec decode --url-safe
```

Output:

```text
nginx access log: 10.0.0.1 - -
```

## How it works

The codec uses the classic 3-byte to 4-character Base64 transform. Standard mode uses `+` and `/`; `--url-safe` swaps in `-` and `_`. Padding is emitted by default and can be dropped with `--no-pad`. Decoding ignores ASCII whitespace, so wrapped log lines are accepted.

Streaming stays simple: the CLI wraps stdin or a file in a `BufReader`, reads the full payload, encodes or decodes it, and writes through a `BufWriter`. For log-sized inputs this is fast enough and keeps the implementation easy to audit.

## Options

| Flag | Meaning |
| --- | --- |
| `--url-safe` | Use the URL and filename safe alphabet |
| `--no-pad` | Omit trailing `=` characters on encode |
| `FILE` | Read from FILE instead of stdin |

Commands:

```text
b64url encode [--url-safe] [--no-pad] [FILE]
b64url decode [--url-safe] [FILE]
```

Exit code `0` means success. Malformed input exits `1` with a short message on stderr.

## Examples

Standard Base64:

```sh
printf 'GET /health' | target/release/b64url-codec encode
# R0VUIC9oZWFsdGg=
```

URL-safe, unpadded:

```sh
printf '\xfb\xff' | target/release/b64url-codec encode --url-safe --no-pad
# -_8
```

Decode a URL-safe token from an nginx log query string:

```sh
printf 'dG9rZW46IGFiYw' | target/release/b64url-codec decode --url-safe
# token: abc
```

## Project layout

```text
src/main.rs     argument parsing and stdin/file wiring
src/codec.rs    alphabet tables, encode, decode, unit tests
src/stream.rs   BufReader/BufWriter stream helpers
```

## Development and tests

```sh
cargo test
cargo clippy -- -D warnings
```

The test suite covers padding, URL-safe alphabets, and malformed input. The crate has no build script and an empty `[dependencies]` table.

## Limitations

Decoding rejects characters outside the selected alphabet. It does not try to auto-detect standard versus URL-safe input; pass `--url-safe` for the latter. Very large files are buffered in memory, which is intentional for this small utility.

## License

MIT. See `LICENSE`.
