//! Real calls to every detected provider. Uses the user's quota, so ignored:
//!
//! ```sh
//! cargo test -p washi-ai --test live -- --ignored --nocapture
//! ```
//!
//! `WASHI_AI_ONLY=codex,gemini` limits the providers (matched against ids,
//! by prefix); `WASHI_AI_MODEL_<KIND>=name` (e.g. `WASHI_AI_MODEL_CODEX`)
//! overrides a CLI's default model.

use std::sync::atomic::AtomicBool;

#[test]
#[ignore = "runs the installed AI CLIs for real"]
fn every_provider_answers_pong() {
    let only: Option<Vec<String>> = std::env::var("WASHI_AI_ONLY")
        .ok()
        .map(|s| s.split(',').map(|p| p.trim().to_string()).collect());
    let providers = ai::detect();
    println!("search path: {}", ai::search_path().to_string_lossy());
    println!("detected: {:?}", providers.iter().map(ai::Provider::id).collect::<Vec<_>>());

    let mut failures = Vec::new();
    let mut ran = 0;
    for mut provider in providers {
        if let Some(only) = &only
            && !only.iter().any(|p| provider.id().starts_with(p.as_str()))
        {
            continue;
        }
        let var = format!("WASHI_AI_MODEL_{}", provider.kind.id().to_uppercase());
        if let Ok(model) = std::env::var(var) {
            provider.model = Some(model);
        }
        let request = ai::Request {
            system: "You are a test endpoint. Follow the instruction literally.".into(),
            prompt: "Reply with exactly: pong".into(),
        };
        let cancel = AtomicBool::new(false);
        let mut chunks = 0;
        let started = std::time::Instant::now();
        let result = ai::run(&provider, &request, &cancel, |_| chunks += 1);
        let elapsed = started.elapsed();
        ran += 1;
        match result {
            Ok(answer) => {
                let clean = ai::prompts::clean_answer(&answer);
                println!(
                    "{}: {clean:?} ({chunks} chunks, {:.1}s)",
                    provider.label(),
                    elapsed.as_secs_f32()
                );
                if !clean.to_lowercase().contains("pong") {
                    failures.push(format!("{}: unexpected answer {clean:?}", provider.label()));
                }
            }
            Err(error) => {
                println!("{}: ERROR {error:?} ({:.1}s)", provider.label(), elapsed.as_secs_f32());
                failures.push(format!("{}: {error}", provider.label()));
            }
        }
    }
    println!("ran {ran} provider(s)");
    assert!(failures.is_empty(), "{failures:#?}");
}
