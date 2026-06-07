//! `prompt-part-builder`: compose structured prompt parts.
//!
//! Instead of hand-concatenating strings when assembling an LLM prompt, this
//! crate provides typed builders for the components that make up a
//! well-structured prompt: an **instruction**, **context**, **examples**, a
//! **format** specification, and **constraints** (rendered as numbered rules).
//! Each part renders into a single string suitable for inclusion in a system or
//! user message.
//!
//! The crate is dependency-free and the API is a fluent builder.
//!
//! # Section order
//!
//! [`PromptParts::build`] always emits the sections it has in this fixed order,
//! skipping any that were never set:
//!
//! 1. Instruction (no heading)
//! 2. `Context:` block
//! 3. `Rules:` block (numbered constraints)
//! 4. `Examples:` block (rendered [`ExamplePair`]s)
//! 5. `Format:` block
//!
//! Sections are joined with a configurable separator (default `"\n\n"`).
//!
//! # Example
//!
//! ```
//! use prompt_part_builder::{PromptParts, ExamplePair};
//!
//! let prompt = PromptParts::new()
//!     .instruction("Classify the sentiment as positive, negative, or neutral.")
//!     .context("The user is reviewing a product.")
//!     .example(ExamplePair::new("Great product!", "positive"))
//!     .format("Respond with one word only.")
//!     .build();
//!
//! assert!(prompt.contains("Classify"));
//! assert!(prompt.contains("Great product!"));
//! ```

/// The default separator inserted between rendered sections.
pub const DEFAULT_SEPARATOR: &str = "\n\n";

/// An input/output example pair, used to show the model a demonstration.
///
/// ```
/// use prompt_part_builder::ExamplePair;
///
/// let pair = ExamplePair::new("hello", "greeting");
/// assert_eq!(pair.render(), "Input: hello\nOutput: greeting");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamplePair {
    /// The example input shown to the model.
    pub input: String,
    /// The expected output for that input.
    pub output: String,
}

impl ExamplePair {
    /// Creates a new example pair from anything that converts into a `String`.
    pub fn new(input: impl Into<String>, output: impl Into<String>) -> Self {
        Self {
            input: input.into(),
            output: output.into(),
        }
    }

    /// Renders the pair as `Input: <input>\nOutput: <output>`.
    pub fn render(&self) -> String {
        format!("Input: {}\nOutput: {}", self.input, self.output)
    }
}

/// A single constraint or rule for the model, e.g. "Respond in JSON".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Constraint(pub String);

impl Constraint {
    /// Creates a new constraint from anything that converts into a `String`.
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }
}

/// Composes a structured prompt from typed parts using a fluent builder.
///
/// Construct with [`PromptParts::new`], chain setters, then call
/// [`PromptParts::build`]. The type also implements [`Display`](std::fmt::Display),
/// so `to_string()` is equivalent to `build()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptParts {
    instruction: Option<String>,
    context: Option<String>,
    examples: Vec<ExamplePair>,
    format_spec: Option<String>,
    constraints: Vec<Constraint>,
    separator: String,
}

impl Default for PromptParts {
    /// Equivalent to [`PromptParts::new`].
    ///
    /// Deriving `Default` would leave `separator` as an empty string, which
    /// would glue sections together with no spacing. Implementing it manually
    /// keeps `PromptParts::default()` and `PromptParts::new()` consistent.
    fn default() -> Self {
        Self::new()
    }
}

impl PromptParts {
    /// Creates an empty builder with the default separator (`"\n\n"`).
    pub fn new() -> Self {
        Self {
            instruction: None,
            context: None,
            examples: Vec::new(),
            format_spec: None,
            constraints: Vec::new(),
            separator: DEFAULT_SEPARATOR.to_string(),
        }
    }

    /// Sets the main instruction (the task description).
    pub fn instruction(mut self, s: impl Into<String>) -> Self {
        self.instruction = Some(s.into());
        self
    }

    /// Sets the context block, rendered under a `Context:` heading.
    pub fn context(mut self, s: impl Into<String>) -> Self {
        self.context = Some(s.into());
        self
    }

