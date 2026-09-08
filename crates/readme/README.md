# readme

Generates the profile [`README.md`](../../README.md) at the repository root from
[`profile.toml`](./profile.toml).

The README is a build artifact — **edit `profile.toml`, never `README.md`**. CI
(`.github/workflows/readme.yml`) fails if the two drift apart.

## Usage

```bash
cargo run -p readme              # regenerate README.md
cargo run -p readme -- --stdout  # preview without writing
cargo run -p readme -- --check   # exit non-zero if README.md is stale
```

Paths are resolved from the workspace root, so these work from any directory.
`--config` and `--output` override the defaults.

## Adding a project

```toml
[[sections.projects]]
repo = "my-new-thing"
description = "What it does, in one line"
```

Star counts render as live shields.io badges from `repo`, so they never go
stale. Set `owner` on a project that lives outside `identity.github`.

## Layout

| File | Role |
| --- | --- |
| `profile.toml` | All content: identity, socials, sections, stack, stats, support, education, footer |
| `src/config.rs` | Serde model for the file above |
| `src/render.rs` | Markdown and badge-URL rendering |
| `src/main.rs` | CLI plus tests that keep the committed README honest |
