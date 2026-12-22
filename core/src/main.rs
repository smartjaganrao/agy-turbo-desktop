use std::env;
use std::process::Command;
use std::time::Instant;

fn resolve_alias(name: &str) -> &str {
    match name.to_ascii_lowercase().as_str() {
        "browser" | "chrome" => "Google Chrome",
        "chatgpt" => "ChatGPT",
        "finder" => "Finder",
        _ => name,
    }
}

fn main() {
    let t0 = Instant::now();
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: agy-turbo-core <open-app|reveal-file|intent> [arg]");
        std::process::exit(1);
    }

    let cmd = args[0].as_str();
    let target = args.get(1).map(|s| s.as_str()).unwrap_or("");

    let (layer, status) = match cmd {
        "open-app" => {
            let app = resolve_alias(target);
            let s = Command::new("open").args(["-a", app]).status().ok().and_then(|x| x.code()).unwrap_or(1);
            ("layer_1_native_rust", s)
        }
        "reveal-file" => {
            let s = Command::new("open").args(["-R", target]).status().ok().and_then(|x| x.code()).unwrap_or(1);
            ("layer_1_native_rust", s)
        }
        "intent" => {
            let lower = target.to_ascii_lowercase();
            if let Some(rest) = lower.strip_prefix("open ").or_else(|| lower.strip_prefix("launch ")) {
                let app = resolve_alias(rest.trim_end_matches('.'));
                let s = Command::new("open").args(["-a", app]).status().ok().and_then(|x| x.code()).unwrap_or(1);
                ("layer_1_native_rust_fast_intent", s)
            } else {
                let elapsed_us = t0.elapsed().as_micros();
                println!(
                    "{{\"layer\":\"escalate\",\"llm_calls\":1,\"fallback\":[\"plan_once_llm\",\"open-computer-use\",\"deskDive\"],\"parse_us\":{}}}",
                    elapsed_us
                );
                return;
            }
        }
        _ => {
            let elapsed_us = t0.elapsed().as_micros();
            println!(
                "{{\"layer\":\"escalate\",\"cmd\":\"{}\",\"parse_us\":{}}}",
                cmd, elapsed_us
            );
            return;
        }
    };

    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!(
        "{{\"layer\":\"{}\",\"cmd\":\"{}\",\"elapsed_ms\":{:.3},\"exit_code\":{}}}",
        layer, cmd, elapsed_ms, status
    );
    std::process::exit(status);
}