    /// Adds a single example pair.
    pub fn example(mut self, e: ExamplePair) -> Self {
        self.examples.push(e);
        self
    }

    /// Adds multiple example pairs, preserving order.
    pub fn examples(mut self, ex: Vec<ExamplePair>) -> Self {
        self.examples.extend(ex);
        self
    }

    /// Sets the output format specification, rendered under a `Format:` heading.
    pub fn format(mut self, s: impl Into<String>) -> Self {
        self.format_spec = Some(s.into());
        self
    }

    /// Adds a numbered constraint, rendered in the `Rules:` block.
    pub fn constraint(mut self, s: impl Into<String>) -> Self {
        self.constraints.push(Constraint::new(s));
        self
    }

    /// Overrides the separator inserted between sections.
    ///
    /// If set to an empty string, [`build`](Self::build) falls back to the
    /// default separator so sections never run together.
    pub fn separator(mut self, s: impl Into<String>) -> Self {
        self.separator = s.into();
        self
    }

    /// Builds the final prompt string.
    ///
    /// Only the sections that were set are emitted, joined by the configured
    /// separator. Returns an empty string if no part was set.
    pub fn build(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(i) = &self.instruction {
            parts.push(i.clone());
        }
        if let Some(c) = &self.context {
            parts.push(format!("Context:\n{}", c));
        }
        if !self.constraints.is_empty() {
            let rules: Vec<String> = self
                .constraints
                .iter()
                .enumerate()
                .map(|(i, c)| format!("{}. {}", i + 1, c.0))
                .collect();
            parts.push(format!("Rules:\n{}", rules.join("\n")));
        }
        if !self.examples.is_empty() {
            let rendered: Vec<String> = self.examples.iter().map(|e| e.render()).collect();
            parts.push(format!("Examples:\n{}", rendered.join("\n\n")));
        }
        if let Some(f) = &self.format_spec {
            parts.push(format!("Format:\n{}", f));
        }
        let separator = if self.separator.is_empty() {
            DEFAULT_SEPARATOR
        } else {
            &self.separator
        };
        parts.join(separator)
    }

    /// Returns `true` if an instruction has been set.
    pub fn has_instruction(&self) -> bool {
        self.instruction.is_some()
    }

    /// Returns `true` if at least one example has been added.
    pub fn has_examples(&self) -> bool {
        !self.examples.is_empty()
    }

    /// Returns the number of examples added.
    pub fn example_count(&self) -> usize {
        self.examples.len()
    }

    /// Returns the number of constraints added.
    pub fn constraint_count(&self) -> usize {
        self.constraints.len()
    }

    /// Returns `true` if no part of the prompt has been set, meaning
    /// [`build`](Self::build) would return an empty string.
    pub fn is_empty(&self) -> bool {
        self.instruction.is_none()
            && self.context.is_none()
            && self.format_spec.is_none()
            && self.examples.is_empty()
            && self.constraints.is_empty()
    }
}

