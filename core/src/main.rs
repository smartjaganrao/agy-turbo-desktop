use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, PartialEq, Eq)]
struct Intent {
    layer: &'static str,
    cmd: String,
    arg: String,
}

#[derive(Debug)]
struct ExecResult {
    layer: &'static str,
    cmd: String,
    exit_code: i32,
    detail: String,
    elapsed_ms: f64,
}

fn resolve_alias(name: &str) -> &str {
    match name.trim().to_ascii_lowercase().as_str() {
        "browser" | "chrome" => "Google Chrome",
        "chatgpt" => "ChatGPT",
        "finder" => "Finder",
        "spotify" | "music" => "Spotify",
        "calc" | "calculator" => "Calculator",
        "code" | "vscode" => "Visual Studio Code",
        "term" | "terminal" => "Terminal",
        "notes" => "Notes",
        "calendar" => "Calendar",
        "mail" => "Mail",
        "slack" => "Slack",
        "whatsapp" => "WhatsApp",
        "antigravity" => "Antigravity",
        _ => name.trim(),
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn applescript_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' | '\n' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

fn parse_intent(raw: &str) -> Option<Intent> {
    let trimmed = raw.trim().trim_end_matches(&['.', '!', '?'][..]).trim();
    let lower = trimmed.to_ascii_lowercase();

    if lower.is_empty() {
        return None;
    }

    if matches!(
        lower.as_str(),
        "play" | "resume" | "play music" | "play spotify" | "play song" | "play the song" | "play the music" | "resume music" | "resume spotify"
    ) {
        return Some(Intent {
            layer: "layer_1_native_rust_fast_intent",
            cmd: "media".to_string(),
            arg: "play".to_string(),
        });
    }

    if matches!(
        lower.as_str(),
        "pause" | "stop" | "pause music" | "stop music" | "pause spotify" | "stop spotify" | "pause song" | "stop song" | "pause the music" | "stop the music" | "pause the song" | "stop the song"
    ) {
        return Some(Intent {
            layer: "layer_1_native_rust_fast_intent",
            cmd: "media".to_string(),
            arg: "pause".to_string(),
        });
    }

    if matches!(
        lower.as_str(),
        "toggle music" | "toggle spotify" | "toggle playback"
    ) {
        return Some(Intent {
            layer: "layer_1_native_rust_fast_intent",
            cmd: "media".to_string(),
            arg: "toggle".to_string(),
        });
    }

    if matches!(lower.as_str(), "next track" | "next song" | "skip song" | "skip track") {
        return Some(Intent {
            layer: "layer_1_native_rust_fast_intent",
            cmd: "media".to_string(),
            arg: "next".to_string(),
        });
    }

    if matches!(
        lower.as_str(),
        "prev track" | "previous track" | "prev song" | "previous song"
    ) {
        return Some(Intent {
            layer: "layer_1_native_rust_fast_intent",
            cmd: "media".to_string(),
            arg: "prev".to_string(),
        });
    }

    if matches!(
        lower.as_str(),
        "media status" | "now playing" | "what song" | "current song" | "spotify status"
    ) {
        return Some(Intent {
            layer: "layer_1_native_rust_fast_intent",
            cmd: "media".to_string(),
            arg: "status".to_string(),
        });
    }

    if matches!(
        lower.as_str(),
        "active tab" | "what tab" | "current tab" | "chrome info"
    ) {
        return Some(Intent {
            layer: "layer_2_chrome_applescript",
            cmd: "chrome-info".to_string(),
            arg: String::new(),
        });
    }

    if let Some(rest) = lower
        .strip_prefix("minimize ")
        .or_else(|| lower.strip_prefix("minimise "))
    {
        let app = rest
            .strip_prefix("the ")
            .unwrap_or(rest)
            .strip_suffix(" app")
            .unwrap_or(rest.strip_prefix("the ").unwrap_or(rest))
            .trim();
        if !app.is_empty() {
            return Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "minimize-app".to_string(),
                arg: resolve_alias(app).to_string(),
            });
        }
    }

    if let Some(rest) = lower
        .strip_prefix("restore ")
        .or_else(|| lower.strip_prefix("unminimize "))
        .or_else(|| lower.strip_prefix("unminimise "))
    {
        let app = rest
            .strip_prefix("the ")
            .unwrap_or(rest)
            .strip_suffix(" app")
            .unwrap_or(rest.strip_prefix("the ").unwrap_or(rest))
            .trim();
        if !app.is_empty() {
            return Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "restore-app".to_string(),
                arg: resolve_alias(app).to_string(),
            });
        }
    }

    if let Some(rest) = lower
        .strip_prefix("close ")
        .or_else(|| lower.strip_prefix("quit "))
        .and_then(|s| s.strip_suffix(" tab"))
    {
        let pat = rest.strip_prefix("the ").unwrap_or(rest).trim();
        if !pat.is_empty() {
            return Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "close-tab".to_string(),
                arg: pat.to_string(),
            });
        }
    }

    if let Some(rest) = lower
        .strip_prefix("minimize ")
        .or_else(|| lower.strip_prefix("minimise "))
    {
        let app = rest
            .strip_prefix("the ")
            .unwrap_or(rest)
            .strip_suffix(" app")
            .unwrap_or(rest.strip_prefix("the ").unwrap_or(rest))
            .trim();
        if !app.is_empty() {
            return Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "minimize-app".to_string(),
                arg: resolve_alias(app).to_string(),
            });
        }
    }

    if let Some(rest) = lower
        .strip_prefix("restore ")
        .or_else(|| lower.strip_prefix("unminimize "))
        .or_else(|| lower.strip_prefix("unminimise "))
    {
        let app = rest
            .strip_prefix("the ")
            .unwrap_or(rest)
            .strip_suffix(" app")
            .unwrap_or(rest.strip_prefix("the ").unwrap_or(rest))
            .trim();
        if !app.is_empty() {
            return Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "restore-app".to_string(),
                arg: resolve_alias(app).to_string(),
            });
        }
    }

    if let Some(rest) = lower
        .strip_prefix("close ")
        .or_else(|| lower.strip_prefix("quit "))
    {
        let app = rest
            .strip_prefix("the ")
            .unwrap_or(rest)
            .strip_suffix(" app")
            .unwrap_or(rest.strip_prefix("the ").unwrap_or(rest))
            .trim();
        if !app.is_empty() {
            return Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "close-app".to_string(),
                arg: resolve_alias(app).to_string(),
            });
        }
    }

    if let Some(rest) = lower
        .strip_prefix("open ")
        .or_else(|| lower.strip_prefix("launch "))
    {
        let app = rest
            .strip_prefix("the ")
            .unwrap_or(rest)
            .strip_suffix(" app")
            .unwrap_or(rest.strip_prefix("the ").unwrap_or(rest))
            .trim();
        if !app.is_empty() {
            return Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "open-app".to_string(),
                arg: resolve_alias(app).to_string(),
            });
        }
    }

    if let Some(rest) = lower.strip_prefix("reveal ") {
        let orig_rest = &trimmed[trimmed.len() - rest.len()..];
        let path = orig_rest.strip_prefix("the ").unwrap_or(orig_rest).trim();
        if !path.is_empty() {
            return Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "reveal-file".to_string(),
                arg: path.to_string(),
            });
        }
    }

    if let Some(rest) = lower
        .strip_prefix("bounds of ")
        .or_else(|| lower.strip_prefix("window bounds of "))
        .or_else(|| lower.strip_prefix("window bounds "))
    {
        let app = rest.strip_prefix("the ").unwrap_or(rest).trim();
        if !app.is_empty() {
            return Some(Intent {
                layer: "layer_3_dpi_bounds",
                cmd: "window-bounds".to_string(),
                arg: resolve_alias(app).to_string(),
            });
        }
    }

    None
}

