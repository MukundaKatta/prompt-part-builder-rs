# prompt-part-builder

A small, dependency-free Rust library for composing structured LLM prompts from
typed parts. Instead of hand-concatenating strings, you build a prompt out of the
components that make up a well-structured prompt — an instruction, context,
examples, a format specification, and constraints — and render them into a single
string suitable for a system or user message.

## What it does

`prompt-part-builder` provides a fluent builder, `PromptParts`, that assembles the
following sections (in a fixed, sensible order) and joins them with a configurable
separator:

1. **Instruction** — the main task description.
2. **Context** — background information, rendered under a `Context:` heading.
3. **Rules** — numbered constraints, rendered under a `Rules:` heading.
4. **Examples** — input/output `ExamplePair`s, rendered under an `Examples:` heading.
5. **Format** — the desired output format, rendered under a `Format:` heading.

Only the sections you set are included, so an instruction-only prompt renders to
just the instruction with no extra headings.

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

### Builder methods

| Method | Effect |
| --- | --- |
| `instruction(s)` | Sets the main instruction. |
| `context(s)` | Sets the context block. |
| `example(pair)` / `examples(vec)` | Adds one or many `ExamplePair`s. |
| `constraint(s)` | Adds a numbered rule. |
| `format(s)` | Sets the output format spec. |
| `separator(s)` | Overrides the section separator (default `"\n\n"`). |
| `build()` | Renders the final prompt `String`. |

Inspection helpers are also available: `has_instruction()`, `has_examples()`,
`example_count()`, and `constraint_count()`.

`ExamplePair::new(input, output)` builds an example, and `ExamplePair::render()`
renders it as `Input: ...` / `Output: ...`.

## Tech stack

- Language: Rust (2021 edition)
- Dependencies: none
- License: MIT

## Development

```sh
cargo build
cargo test
```

## License

Licensed under the MIT License.
