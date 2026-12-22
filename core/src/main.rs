use std::env;
use std::fs;
use std::process::{Command, Stdio};
use std::time::Instant;

fn resolve_alias(name: &str) -> &str {
    match name.to_ascii_lowercase().as_str() {
        "browser" | "chrome" => "Google Chrome",
        "chatgpt" => "ChatGPT",
        "finder" => "Finder",
        _ => name,
    }
}

fn run_osascript(script: &str) -> i32 {
    Command::new("osascript")
        .args(["-e", script])
        .status()
        .ok()
        .and_then(|x| x.code())
        .unwrap_or(1)
}

fn close_tab(pattern: &str) -> i32 {
    let script = format!(
        r#"tell application "Google Chrome"
  repeat with w in windows
    set i to 1
    repeat with t in tabs of w
      if URL of t contains "{}" then
        close tab i of w
      else
        set i to i + 1
      end if
    end repeat
  end repeat
end tell"#,
        pattern.replace('"', "")
    );
    run_osascript(&script)
}

fn excalidraw_paste(path: &str) -> i32 {
    let data = match fs::read(path) {
        Ok(d) => d,
        Err(_) => return 1,
    };
    let mut pb = match Command::new("pbcopy").stdin(Stdio::piped()).spawn() {
        Ok(c) => c,
        Err(_) => return 1,
    };
    if let Some(mut stdin) = pb.stdin.take() {
        use std::io::Write;
        if stdin.write_all(&data).is_err() {
            return 1;
        }
    }
    let _ = pb.wait();
    run_osascript(
        r#"tell application "Google Chrome" to activate
delay 0.3
tell application "System Events" to keystroke "v" using command down
delay 0.2
tell application "System Events" to key code 53
delay 0.15
tell application "System Events" to keystroke "!""#,
    )
}

fn open_app(target: &str) -> i32 {
    Command::new("open")
        .args(["-a", resolve_alias(target)])
        .status()
        .ok()
        .and_then(|x| x.code())
        .unwrap_or(1)
}

fn reveal_file(target: &str) -> i32 {
    Command::new("open")
        .args(["-R", target])
        .status()
        .ok()
        .and_then(|x| x.code())
        .unwrap_or(1)
}

fn main() {
    let t0 = Instant::now();
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: agy-turbo-core <open-app|close-tab|reveal-file|excalidraw-paste|intent> [arg]");
        std::process::exit(1);
    }

    let cmd = args[0].as_str();
    let target = args.get(1).map(|s| s.as_str()).unwrap_or("");

    let (layer, status) = match cmd {
        "open-app" => ("layer_1_native_rust", open_app(target)),
        "close-tab" => ("layer_1_native_rust", close_tab(target)),
        "reveal-file" => ("layer_1_native_rust", reveal_file(target)),
        "excalidraw-paste" => ("layer_1_native_rust", excalidraw_paste(target)),
        "intent" => {
            let lower = target.trim().trim_end_matches(&['.', '!', '?'][..]).to_ascii_lowercase();
            if let Some(rest) = lower.strip_prefix("open ").or_else(|| lower.strip_prefix("launch ")) {
                let app = rest.strip_prefix("the ").unwrap_or(rest).trim();
                ("layer_1_native_rust_fast_intent", open_app(app))
            } else if let Some(rest) = lower.strip_prefix("close ").and_then(|s| s.strip_suffix(" tab")) {
                let pat = rest.strip_prefix("the ").unwrap_or(rest).trim();
                ("layer_1_native_rust_fast_intent", close_tab(pat))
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