fn run_osascript_capture(script: &str) -> (i32, String) {
    match Command::new("osascript").args(["-e", script]).output() {
        Ok(out) => {
            let code = out.status.code().unwrap_or(1);
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let detail = if code == 0 {
                stdout
            } else if !stderr.is_empty() {
                stderr
            } else {
                stdout
            };
            (code, detail)
        }
        Err(e) => (1, e.to_string()),
    }
}

fn open_app(target: &str) -> (i32, String) {
    let app = resolve_alias(target);
    match Command::new("open").args(["-a", app]).output() {
        Ok(out) => {
            let code = out.status.code().unwrap_or(1);
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            (code, if code == 0 { app.to_string() } else { err })
        }
        Err(e) => (1, e.to_string()),
    }
}

fn close_app(target: &str) -> (i32, String) {
    let app = resolve_alias(target);
    let script = format!("tell application \"{}\" to quit", applescript_escape(app));
    let (code, detail) = run_osascript_capture(&script);
    if code == 0 {
        (0, format!("quit {}", app))
    } else {
        (code, detail)
    }
}

fn close_tab(pattern: &str) -> (i32, String) {
    let escaped = applescript_escape(pattern);
    let script = format!(
        r#"tell application "Google Chrome"
  set closedCount to 0
  repeat with w in windows
    set i to 1
    repeat with t in tabs of w
      if URL of t contains "{}" then
        close tab i of w
        set closedCount to closedCount + 1
      else
        set i to i + 1
      end if
    end repeat
  end repeat
  return closedCount as string
end tell"#,
        escaped
    );
    let (code, detail) = run_osascript_capture(&script);
    if code == 0 {
        (0, format!("closed={}", detail))
    } else {
        (code, detail)
    }
}

