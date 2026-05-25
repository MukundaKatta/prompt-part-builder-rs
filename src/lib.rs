/*!
prompt-part-builder: compose structured prompt parts.

Provides typed builders for the main components of a good prompt:
instruction, examples, context, format spec, and constraints.
Each part renders to a string suitable for inclusion in a system or user
prompt.

```rust
use prompt_part_builder::{PromptParts, ExamplePair};

let prompt = PromptParts::new()
    .instruction("Classify the sentiment as positive, negative, or neutral.")
    .context("The user is reviewing a product.")
    .example(ExamplePair::new("Great product!", "positive"))
    .format("Respond with one word only.")
    .build();
assert!(prompt.contains("Classify"));
assert!(prompt.contains("Great product!"));
```
*/

/// An input/output example pair.
#[derive(Debug, Clone)]
pub struct ExamplePair {
    pub input: String,
    pub output: String,
}

impl ExamplePair {
    pub fn new(input: impl Into<String>, output: impl Into<String>) -> Self {
        Self { input: input.into(), output: output.into() }
    }

    pub fn render(&self) -> String {
        format!("Input: {}\nOutput: {}", self.input, self.output)
    }
}

/// A constraint or rule for the model.
#[derive(Debug, Clone)]
pub struct Constraint(pub String);

impl Constraint {
    pub fn new(s: impl Into<String>) -> Self { Self(s.into()) }
}

/// Composes a structured prompt from typed parts.
#[derive(Debug, Default)]
pub struct PromptParts {
    instruction: Option<String>,
    context: Option<String>,
    examples: Vec<ExamplePair>,
    format_spec: Option<String>,
    constraints: Vec<Constraint>,
    separator: String,
}

impl PromptParts {
    pub fn new() -> Self {
        Self { separator: "\n\n".into(), ..Default::default() }
    }

    pub fn instruction(mut self, s: impl Into<String>) -> Self {
        self.instruction = Some(s.into()); self
    }

    pub fn context(mut self, s: impl Into<String>) -> Self {
        self.context = Some(s.into()); self
    }

    pub fn example(mut self, e: ExamplePair) -> Self {
        self.examples.push(e); self
    }

    pub fn examples(mut self, ex: Vec<ExamplePair>) -> Self {
        self.examples.extend(ex); self
    }

    pub fn format(mut self, s: impl Into<String>) -> Self {
        self.format_spec = Some(s.into()); self
    }

    pub fn constraint(mut self, s: impl Into<String>) -> Self {
        self.constraints.push(Constraint::new(s)); self
    }

    pub fn separator(mut self, s: impl Into<String>) -> Self {
        self.separator = s.into(); self
    }

    /// Build the final prompt string.
    pub fn build(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(i) = &self.instruction {
            parts.push(i.clone());
        }
        if let Some(c) = &self.context {
            parts.push(format!("Context:\n{}", c));
        }
        if !self.constraints.is_empty() {
            let rules: Vec<String> = self.constraints.iter().enumerate()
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
        parts.join(&self.separator)
    }

    pub fn has_instruction(&self) -> bool { self.instruction.is_some() }
    pub fn has_examples(&self) -> bool { !self.examples.is_empty() }
    pub fn example_count(&self) -> usize { self.examples.len() }
    pub fn constraint_count(&self) -> usize { self.constraints.len() }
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
        let p = PromptParts::new().instruction("Do this.").context("Some context.").build();
        assert!(p.contains("Do this."));
        assert!(p.contains("Context:"));
        assert!(p.contains("Some context."));
    }

    #[test]
    fn example_rendered() {
        let e = ExamplePair::new("hello", "greeting");
        assert!(e.render().contains("hello"));
        assert!(e.render().contains("greeting"));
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
    fn format_spec_included() {
        let p = PromptParts::new().instruction("x").format("JSON only.").build();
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
        assert!(p.contains("---"));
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
    }
}
