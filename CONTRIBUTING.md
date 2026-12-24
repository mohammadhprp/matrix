# Contributing

Start with the [design brief](GLOSSARY.md) and [setup instructions](README.md#run-on-macos). Keep changes focused and use fictional data in fixtures and screenshots.

## Commit messages

Use `feat(topic): message` for every commit. For example, `feat(search): wrap to the first match`. See [AGENTS.md](AGENTS.md) for the full convention.

## Development

Use the pinned toolchain and `cargo run --locked` for local development. See [AGENTS.md](AGENTS.md) for the code map and conventions. The preview resets on each launch. Use the sample hosts to reproduce issues without connecting to a server.

## Checks

Before opening a pull request, run:

```sh
blood check
blood lint
blood test
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

For UI changes, check the default window (1160 × 740) and minimum window (780 × 480):

1. Search for `deploy`, clear the search, and switch between grid and list views.
2. Select a group, open the New Host drawer, and check that Escape dismisses it.
3. Collapse the sidebar, open a host, and try both terminal split directions.
4. Close a terminal tab and return to Vaults with ⌘1.

## Pull requests

Explain the change and list the checks you ran. Include screenshots for visual changes, describe new shortcuts, and update [the changelog](CHANGELOG.md) for user-visible changes.

Report vulnerabilities privately using [SECURITY.md](SECURITY.md).