fn minimize_app(target: &str) -> (i32, String) {
    let app = resolve_alias(target);
    let prop = if app == "Google Chrome" {
        "minimized"
    } else {
        "miniaturized"
    };
    let script = format!(
        "tell application \"{}\" to set {} of front window to true",
        applescript_escape(app),
        prop
    );
    let (code, detail) = run_osascript_capture(&script);
    if code == 0 {
        (0, format!("minimized={}", app))
    } else {
        (code, detail)
    }
}

fn restore_app(target: &str) -> (i32, String) {
    let app = resolve_alias(target);
    let prop = if app == "Google Chrome" {
        "minimized"
    } else {
        "miniaturized"
    };
    let script = format!(
        "tell application \"{}\" to set {} of front window to false\ntell application \"{}\" to activate",
        applescript_escape(app),
        prop,
        applescript_escape(app)
    );
    let (code, detail) = run_osascript_capture(&script);
    if code == 0 {
        (0, format!("restored={}", app))
    } else {
        (code, detail)
    }
}

fn reveal_file(target: &str) -> (i32, String) {
    match Command::new("open").args(["-R", target]).output() {
        Ok(out) => {
            let code = out.status.code().unwrap_or(1);
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            (code, if code == 0 { target.to_string() } else { err })
        }
        Err(e) => (1, e.to_string()),
    }
}

fn excalidraw_paste(path: &str) -> (i32, String) {
    let data = match fs::read(path) {
        Ok(d) => d,
        Err(e) => return (1, e.to_string()),
    };
    let mut pb = match Command::new("pbcopy").stdin(Stdio::piped()).spawn() {
        Ok(c) => c,
        Err(e) => return (1, e.to_string()),
    };
    if let Some(mut stdin) = pb.stdin.take() {
        if let Err(e) = stdin.write_all(&data) {
            return (1, e.to_string());
        }
    }
    let _ = pb.wait();
    run_osascript_capture(
        r#"tell application "Google Chrome" to activate
delay 0.3
tell application "System Events" to keystroke "v" using command down
delay 0.2
tell application "System Events" to key code 53
delay 0.15
tell application "System Events" to keystroke "!""#,
    )
}

fn spotify_status() -> (i32, String) {
    let script = r#"tell application "Spotify"
  set playerState to player state as string
  if playerState is "stopped" then
    return playerState
  else
    return playerState & " | " & (name of current track) & " — " & (artist of current track)
  end if
end tell"#;
    run_osascript_capture(script)
}

fn media_cmd(action: &str) -> (i32, String) {
    let normalized = action.trim().to_ascii_lowercase();
    let (apple_verb, expected_state): (&str, Option<&str>) = match normalized.as_str() {
        "play" | "resume" => ("play", Some("playing")),
        "pause" | "stop" => ("pause", Some("paused")),
        "toggle" | "playpause" => ("playpause", None),
        "next" => ("next track", None),
        "prev" | "previous" => ("previous track", None),
        "status" | "" => return spotify_status(),
        other => return (1, format!("unsupported media action: {}", other)),
    };

    let cmd_script = format!("tell application \"Spotify\" to {}", apple_verb);
    let (code, err) = run_osascript_capture(&cmd_script);
    if code != 0 {
        return (code, err);
    }

    if let Some(expected) = expected_state {
        thread::sleep(Duration::from_millis(250));
        let (st_code, st_detail) = spotify_status();
        if st_code == 0 && st_detail.starts_with(expected) {
            return (0, st_detail);
        }
        // Retry once when Spotify lags right after launch or transition.
        let _ = run_osascript_capture(&cmd_script);
        thread::sleep(Duration::from_millis(300));
        return spotify_status();
    }

    thread::sleep(Duration::from_millis(120));
    spotify_status()
}

