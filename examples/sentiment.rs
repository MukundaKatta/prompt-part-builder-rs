//! Build a small few-shot sentiment-classification prompt.
//!
//! Run with: `cargo run --example sentiment`

use prompt_part_builder::{ExamplePair, PromptParts};

fn main() {
    let prompt = PromptParts::new()
        .instruction("Classify the sentiment of the review as positive, negative, or neutral.")
        .context("The user is reviewing a consumer product.")
        .constraint("Respond with a single lowercase word.")
        .constraint("Do not add any explanation.")
        .examples(vec![
            ExamplePair::new("Great product, exceeded my expectations!", "positive"),
            ExamplePair::new("It broke after two days.", "negative"),
            ExamplePair::new("It's fine, nothing special.", "neutral"),
        ])
        .format("Reply with exactly one of: positive | negative | neutral")
        .build();

    println!("{prompt}");
}