impl std::fmt::Display for PromptParts {
    /// Writes the built prompt, identical to [`PromptParts::build`].
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.build())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instruction_only() {
        let p = PromptParts::new().instruction("Do this.").build();
        assert_eq!(p, "Do this.");
    }

    #[test]
    fn instruction_and_context() {
        let p = PromptParts::new()
            .instruction("Do this.")
            .context("Some context.")
            .build();
        assert!(p.contains("Do this."));
        assert!(p.contains("Context:"));
        assert!(p.contains("Some context."));
    }

    #[test]
    fn example_rendered() {
        let e = ExamplePair::new("hello", "greeting");
        assert_eq!(e.render(), "Input: hello\nOutput: greeting");
    }

    #[test]
    fn examples_section() {
        let p = PromptParts::new()
            .example(ExamplePair::new("in", "out"))
            .build();
        assert!(p.contains("Examples:"));
        assert!(p.contains("Input: in"));
    }

    #[test]
    fn examples_bulk_preserves_order() {
        let p = PromptParts::new()
            .examples(vec![ExamplePair::new("a", "1"), ExamplePair::new("b", "2")])
            .build();
        let first = p.find("Input: a").unwrap();
        let second = p.find("Input: b").unwrap();
        assert!(first < second);
        assert_eq!(p, "Examples:\nInput: a\nOutput: 1\n\nInput: b\nOutput: 2");
    }

    #[test]
    fn format_spec_included() {
        let p = PromptParts::new()
            .instruction("x")
            .format("JSON only.")
            .build();
        assert!(p.contains("Format:"));
        assert!(p.contains("JSON only."));
    }

    #[test]
    fn constraints_numbered() {
        let p = PromptParts::new()
            .constraint("Be concise.")
            .constraint("No markdown.")
            .build();
        assert!(p.contains("1. Be concise."));
        assert!(p.contains("2. No markdown."));
    }

    #[test]
    fn has_instruction_true() {
        let p = PromptParts::new().instruction("x");
        assert!(p.has_instruction());
    }

    #[test]
    fn has_instruction_false() {
        assert!(!PromptParts::new().has_instruction());
    }

    #[test]
    fn example_count() {
        let p = PromptParts::new()
            .example(ExamplePair::new("a", "b"))
            .example(ExamplePair::new("c", "d"));
        assert_eq!(p.example_count(), 2);
        assert!(p.has_examples());
    }

    #[test]
    fn constraint_count() {
        let p = PromptParts::new().constraint("a").constraint("b");
        assert_eq!(p.constraint_count(), 2);
    }

    #[test]
    fn custom_separator() {
        let p = PromptParts::new()
            .separator("\n---\n")
            .instruction("A")
            .context("B")
            .build();
        assert_eq!(p, "A\n---\nContext:\nB");
    }

    #[test]
    fn empty_separator_falls_back_to_default() {
        let p = PromptParts::new()
            .separator("")
            .instruction("A")
            .context("B")
            .build();
        assert_eq!(p, "A\n\nContext:\nB");
    }

    #[test]
    fn section_order_is_fixed() {
        let p = PromptParts::new()
            // Set in a deliberately scrambled order.
            .format("F")
            .example(ExamplePair::new("i", "o"))
            .constraint("C")
            .context("X")
            .instruction("I")
            .build();
        let instruction = p.find('I').unwrap();
        let context = p.find("Context:").unwrap();
        let rules = p.find("Rules:").unwrap();
        let examples = p.find("Examples:").unwrap();
        let format = p.find("Format:").unwrap();
        assert!(instruction < context);
        assert!(context < rules);
        assert!(rules < examples);
        assert!(examples < format);
    }

    #[test]
    fn full_prompt() {
        let p = PromptParts::new()
            .instruction("Classify sentiment.")
            .context("User review.")
            .constraint("One word only.")
            .example(ExamplePair::new("Great!", "positive"))
            .format("Reply: <label>")
            .build();
        assert!(p.contains("Classify"));
        assert!(p.contains("Context:"));
        assert!(p.contains("Rules:"));
        assert!(p.contains("Examples:"));
        assert!(p.contains("Format:"));
    }

    #[test]
    fn empty_builds_empty_string() {
        assert_eq!(PromptParts::new().build(), "");
        assert!(PromptParts::new().is_empty());
    }

    #[test]
    fn default_matches_new() {
        // Regression test: `default()` must use the same separator as `new()`.
        let via_default = PromptParts::default().instruction("A").context("B").build();
        let via_new = PromptParts::new().instruction("A").context("B").build();
        assert_eq!(via_default, via_new);
        assert_eq!(via_default, "A\n\nContext:\nB");
    }

    #[test]
    fn display_matches_build() {
        let p = PromptParts::new().instruction("Do this.").context("Here.");
        assert_eq!(p.to_string(), p.build());
    }

    #[test]
    fn is_empty_false_when_any_part_set() {
        assert!(!PromptParts::new().constraint("x").is_empty());
        assert!(!PromptParts::new().format("x").is_empty());
        assert!(!PromptParts::new().context("x").is_empty());
    }
}