fn chrome_info() -> (i32, String) {
    let script = r#"tell application "Google Chrome"
  set t to active tab of front window
  set b to bounds of front window
  return (title of t) & linefeed & (URL of t) & linefeed & (item 1 of b as string) & "," & (item 2 of b as string) & "," & (item 3 of b as string) & "," & (item 4 of b as string)
end tell"#;
    let (code, detail) = run_osascript_capture(script);
    if code != 0 {
        return (code, detail);
    }
    let parts: Vec<&str> = detail.split('\n').collect();
    if parts.len() == 3 {
        let coords: Vec<&str> = parts[2].split(',').collect();
        if coords.len() == 4 {
            let left: i32 = coords[0].trim().parse().unwrap_or(0);
            let top: i32 = coords[1].trim().parse().unwrap_or(0);
            let right: i32 = coords[2].trim().parse().unwrap_or(0);
            let bottom: i32 = coords[3].trim().parse().unwrap_or(0);
            return (
                0,
                format!(
                    "{{\"title\":\"{}\",\"url\":\"{}\",\"bounds\":{{\"left\":{},\"top\":{},\"right\":{},\"bottom\":{},\"width\":{},\"height\":{}}}}}",
                    json_escape(parts[0].trim()),
                    json_escape(parts[1].trim()),
                    left,
                    top,
                    right,
                    bottom,
                    right - left,
                    bottom - top
                ),
            );
        }
    }
    (0, detail)
}

fn chrome_js(js: &str) -> (i32, String) {
    let script = format!(
        "tell application \"Google Chrome\" to tell active tab of front window to execute javascript \"{}\"",
        applescript_escape(js)
    );
    run_osascript_capture(&script)
}

fn find_screen_info_scale() -> Option<String> {
    let candidates = [
        env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("agy-screen-info"))),
        Some(Path::new("agy-screen-info").to_path_buf()),
    ];
    for candidate in candidates.into_iter().flatten() {
        if let Ok(out) = Command::new(&candidate).output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !text.is_empty() {
                    return Some(text);
                }
            }
        }
    }
    None
}

fn window_bounds(target: &str) -> (i32, String) {
    let app = resolve_alias(target);
    let (code, detail) = if app.eq_ignore_ascii_case("Google Chrome") {
        let script = r#"tell application "Google Chrome"
  set b to bounds of front window
  return (item 1 of b as string) & "," & (item 2 of b as string) & "," & (item 3 of b as string) & "," & (item 4 of b as string)
end tell"#;
        run_osascript_capture(script)
    } else {
        let script = format!(
            r#"tell application "System Events"
  tell process "{}"
    set p to position of window 1
    set s to size of window 1
    set x to item 1 of p
    set y to item 2 of p
    set w to item 1 of s
    set h to item 2 of s
    return (x as string) & "," & (y as string) & "," & ((x + w) as string) & "," & ((y + h) as string)
  end tell
end tell"#,
            applescript_escape(app)
        );
        run_osascript_capture(&script)
    };
    if code != 0 {
        return (code, detail);
    }
    let coords: Vec<&str> = detail.split(',').collect();
    if coords.len() == 4 {
        let left: i32 = coords[0].trim().parse().unwrap_or(0);
        let top: i32 = coords[1].trim().parse().unwrap_or(0);
        let right: i32 = coords[2].trim().parse().unwrap_or(0);
        let bottom: i32 = coords[3].trim().parse().unwrap_or(0);
        let screen_json = find_screen_info_scale().unwrap_or_else(|| "null".to_string());
        return (
            0,
            format!(
                "{{\"app\":\"{}\",\"left\":{},\"top\":{},\"right\":{},\"bottom\":{},\"width\":{},\"height\":{},\"screen\":{}}}",
                json_escape(app),
                left,
                top,
                right,
                bottom,
                right - left,
                bottom - top,
                screen_json
            ),
        );
    }
    (1, format!("unexpected bounds output: {}", detail))
}

fn format_exec_json(res: &ExecResult) -> String {
    let trimmed = res.detail.trim();
    let detail_field = if (trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']'))
    {
        trimmed.to_string()
    } else {
        format!("\"{}\"", json_escape(trimmed))
    };
    format!(
        "{{\"layer\":\"{}\",\"cmd\":\"{}\",\"elapsed_ms\":{:.3},\"exit_code\":{},\"detail\":{}}}",
        json_escape(res.layer),
        json_escape(&res.cmd),
        res.elapsed_ms,
        res.exit_code,
        detail_field
    )
}

