# Rust Template

This repo contains two standard rust app templates: `template-async` runs a
`tokio` runtime on each thread, `template-sync` runs plain threads with no async
runtime. Both import some opinionated libraries that you might not need, most
notably `clap` to parse command-line arguments.

## Getting started

Copy the repo, delete the template you do not need from `crates/`, and rename
the other.

`template-sync` needs Linux 6.18 with glibc 2.42, or macOS (the limits come from
`oc-exit`).

## Development

- `./scripts/validate.sh` — clippy, tests, unused deps, formatting.
- `./scripts/fix.sh` — apply formatting & drop unused deps.

Both take `-n`/`--nix` to run the underlying tools via `nix develop`.

## License

Licensed under either of

- Apache License, Version 2.0
   ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license
   ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
