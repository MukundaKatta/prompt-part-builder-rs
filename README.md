# prompt-part-builder

[![CI](https://github.com/MukundaKatta/prompt-part-builder-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/MukundaKatta/prompt-part-builder-rs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/prompt-part-builder.svg)](https://crates.io/crates/prompt-part-builder)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](#license)

A small, dependency-free Rust library for composing structured LLM prompts from
typed parts. Instead of hand-concatenating strings, you build a prompt out of the
components that make up a well-structured prompt — an instruction, context,
examples, a format specification, and constraints — and render them into a single
string suitable for a system or user message.

## What it does

`prompt-part-builder` provides a fluent builder, `PromptParts`, that assembles the
following sections (in a fixed, sensible order) and joins them with a configurable
separator (default `"\n\n"`):

1. **Instruction** — the main task description (no heading).
2. **Context** — background information, rendered under a `Context:` heading.
3. **Rules** — numbered constraints, rendered under a `Rules:` heading.
4. **Examples** — input/output `ExamplePair`s, rendered under an `Examples:` heading.
5. **Format** — the desired output format, rendered under a `Format:` heading.

Only the sections you set are included, so an instruction-only prompt renders to
just the instruction with no extra headings. An empty builder renders to an empty
string.

## Install

Add it to your `Cargo.toml`:

```toml
[dependencies]
prompt-part-builder = "0.1"
```

This crate has no runtime dependencies.

## Usage

```rust
use prompt_part_builder::{PromptParts, ExamplePair};

let prompt = PromptParts::new()
    .instruction("Classify the sentiment as positive, negative, or neutral.")
    .context("The user is reviewing a product.")
    .constraint("Respond with one word only.")
    .example(ExamplePair::new("Great product!", "positive"))
    .format("Reply with a single label.")
    .build();

println!("{prompt}");
```

This produces:

```text
Classify the sentiment as positive, negative, or neutral.

Context:
The user is reviewing a product.

Rules:
1. Respond with one word only.

Examples:
Input: Great product!
Output: positive

Format:
Reply with a single label.
```

A complete, runnable version of this is in [`examples/sentiment.rs`](examples/sentiment.rs):

```sh
cargo run --example sentiment
```

Because `PromptParts` implements `Display`, you can also use `.to_string()` or pass
it directly to any formatting macro instead of calling `.build()`:

```rust
use prompt_part_builder::PromptParts;

let parts = PromptParts::new().instruction("Summarize the text.");
let s = parts.to_string(); // identical to parts.build()
```

## API

### `PromptParts`

| Method | Effect |
| --- | --- |
| `new()` / `default()` | Creates an empty builder with the default separator. |
| `instruction(s)` | Sets the main instruction. |
| `context(s)` | Sets the context block. |
| `example(pair)` | Adds a single `ExamplePair`. |
| `examples(vec)` | Adds many `ExamplePair`s, preserving order. |
| `constraint(s)` | Adds a numbered rule. |
| `format(s)` | Sets the output format spec. |
| `separator(s)` | Overrides the section separator (empty falls back to default). |
| `build()` | Renders the final prompt string. |
| `has_instruction()` | Whether an instruction was set. |
| `has_examples()` | Whether any example was added. |
| `example_count()` | Number of examples. |
| `constraint_count()` | Number of constraints. |
| `is_empty()` | Whether `build()` would return an empty string. |

The builder methods take `self` by value and return `Self`, so they chain.

### `ExamplePair`

An input/output demonstration.

```rust
use prompt_part_builder::ExamplePair;

let pair = ExamplePair::new("hello", "greeting");
assert_eq!(pair.render(), "Input: hello\nOutput: greeting");
```

### `Constraint`

A single rule wrapper (`Constraint(pub String)`). You normally add constraints
through `PromptParts::constraint`, which numbers them automatically in the
`Rules:` block.

### `DEFAULT_SEPARATOR`

The default string (`"\n\n"`) inserted between sections.

## Testing

```sh
cargo test
```

## License

Licensed under the [MIT License](https://opensource.org/licenses/MIT).