fn execute_command(cmd: &str, arg: &str, dry_run: bool) -> ExecResult {
    let t0 = Instant::now();
    if cmd == "intent" {
        match parse_intent(arg) {
            Some(intent) => {
                if dry_run {
                    let elapsed_us = t0.elapsed().as_micros();
                    return ExecResult {
                        layer: intent.layer,
                        cmd: intent.cmd.clone(),
                        exit_code: 0,
                        detail: format!(
                            "{{\"dry_run\":true,\"target\":\"{}\",\"parse_us\":{},\"llm_calls\":0}}",
                            json_escape(&intent.arg),
                            elapsed_us
                        ),
                        elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
                    };
                }
                let mut res = execute_command(&intent.cmd, &intent.arg, false);
                res.layer = intent.layer;
                res.elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
                return res;
            }
            None => {
                let elapsed_us = t0.elapsed().as_micros();
                return ExecResult {
                    layer: "escalate",
                    cmd: "intent".to_string(),
                    exit_code: 0,
                    detail: format!(
                        "{{\"dry_run\":{},\"llm_calls\":1,\"fallback\":[\"plan_once_llm\",\"open-computer-use\",\"deskDive\"],\"parse_us\":{}}}",
                        dry_run, elapsed_us
                    ),
                    elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
                };
            }
        }
    }

    if dry_run {
        let elapsed_us = t0.elapsed().as_micros();
        return ExecResult {
            layer: match cmd {
                "chrome-info" | "chrome-js" => "layer_2_chrome_applescript",
                "window-bounds" => "layer_3_dpi_bounds",
                _ => "layer_1_native_rust",
            },
            cmd: cmd.to_string(),
            exit_code: 0,
            detail: format!(
                "{{\"dry_run\":true,\"target\":\"{}\",\"parse_us\":{}}}",
                json_escape(arg),
                elapsed_us
            ),
            elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
        };
    }

    let (layer, (exit_code, detail)) = match cmd {
        "open-app" => ("layer_1_native_rust", open_app(arg)),
        "close-app" => ("layer_1_native_rust", close_app(arg)),
        "minimize-app" => ("layer_1_native_rust", minimize_app(arg)),
        "restore-app" => ("layer_1_native_rust", restore_app(arg)),
        "close-tab" => ("layer_1_native_rust", close_tab(arg)),
        "reveal-file" => ("layer_1_native_rust", reveal_file(arg)),
        "excalidraw-paste" => ("layer_1_native_rust", excalidraw_paste(arg)),
        "media" => ("layer_1_native_rust", media_cmd(arg)),
        "chrome-info" => ("layer_2_chrome_applescript", chrome_info()),
        "chrome-js" => ("layer_2_chrome_applescript", chrome_js(arg)),
        "window-bounds" => ("layer_3_dpi_bounds", window_bounds(arg)),
        _ => (
            "escalate",
            (
                1,
                format!(
                    "{{\"error\":\"unknown command\",\"cmd\":\"{}\"}}",
                    json_escape(cmd)
                ),
            ),
        ),
    };

    ExecResult {
        layer,
        cmd: cmd.to_string(),
        exit_code,
        detail,
        elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
    }
}

fn run_batch(dry_run: bool) -> (i32, String) {
    let stdin = io::stdin();
    let mut results = Vec::new();
    let mut overall = 0;
    for line in stdin.lock().lines().flatten() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let (cmd, arg) = match trimmed.split_once(char::is_whitespace) {
            Some((c, rest)) => (c, rest.trim()),
            None => (trimmed, ""),
        };
        let res = execute_command(cmd, arg, dry_run);
        if res.exit_code != 0 {
            overall = 1;
        }
        results.push(format_exec_json(&res));
    }
    (overall, format!("[{}]", results.join(",")))
}

// --- Minimal zero-dependency JSON parser for MCP stdio JSON-RPC 2.0 ---

#[derive(Debug, Clone)]
enum JsonVal {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(BTreeMap<String, JsonVal>),
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn parse_val(&mut self) -> Result<JsonVal, String> {
        self.skip_ws();
        let b = *self.bytes.get(self.pos).ok_or("unexpected eof")?;
        match b {
            b'"' => self.parse_str().map(JsonVal::Str),
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b't' => self.expect_lit(b"true", JsonVal::Bool(true)),
            b'f' => self.expect_lit(b"false", JsonVal::Bool(false)),
            b'n' => self.expect_lit(b"null", JsonVal::Null),
            b'-' | b'0'..=b'9' => self.parse_num(),
            _ => Err(format!("unexpected byte: {}", b as char)),
        }
    }

