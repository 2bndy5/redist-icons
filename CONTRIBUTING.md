# Contribution guidelines

This is a bun-first project. Most of the rust source code is generated from metadata and SVG assets in the npm packages that this project uses (see [README](./README.md)).

The code that generates the sources is kept in the `common/*.ts` and `crates/*/main.ts` files.

## Dev tools

Install the tools with [mise](https://mise.jdx.dev) (`mise install`: nur, uv, bun; Rust comes
from `rust-toolchain.toml`). The tasks are in the `nurfile` (`nur --list`):

```shell
nur gen            # regenerate every pack (or `nur gen octicons mdi`)
nur gen --changed origin/main  # the packs whose package.json changed
nur ci             # what CI runs
nur deny           # cargo deny
```

`nur gen` also updates `Cargo.lock` (the generator sets each crate's version from its npm package)
and runs the pre-commit hooks, which format the generated sources.

## How updates are released

1. Renovate opens a PR updating one redistributed npm package (one PR per package).
2. `regen.yml` regenerates that pack's sources on the PR and pushes them (as the release GitHub
   App), so the PR's CI checks exactly what will be released. Renovate stops updating a PR once
   that commit is on it: if a newer version comes out before the merge, tick the rebase box in the
   PR's description.
   CI fails on a pack PR until its sources are regenerated (`nur test-scripts` checks that each
   crate's version is its npm package's), so a PR cannot be merged with stale sources; make the
   `CI` checks required on `main`.
3. Merging the PR is the release: `release.yml` tags each pack whose version is neither on
   crates.io nor tagged (`<crate>/v<version>`; `nur release-tags` prints them), and `tag.yml` publishes the tagged pack to crates.io and PyPI and
   creates its GitHub release.

## Generating sources with bun

To regenerate most Rust sources, there is a bun script declared for convenience:

```shell
bun run gen
```

To only generate a certain package sources, there are bun scripts for that too:

```shell
# generate fontawesome package source
bun run gen:fa

# generate material-design-icons package source
bun run gen:mdi

# generate octicons package source
bun run gen:oct

# generate simple-icons package source
bun run gen:si
```

## Unwanted changes

Any patch that directly changes a generated file will be rejected.

> [!TIP]
> Any source file that was generated will have a comment at the top stating as much:
>
> ```rs
> // This file was generated. DO NOT EDIT.
> ```

Instead, changes should be made to the typescript source that does the actual generation of source code.

## Code format

Each rust source is formatted (using `cargo fmt`) when package generation is completed.
Afterward, `cargo clippy` can be used to lint all rust sources.

Bun (`bun run format` or `bun run format:check`) is used to format YAML, JSON, TOML, Markdown, and TS/JS files.

For Python sources (including type stubs), `ruff` and `mypy` are used. These tools can be invoked using `uv run`. Use `uv sync` to ensure these tools are installed.

```shell
uv run ruff format
uv run ruff check
uv run mypy
```

### Partitioned code

Long modules and function are partitioned because `rustfmt` tends to suffer a stack overflow error when processing very long files.
This can also expedite compilation time on slower machines.