    fn expect_lit(&mut self, lit: &[u8], val: JsonVal) -> Result<JsonVal, String> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err("invalid literal".to_string())
        }
    }

    fn parse_num(&mut self) -> Result<JsonVal, String> {
        let start = self.pos;
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.' | b'e' | b'E') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid utf8")?
            .to_string();
        Ok(JsonVal::Num(s))
    }

    fn parse_str(&mut self) -> Result<String, String> {
        self.pos += 1; // opening quote
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            if b == b'"' {
                return Ok(out);
            }
            if b == b'\\' {
                let esc = *self.bytes.get(self.pos).ok_or("bad escape")?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'u' => {
                        if self.pos + 4 > self.bytes.len() {
                            return Err("short unicode escape".to_string());
                        }
                        let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                            .map_err(|_| "bad utf8")?;
                        self.pos += 4;
                        let code = u32::from_str_radix(hex, 16).map_err(|_| "bad hex")?;
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                    }
                    _ => return Err("unknown escape".to_string()),
                }
            } else {
                // Decode full UTF-8 char sequence safely.
                self.pos -= 1;
                let rest = std::str::from_utf8(&self.bytes[self.pos..])
                    .map_err(|_| "invalid utf8 in string")?;
                let ch = rest.chars().next().ok_or("empty utf8")?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        Err("unterminated string".to_string())
    }

    fn parse_arr(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Ok(JsonVal::Arr(items));
        }
        loop {
            items.push(self.parse_val()?);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(&b',') => self.pos += 1,
                Some(&b']') => {
                    self.pos += 1;
                    return Ok(JsonVal::Arr(items));
                }
                _ => return Err("expected ',' or ']'".to_string()),
            }
        }
    }

    fn parse_obj(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Ok(JsonVal::Obj(map));
        }
        loop {
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b'"') {
                return Err("expected string key".to_string());
            }
            let key = self.parse_str()?;
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b':') {
                return Err("expected ':'".to_string());
            }
            self.pos += 1;
            let val = self.parse_val()?;
            map.insert(key, val);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(&b',') => self.pos += 1,
                Some(&b'}') => {
                    self.pos += 1;
                    return Ok(JsonVal::Obj(map));
                }
                _ => return Err("expected ',' or '}'".to_string()),
            }
        }
    }
}

fn json_get_obj<'a>(val: &'a JsonVal, key: &str) -> Option<&'a JsonVal> {
    if let JsonVal::Obj(m) = val {
        m.get(key)
    } else {
        None
    }
}

fn json_as_str(val: Option<&JsonVal>) -> &str {
    match val {
        Some(JsonVal::Str(s)) => s.as_str(),
        _ => "",
    }
}

fn json_as_bool(val: Option<&JsonVal>) -> bool {
    matches!(val, Some(JsonVal::Bool(true)))
}

fn json_as_arr(val: Option<&JsonVal>) -> Option<&Vec<JsonVal>> {
    match val {
        Some(JsonVal::Arr(items)) => Some(items),
        _ => None,
    }
}

fn json_id_raw(val: Option<&JsonVal>) -> String {
    match val {
        Some(JsonVal::Num(n)) => n.clone(),
        Some(JsonVal::Str(s)) => format!("\"{}\"", json_escape(s)),
        _ => "null".to_string(),
    }
}

fn mcp_tools_list_json() -> &'static str {
    r#"{"tools":[{"name":"turbo_intent","description":"Route or run a natural-language desktop intent using the fast zero-LLM Rust router.","inputSchema":{"type":"object","properties":{"text":{"type":"string"},"dry_run":{"type":"boolean"}},"required":["text"]}},{"name":"turbo_open_app","description":"Open or focus a macOS application by name or alias (e.g. chrome, finder, spotify, calc).","inputSchema":{"type":"object","properties":{"app":{"type":"string"}},"required":["app"]}},{"name":"turbo_close_app","description":"Quit a macOS application cleanly via AppleScript.","inputSchema":{"type":"object","properties":{"app":{"type":"string"}},"required":["app"]}},{"name":"turbo_close_tab","description":"Close all Google Chrome tabs matching a URL substring.","inputSchema":{"type":"object","properties":{"pattern":{"type":"string"}},"required":["pattern"]}},{"name":"turbo_media","description":"Control Spotify playback (play, pause, toggle, status, next, prev) with closed-loop state verification.","inputSchema":{"type":"object","properties":{"action":{"type":"string"}},"required":["action"]}},{"name":"turbo_chrome_info","description":"Return active Google Chrome tab title, URL, and window bounds in one call.","inputSchema":{"type":"object","properties":{}}},{"name":"turbo_chrome_js","description":"Execute targeted DOM JavaScript in the active Google Chrome tab (deterministic Layer 2).","inputSchema":{"type":"object","properties":{"js":{"type":"string"}},"required":["js"]}},{"name":"turbo_window_bounds","description":"Return front window bounds and Retina DPI scale for an app before any fallback click.","inputSchema":{"type":"object","properties":{"app":{"type":"string"}},"required":["app"]}},{"name":"turbo_reveal_file","description":"Reveal a file or folder in Finder.","inputSchema":{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}},{"name":"turbo_batch","description":"Execute multiple agy-turbo-core commands sequentially in a single MCP call to eliminate round-trip latency.","inputSchema":{"type":"object","properties":{"commands":{"type":"array","items":{"type":"object","properties":{"cmd":{"type":"string"},"arg":{"type":"string"}},"required":["cmd"]}},"dry_run":{"type":"boolean"}},"required":["commands"]}}]}"#
}

fn handle_mcp_line(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parsed = match JsonParser::new(trimmed).parse_val() {
        Ok(v) => v,
        Err(e) => {
            return Some(format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":null,\"error\":{{\"code\":-32700,\"message\":\"{}\"}}}}",
                json_escape(&e)
            ));
        }
    };
    let id_val = json_get_obj(&parsed, "id");
    let method = json_as_str(json_get_obj(&parsed, "method"));
    let params = json_get_obj(&parsed, "params");

    // Notifications have no id and expect no reply.
    if id_val.is_none() || method.starts_with("notifications/") {
        return None;
    }
    let id_raw = json_id_raw(id_val);

    let response = match method {
        "initialize" => format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"agy-turbo-core\",\"version\":\"0.2.0\"}}}}}}",
            id_raw
        ),
        "ping" => format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{}}}}", id_raw),
        "tools/list" => format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}",
            id_raw,
            mcp_tools_list_json()
        ),
        "tools/call" => {
            let name = params.map(|p| json_as_str(json_get_obj(p, "name"))).unwrap_or("");
            let args = params.and_then(|p| json_get_obj(p, "arguments"));
            let res = match name {
                "turbo_intent" => {
                    let text = args.map(|a| json_as_str(json_get_obj(a, "text"))).unwrap_or("");
                    let dry_run = args.map(|a| json_as_bool(json_get_obj(a, "dry_run"))).unwrap_or(false);
                    execute_command("intent", text, dry_run)
                }
                "turbo_open_app" => execute_command("open-app", args.map(|a| json_as_str(json_get_obj(a, "app"))).unwrap_or(""), false),
                "turbo_close_app" => execute_command("close-app", args.map(|a| json_as_str(json_get_obj(a, "app"))).unwrap_or(""), false),
                "turbo_close_tab" => execute_command("close-tab", args.map(|a| json_as_str(json_get_obj(a, "pattern"))).unwrap_or(""), false),
                "turbo_media" => execute_command("media", args.map(|a| json_as_str(json_get_obj(a, "action"))).unwrap_or("status"), false),
                "turbo_chrome_info" => execute_command("chrome-info", "", false),
                "turbo_chrome_js" => execute_command("chrome-js", args.map(|a| json_as_str(json_get_obj(a, "js"))).unwrap_or(""), false),
                "turbo_window_bounds" => execute_command("window-bounds", args.map(|a| json_as_str(json_get_obj(a, "app"))).unwrap_or("Google Chrome"), false),
                "turbo_reveal_file" => execute_command("reveal-file", args.map(|a| json_as_str(json_get_obj(a, "path"))).unwrap_or(""), false),
                "turbo_batch" => {
                    let t0 = Instant::now();
                    let dry_run = args.map(|a| json_as_bool(json_get_obj(a, "dry_run"))).unwrap_or(false);
                    let mut out_items = Vec::new();
                    let mut overall = 0;
                    if let Some(items) = args.and_then(|a| json_as_arr(json_get_obj(a, "commands"))) {
                        for item in items {
                            let c = json_as_str(json_get_obj(item, "cmd"));
                            let a = json_as_str(json_get_obj(item, "arg"));
                            let step = execute_command(c, a, dry_run);
                            if step.exit_code != 0 {
                                overall = 1;
                            }
                            out_items.push(format_exec_json(&step));
                        }
                    } else {
                        overall = 1;
                    }
                    ExecResult {
                        layer: "layer_1_native_rust_batch",
                        cmd: "batch".to_string(),
                        exit_code: overall,
                        detail: format!("[{}]", out_items.join(",")),
                        elapsed_ms: t0.elapsed().as_secs_f64() * 1000.0,
                    }
                }
                other => ExecResult {
                    layer: "escalate",
                    cmd: other.to_string(),
                    exit_code: 1,
                    detail: format!("unknown tool: {}", other),
                    elapsed_ms: 0.0,
                },
            };
            let text = format_exec_json(&res);
            let is_err = res.exit_code != 0;
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}],\"isError\":{}}}}}",
                id_raw,
                json_escape(&text),
                is_err
            )
        }
        _ => format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":-32601,\"message\":\"method not found: {}\"}}}}",
            id_raw,
            json_escape(method)
        ),
    };
    Some(response)
}

fn serve_mcp_stdio() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines().flatten() {
        if let Some(reply) = handle_mcp_line(&line) {
            let _ = writeln!(stdout, "{}", reply);
            let _ = stdout.flush();
        }
    }
}

fn print_usage() {
    eprintln!(
        "Usage: agy-turbo-core [--dry-run] <open-app|close-app|close-tab|reveal-file|excalidraw-paste|media|chrome-info|chrome-js|window-bounds|batch|intent|mcp> [arg]"
    );
}

fn main() {
    let mut dry_run = false;
    let mut pos_args = Vec::new();
    for a in env::args().skip(1) {
        if a == "--dry-run" {
            dry_run = true;
        } else if a == "--help" || a == "-h" {
            print_usage();
            return;
        } else {
            pos_args.push(a);
        }
    }

    if pos_args.is_empty() {
        print_usage();
        std::process::exit(1);
    }

    let cmd = pos_args[0].as_str();
    let target = if pos_args.len() > 1 {
        pos_args[1..].join(" ")
    } else {
        String::new()
    };

    if cmd == "mcp" {
        serve_mcp_stdio();
        return;
    }

    if cmd == "batch" {
        let (code, output) = run_batch(dry_run);
        println!("{}", output);
        std::process::exit(code);
    }

    let res = execute_command(cmd, &target, dry_run);
    println!("{}", format_exec_json(&res));
    std::process::exit(res.exit_code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_alias() {
        assert_eq!(resolve_alias("chrome"), "Google Chrome");
        assert_eq!(resolve_alias("BROWSER"), "Google Chrome");
        assert_eq!(resolve_alias("calc"), "Calculator");
        assert_eq!(resolve_alias("music"), "Spotify");
        assert_eq!(resolve_alias("vscode"), "Visual Studio Code");
        assert_eq!(resolve_alias("CustomApp"), "CustomApp");
    }

    #[test]
    fn test_parse_intents() {
        assert_eq!(
            parse_intent("open chrome!"),
            Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "open-app".to_string(),
                arg: "Google Chrome".to_string(),
            })
        );
        assert_eq!(
            parse_intent("close the chatgpt app"),
            Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "close-app".to_string(),
                arg: "ChatGPT".to_string(),
            })
        );
        assert_eq!(
            parse_intent("close the github tab"),
            Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "close-tab".to_string(),
                arg: "github".to_string(),
            })
        );
        assert_eq!(
            parse_intent("pause music"),
            Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "media".to_string(),
                arg: "pause".to_string(),
            })
        );
        assert_eq!(
            parse_intent("active tab?"),
            Some(Intent {
                layer: "layer_2_chrome_applescript",
                cmd: "chrome-info".to_string(),
                arg: String::new(),
            })
        );
        assert_eq!(
            parse_intent("bounds of chrome"),
            Some(Intent {
                layer: "layer_3_dpi_bounds",
                cmd: "window-bounds".to_string(),
                arg: "Google Chrome".to_string(),
            })
        );
        assert_eq!(
            parse_intent("reveal ~/Downloads"),
            Some(Intent {
                layer: "layer_1_native_rust_fast_intent",
                cmd: "reveal-file".to_string(),
                arg: "~/Downloads".to_string(),
            })
        );
        assert_eq!(parse_intent("draw a system architecture diagram"), None);
    }

    #[test]
    fn test_escaping() {
        assert_eq!(json_escape("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
        assert_eq!(applescript_escape("a\"b\\c\nd"), "a\\\"b\\\\c d");
    }

    #[test]
    fn test_dry_run_intent_no_side_effects() {
        let res = execute_command("intent", "open chrome", true);
        assert_eq!(res.exit_code, 0);
        assert_eq!(res.cmd, "open-app");
        assert!(res.detail.contains("\"dry_run\":true"));
        assert!(res.detail.contains("Google Chrome"));
    }

    #[test]
    fn test_mcp_initialize_and_tools_list() {
        let init = handle_mcp_line(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#).unwrap();
        assert!(init.contains("\"protocolVersion\":\"2024-11-05\""));
        assert!(init.contains("\"name\":\"agy-turbo-core\""));

        let list = handle_mcp_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#).unwrap();
        assert!(list.contains("turbo_media"));
        assert!(list.contains("turbo_chrome_js"));
        assert!(list.contains("turbo_window_bounds"));
        // Verify valid JSON using our own parser.
        assert!(JsonParser::new(&list).parse_val().is_ok());

        // Dry-run tool call over MCP stdio JSON-RPC.
        let call = handle_mcp_line(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"turbo_intent","arguments":{"text":"pause music","dry_run":true}}}"#,
        )
        .unwrap();
        assert!(call.contains("\"isError\":false"));
        assert!(call.contains("media"));

        let batch = handle_mcp_line(
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"turbo_batch","arguments":{"dry_run":true,"commands":[{"cmd":"intent","arg":"open chrome"},{"cmd":"intent","arg":"pause music"}]}}}"#,
        )
        .unwrap();
        assert!(batch.contains("\"isError\":false"));
        assert!(batch.contains("Google Chrome"));
        assert!(batch.contains("pause"));
        assert!(JsonParser::new(&batch).parse_val().is_ok());
    }
}
