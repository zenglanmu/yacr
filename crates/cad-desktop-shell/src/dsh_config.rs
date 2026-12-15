//! Read-only discovery of the local dsh deployment's active model route.
//!
//! The AI agent sidebar must default to whatever this machine's dsh actually
//! uses (currently the `llmproxy` route in `~/.dsh/patches/models.yml`) without
//! compiling a provider, endpoint, model id or key into the application. This
//! module is the one native shell capability that reads those local files and
//! reports them as plain JSON for the settings form.
//!
//! It is a **shell capability**, not a CAD wire command: it never touches the
//! document, is absent from the shared registry/`COMMAND_NAMES`, and refuses on
//! carriers without a native shell. The reader is deliberately narrow: it
//! understands the `llm-pi-ai` and `agent-default-model` entries in dsh's
//! `models.yml` subset (scalars, `models`/`headers` sequences/maps, inline
//! `input` lists) and fails loudly on YAML it does not support instead of
//! guessing. The resolved API key is returned only in the explicit `apiKey`
//! field for the local renderer to use; it is never logged and never appears in
//! a refusal or diagnostic string.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use tauri::ipc::Invoke;

/// The shell command name. Kept in sync with the frontend constant.
pub const CAD_AI_AGENT_DSH_CONFIG_COMMAND: &str = "cad_ai_agent_dsh_config";

const MODELS_RELATIVE: &str = "patches/models.yml";
const ENV_FILE: &str = ".env";

/// One model entry from the dsh route.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DshModel {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<Vec<String>>,
}

/// One provider route from the dsh configuration.
#[derive(Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DshProvider {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<String>,
    #[serde(rename = "baseURL", skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_env: Option<String>,
    /// Resolved locally; never logged. `None` means the key was not found.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    pub api_key_present: bool,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, String>,
    pub models: Vec<DshModel>,
}

/// The active route dsh would use by default.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DshDefaultModel {
    pub provider: String,
    pub model: String,
}

/// Full answer of `cad_ai_agent_dsh_config`.
#[derive(Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DshConfigAnswer {
    pub source: String,
    pub config_path: String,
    pub env_path: String,
    pub default_model: Option<DshDefaultModel>,
    pub providers: Vec<DshProvider>,
    pub diagnostics: Vec<String>,
}

/// Whether `name` is the dsh-config shell command.
pub fn is_dsh_config_command(name: &str) -> bool {
    name == CAD_AI_AGENT_DSH_CONFIG_COMMAND
}

/// One parsed YAML line with its indentation and source line number.
struct YamlLine {
    indent: usize,
    text: String,
    line_no: usize,
}

fn parse_error(line_no: usize, detail: &str) -> String {
    format!("dsh.parse_error: line {line_no}: {detail}")
}

/// Remove a `#` comment outside single/double quotes.
fn strip_comment(raw: &str) -> &str {
    let mut quote: Option<char> = None;
    let bytes = raw.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let ch = bytes[index] as char;
        match quote {
            Some(active) => {
                if ch == '\\' && active == '"' {
                    index += 2;
                    continue;
                }
                if ch == active {
                    quote = None;
                }
            }
            None => {
                if ch == '\'' || ch == '"' {
                    quote = Some(ch);
                } else if ch == '#' {
                    return &raw[..index];
                }
            }
        }
        index += 1;
    }
    raw
}

/// Strip one layer of matching quotes from a plain YAML scalar.
fn scalar(raw: &str) -> Result<String, String> {
    let value = raw.trim();
    if value.is_empty() {
        return Ok(String::new());
    }
    if value.starts_with('!')
        || value.starts_with('|')
        || value.starts_with('>')
        || value.starts_with('&')
        || value.starts_with('*')
        || value.starts_with('{')
    {
        return Err("unsupported YAML construct".to_string());
    }
    let first = value.chars().next().unwrap_or(' ');
    let last = value.chars().last().unwrap_or(' ');
    if (first == '"' && last == '"') || (first == '\'' && last == '\'') {
        if value.len() < 2 {
            return Err("unterminated quoted scalar".to_string());
        }
        let inner = &value[1..value.len() - 1];
        if first == '"' {
            return Ok(inner.replace("\\\"", "\"").replace("\\\\", "\\"));
        }
        return Ok(inner.replace("''", "'"));
    }
    Ok(value.to_string())
}

/// Split `key: value` into its scalar parts. A missing value is `None`.
fn split_key_value(text: &str) -> Option<(&str, Option<&str>)> {
    let colon = text.find(':')?;
    let key = text[..colon].trim();
    if key.is_empty() {
        return None;
    }
    let rest = text[colon + 1..].trim();
    Some((key, if rest.is_empty() { None } else { Some(rest) }))
}

fn preprocess(source: &str) -> Result<Vec<YamlLine>, String> {
    let mut lines = Vec::new();
    for (number, raw) in source.lines().enumerate() {
        let line_no = number + 1;
        let without_comment = strip_comment(raw);
        let trimmed_end = without_comment.trim_end();
        if trimmed_end.trim().is_empty() {
            continue;
        }
        if trimmed_end.contains('\t') {
            return Err(parse_error(
                line_no,
                "tabs are not supported in indentation",
            ));
        }
        let indent = trimmed_end.chars().take_while(|ch| *ch == ' ').count();
        let text = trimmed_end.trim_start_matches(' ').to_string();
        if text == "---" || text == "..." {
            continue;
        }
        lines.push(YamlLine {
            indent,
            text,
            line_no,
        });
    }
    Ok(lines)
}

fn parse_u64(value: &str, line_no: usize, field: &str) -> Result<u64, String> {
    let cleaned = scalar(value).map_err(|detail| parse_error(line_no, &detail))?;
    cleaned
        .parse::<u64>()
        .map_err(|_| parse_error(line_no, &format!("{field} must be an unsigned integer")))
}

fn parse_inline_list(value: &str, line_no: usize) -> Result<Vec<String>, String> {
    let trimmed = value.trim();
    if !(trimmed.starts_with('[') && trimmed.ends_with(']')) {
        return Err(parse_error(line_no, "expected an inline [..] list"));
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    let mut items = Vec::new();
    for part in inner.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let item = scalar(part).map_err(|detail| parse_error(line_no, &detail))?;
        if !item.is_empty() {
            items.push(item);
        }
    }
    Ok(items)
}

fn parse_model_item(
    item: &BTreeMap<String, String>,
    line_no: usize,
) -> Result<Option<DshModel>, String> {
    let Some(id) = item.get("id").filter(|value| !value.is_empty()).cloned() else {
        return Ok(None);
    };
    let context_window = item
        .get("contextWindow")
        .map(|raw| parse_u64(raw, line_no, "contextWindow"))
        .transpose()?;
    let max_tokens = item
        .get("maxTokens")
        .map(|raw| parse_u64(raw, line_no, "maxTokens"))
        .transpose()?;
    let input = item.get("input").map(|raw| {
        raw.split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    });
    Ok(Some(DshModel {
        id,
        name: item.get("name").cloned(),
        context_window,
        max_tokens,
        input,
    }))
}

/// Parse the `models:` list under one provider (model items may carry a
/// nested `input:` block list, hence the dedicated scanner).
fn parse_provider_models(
    lines: &[YamlLine],
    start: usize,
    parent_indent: usize,
) -> Result<(Vec<DshModel>, usize), String> {
    let mut models = Vec::new();
    let mut index = start;
    let mut item_indent: Option<usize> = None;
    let mut current: Option<(usize, BTreeMap<String, String>)> = None;
    fn flush(
        current: &mut Option<(usize, BTreeMap<String, String>)>,
        models: &mut Vec<DshModel>,
    ) -> Result<(), String> {
        if let Some((line_no, map)) = current.take() {
            if let Some(model) = parse_model_item(&map, line_no)? {
                models.push(model);
            }
        }
        Ok(())
    }
    while index < lines.len() {
        let line = &lines[index];
        if line.indent <= parent_indent {
            break;
        }
        if let Some(rest) = line.text.strip_prefix("- ") {
            let indent = line.indent;
            if item_indent.is_none() {
                item_indent = Some(indent);
            }
            if indent != item_indent.unwrap_or(indent) {
                return Err(parse_error(
                    line.line_no,
                    "inconsistent model-list indentation",
                ));
            }
            flush(&mut current, &mut models)?;
            let mut map = BTreeMap::new();
            if let Some((key, value)) = split_key_value(rest) {
                map.insert(
                    key.to_string(),
                    scalar(value.unwrap_or(""))
                        .map_err(|detail| parse_error(line.line_no, &detail))?,
                );
            }
            current = Some((line.line_no, map));
            index += 1;
            continue;
        }
        let Some((_, map)) = current.as_mut() else {
            return Err(parse_error(
                line.line_no,
                "unexpected content in models list",
            ));
        };
        let Some((key, value)) = split_key_value(&line.text) else {
            return Err(parse_error(line.line_no, "expected key: value"));
        };
        if key == "input" && value.is_none() {
            let next = emulate_input_block(lines, index + 1, line.indent, map)?;
            index = next;
            continue;
        }
        if let Some(raw) = value {
            if key == "input" {
                let list = parse_inline_list(raw, line.line_no)?;
                map.insert(key.to_string(), list.join(","));
            } else {
                map.insert(
                    key.to_string(),
                    scalar(raw).map_err(|detail| parse_error(line.line_no, &detail))?,
                );
            }
        }
        index += 1;
    }
    flush(&mut current, &mut models)?;
    Ok((models, index))
}

fn emulate_input_block(
    lines: &[YamlLine],
    start: usize,
    parent_indent: usize,
    target: &mut BTreeMap<String, String>,
) -> Result<usize, String> {
    let mut index = start;
    let mut values = Vec::new();
    while index < lines.len() {
        let line = &lines[index];
        if line.indent <= parent_indent {
            break;
        }
        let Some(rest) = line.text.strip_prefix("- ") else {
            return Err(parse_error(
                line.line_no,
                "expected a list item under input",
            ));
        };
        values.push(scalar(rest).map_err(|detail| parse_error(line.line_no, &detail))?);
        index += 1;
    }
    target.insert("input".to_string(), values.join(","));
    Ok(index)
}

fn parse_header_field(
    value: &str,
    line_no: usize,
    headers: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    let Some((key, raw)) = split_key_value(value) else {
        return Err(parse_error(line_no, "expected header key: value"));
    };
    headers.insert(
        key.to_string(),
        scalar(raw.unwrap_or("")).map_err(|detail| parse_error(line_no, &detail))?,
    );
    Ok(())
}

/// Parse the constrained `models.yml` subset for the two entries we need.
fn parse_models_yml(source: &str) -> Result<(Vec<DshProvider>, Option<DshDefaultModel>), String> {
    let lines = preprocess(source)?;
    let mut providers = Vec::new();
    let mut default_model = None;
    let mut index = 0;
    while index < lines.len() {
        let line = &lines[index];
        if line.indent != 0 || !line.text.starts_with("- ") {
            index += 1;
            continue;
        }
        let Some((item_key, item_value)) = split_key_value(&line.text[2..]) else {
            return Err(parse_error(
                line.line_no,
                "top-level item must start with - id: ...",
            ));
        };
        if item_key != "id" {
            return Err(parse_error(line.line_no, "unsupported top-level item"));
        }
        let item_id = scalar(item_value.unwrap_or(""))
            .map_err(|detail| parse_error(line.line_no, &detail))?;
        let block_start = index + 1;
        let mut block_end = block_start;
        while block_end < lines.len() {
            if lines[block_end].indent == 0 {
                break;
            }
            block_end += 1;
        }
        let block = &lines[block_start..block_end];
        match item_id.as_str() {
            "llm-pi-ai" => {
                providers.extend(parse_llm_pi_ai_block(block)?);
            }
            "agent-default-model" => {
                default_model = parse_default_model_block(block)?;
            }
            _ => {}
        }
        index = block_end;
    }
    Ok((providers, default_model))
}

fn parse_llm_pi_ai_block(block: &[YamlLine]) -> Result<Vec<DshProvider>, String> {
    let Some(providers_pos) = block
        .iter()
        .position(|line| line.text.trim() == "providers:")
    else {
        return Ok(Vec::new());
    };
    let providers_indent = block[providers_pos].indent;
    let mut child_indent: Option<usize> = None;
    let mut index = providers_pos + 1;
    let mut providers = Vec::new();
    while index < block.len() {
        let line = &block[index];
        if line.indent <= providers_indent {
            break;
        }
        if line.text.trim().is_empty() {
            index += 1;
            continue;
        }
        if child_indent.is_none() {
            child_indent = Some(line.indent);
        }
        if line.indent != child_indent.unwrap_or(line.indent) || !line.text.ends_with(':') {
            return Err(parse_error(
                line.line_no,
                "expected a provider name ending with ':'",
            ));
        }
        let provider_id = scalar(line.text.trim_end_matches(':'))
            .map_err(|detail| parse_error(line.line_no, &detail))?;
        if provider_id.is_empty() {
            return Err(parse_error(line.line_no, "empty provider name"));
        }
        let block_start = index + 1;
        let mut block_end = block_start;
        while block_end < block.len() && block[block_end].indent > line.indent {
            block_end += 1;
        }
        let mut provider = DshProvider {
            id: provider_id,
            display_name: None,
            api: None,
            base_url: None,
            api_key_env: None,
            api_key: None,
            api_key_present: false,
            headers: BTreeMap::new(),
            models: Vec::new(),
        };
        parse_provider_fields(&block[block_start..block_end], line.indent, &mut provider)?;
        providers.push(provider);
        index = block_end;
    }
    Ok(providers)
}

fn parse_provider_fields(
    lines: &[YamlLine],
    provider_indent: usize,
    provider: &mut DshProvider,
) -> Result<(), String> {
    let mut index = 0;
    while index < lines.len() {
        let line = &lines[index];
        if line.indent <= provider_indent {
            index += 1;
            continue;
        }
        let Some((key, value)) = split_key_value(&line.text) else {
            index += 1;
            continue;
        };
        match key {
            "displayName" => {
                provider.display_name =
                    Some(scalar(value.unwrap_or("")).map_err(|d| parse_error(line.line_no, &d))?);
            }
            "api" => {
                provider.api =
                    Some(scalar(value.unwrap_or("")).map_err(|d| parse_error(line.line_no, &d))?);
            }
            "baseURL" => {
                provider.base_url =
                    Some(scalar(value.unwrap_or("")).map_err(|d| parse_error(line.line_no, &d))?);
            }
            "apiKeyEnv" => {
                provider.api_key_env =
                    Some(scalar(value.unwrap_or("")).map_err(|d| parse_error(line.line_no, &d))?);
            }
            "headers" => {
                let start = index + 1;
                let mut end = start;
                while end < lines.len() && lines[end].indent > line.indent {
                    parse_header_field(
                        &lines[end].text,
                        lines[end].line_no,
                        &mut provider.headers,
                    )?;
                    end += 1;
                }
                index = end;
                continue;
            }
            "models" => {
                let (models, next) = parse_provider_models(lines, index + 1, line.indent)?;
                provider.models = models;
                index = next;
                continue;
            }
            _ => {}
        }
        index += 1;
    }
    Ok(())
}

fn parse_default_model_block(block: &[YamlLine]) -> Result<Option<DshDefaultModel>, String> {
    let mut provider = None;
    let mut model = None;
    for line in block {
        let Some((key, value)) = split_key_value(&line.text) else {
            continue;
        };
        match key {
            "provider" => {
                provider =
                    Some(scalar(value.unwrap_or("")).map_err(|d| parse_error(line.line_no, &d))?);
            }
            "model" => {
                model =
                    Some(scalar(value.unwrap_or("")).map_err(|d| parse_error(line.line_no, &d))?);
            }
            _ => {}
        }
    }
    match (provider, model) {
        (Some(provider), Some(model)) if !provider.is_empty() && !model.is_empty() => {
            Ok(Some(DshDefaultModel { provider, model }))
        }
        _ => Err("dsh.active_route_missing: agent-default-model has no provider/model".to_string()),
    }
}

/// Parse a dotenv file (the subset dsh's `~/.dsh/.env` uses).
fn parse_dotenv(source: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for raw in source.lines() {
        let mut line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("export ") {
            line = rest.trim_start();
        }
        let Some(equals) = line.find('=') else {
            continue;
        };
        let key = line[..equals].trim();
        if key.is_empty() {
            continue;
        }
        let mut value = line[equals + 1..].trim().to_string();
        if value.len() >= 2
            && ((value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\'')))
        {
            value = value[1..value.len() - 1].to_string();
        }
        map.insert(key.to_string(), value);
    }
    map
}

fn resolve_home(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if let Some(explicit) = env("DSH_HOME").filter(|value| !value.trim().is_empty()) {
        return Some(PathBuf::from(explicit));
    }
    env("HOME")
        .or_else(|| env("USERPROFILE"))
        .filter(|value| !value.trim().is_empty())
        .map(|home| PathBuf::from(home).join(".dsh"))
}

fn resolve_api_key(
    provider: &mut DshProvider,
    dotenv: &BTreeMap<String, String>,
    env: &dyn Fn(&str) -> Option<String>,
    diagnostics: &mut Vec<String>,
) {
    let Some(name) = provider.api_key_env.clone() else {
        return;
    };
    let from_env = env(&name).filter(|value| !value.is_empty());
    let from_dotenv = dotenv.get(&name).filter(|value| !value.is_empty()).cloned();
    if let Some(key) = from_env.or(from_dotenv) {
        provider.api_key = Some(key);
        provider.api_key_present = true;
    } else {
        provider.api_key_present = false;
        diagnostics.push(format!("dsh.api_key_missing: {name}"));
    }
}

/// Pure loader over an explicit dsh home and environment lookup.
fn load_from_home(
    dsh_home: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<DshConfigAnswer, String> {
    let config_path = dsh_home.join(MODELS_RELATIVE);
    let env_path = dsh_home.join(ENV_FILE);
    let source = std::fs::read_to_string(&config_path)
        .map_err(|error| format!("dsh.models_missing: {}: {error}", config_path.display()))?;
    let (mut providers, default_model) = parse_models_yml(&source)?;
    if providers.is_empty() {
        return Err(format!(
            "dsh.parse_error: {}: no llm-pi-ai providers",
            config_path.display()
        ));
    }
    let default_model = default_model.ok_or_else(|| {
        "dsh.active_route_missing: agent-default-model has no provider/model".to_string()
    })?;
    let active_provider = providers
        .iter_mut()
        .find(|provider| provider.id == default_model.provider)
        .ok_or_else(|| {
            format!(
                "dsh.active_model_unknown: {}/{}",
                default_model.provider, default_model.model
            )
        })?;
    if !active_provider
        .models
        .iter()
        .any(|model| model.id == default_model.model)
    {
        return Err(format!(
            "dsh.active_model_unknown: {}/{}",
            default_model.provider, default_model.model
        ));
    }
    let dotenv = std::fs::read_to_string(&env_path)
        .map(|text| parse_dotenv(&text))
        .unwrap_or_default();
    let mut diagnostics = Vec::new();
    for provider in &mut providers {
        resolve_api_key(provider, &dotenv, env, &mut diagnostics);
    }
    Ok(DshConfigAnswer {
        source: config_path.display().to_string(),
        config_path: config_path.display().to_string(),
        env_path: env_path.display().to_string(),
        default_model: Some(default_model),
        providers,
        diagnostics,
    })
}

/// Read the local dsh active route from the real environment and filesystem.
pub fn load_active_dsh_config() -> Result<DshConfigAnswer, String> {
    let home = resolve_home(&|name| std::env::var(name).ok()).ok_or_else(|| {
        "dsh.home_unavailable: neither DSH_HOME nor HOME/USERPROFILE is set".to_string()
    })?;
    load_from_home(&home, &|name| std::env::var(name).ok())
}

/// `cad_ai_agent_dsh_config`: local dsh route discovery for the agent sidebar.
#[tauri::command]
pub fn cad_ai_agent_dsh_config() -> Result<DshConfigAnswer, String> {
    load_active_dsh_config()
}

/// The discovery command as one typed handler, composed by
/// [`crate::vendor::register_commands_with_vendor`].
pub fn register_dsh_config_commands<R: tauri::Runtime>(
) -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![cad_ai_agent_dsh_config]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

    const SAMPLE: &str = r#"
# shared routes
- id: llm-pi-ai
  config:
    providers:
      llmproxy:
        displayName: LLM Proxy
        api: openai-completions
        baseURL: https://proxy.example/v1
        apiKeyEnv: PROXY_KEY
        models:
          - id: model-a
            name: Model A
            contextWindow: 1048576
            maxTokens: 131072
            input: [text, image]
          - id: model-b
            name: Model B
            contextWindow: 64000
            maxTokens: 4096
            input: [text]
      fallback:
        displayName: Fallback
        api: openai-completions
        baseURL: https://fallback.example/v1
        apiKeyEnv: FALLBACK_KEY
        headers:
          x-session: abc
        models:
          - id: model-c
            name: Model C
- id: agent-default-model
  config:
    provider: llmproxy
    model: model-a
"#;

    fn expect_err<T>(result: Result<T, String>) -> String {
        match result {
            Err(error) => error,
            Ok(_) => panic!("expected an error"),
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "yacr-dsh-config-{}-{}-{name}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("patches")).expect("scratch dir");
        dir
    }

    #[test]
    fn parses_the_active_provider_and_model() {
        let (providers, active) = parse_models_yml(SAMPLE).expect("parses");
        assert_eq!(providers.len(), 2);
        assert_eq!(providers[0].id, "llmproxy");
        assert_eq!(
            providers[0].base_url.as_deref(),
            Some("https://proxy.example/v1")
        );
        assert_eq!(providers[0].api_key_env.as_deref(), Some("PROXY_KEY"));
        assert_eq!(providers[0].models.len(), 2);
        assert_eq!(providers[0].models[0].id, "model-a");
        assert_eq!(providers[0].models[0].context_window, Some(1048576));
        assert_eq!(
            providers[0].models[0].input.as_deref(),
            Some(&["text".to_string(), "image".to_string()][..])
        );
        assert_eq!(
            providers[1].headers.get("x-session").map(String::as_str),
            Some("abc")
        );
        assert_eq!(
            active,
            Some(DshDefaultModel {
                provider: "llmproxy".to_string(),
                model: "model-a".to_string(),
            })
        );
    }

    #[test]
    fn env_key_wins_over_dotenv_and_a_missing_key_is_a_diagnostic_only() {
        let dir = scratch("keys");
        std::fs::write(dir.join("patches/models.yml"), SAMPLE).unwrap();
        std::fs::write(
            dir.join(".env"),
            "PROXY_KEY=from-dotenv\nFALLBACK_KEY=fallback-secret\n",
        )
        .unwrap();
        let answer = load_from_home(&dir, &|name| {
            (name == "PROXY_KEY").then(|| "from-env".to_string())
        })
        .expect("loads");
        assert_eq!(answer.providers[0].api_key.as_deref(), Some("from-env"));
        assert_eq!(
            answer.providers[1].api_key.as_deref(),
            Some("fallback-secret")
        );
        assert!(answer.diagnostics.is_empty());
        let answer = load_from_home(&dir, &|_| None).expect("loads");
        assert_eq!(answer.providers[0].api_key.as_deref(), Some("from-dotenv"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_key_reports_the_env_name_without_any_value() {
        let dir = scratch("missing-key");
        std::fs::write(dir.join("patches/models.yml"), SAMPLE).unwrap();
        let answer = load_from_home(&dir, &|_| None).expect("loads");
        assert!(!answer.providers[0].api_key_present);
        assert!(answer.providers[0].api_key.is_none());
        assert!(answer
            .diagnostics
            .iter()
            .any(|line| line.contains("PROXY_KEY")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_models_file_and_unknown_active_model_are_named_refusals() {
        let dir = scratch("missing-file");
        let error = expect_err(load_from_home(&dir, &|_| None));
        assert!(error.starts_with("dsh.models_missing:"), "{error}");
        let _ = std::fs::remove_dir_all(&dir);

        let dir = scratch("unknown-model");
        std::fs::write(
            dir.join("patches/models.yml"),
            SAMPLE.replace("model: model-a", "model: nope"),
        )
        .unwrap();
        let error = expect_err(load_from_home(&dir, &|_| None));
        assert_eq!(error, "dsh.active_model_unknown: llmproxy/nope");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unsupported_yaml_is_an_explicit_parse_error() {
        let broken = sample_with("baseURL", "!!js process.env.BASE");
        let error = expect_err(parse_models_yml(&broken));
        assert!(error.starts_with("dsh.parse_error: line "), "{error}");
        let tabs = SAMPLE.replace("        displayName: LLM Proxy", "\tdisplayName: LLM Proxy");
        let error = expect_err(parse_models_yml(&tabs));
        assert!(error.contains("tabs are not supported"), "{error}");
    }

    #[test]
    fn dotenv_parser_keeps_equals_and_quotes() {
        let map = parse_dotenv("# comment\nexport A=\"x=y\"\nB='two words'\ninvalid\n");
        assert_eq!(map.get("A").map(String::as_str), Some("x=y"));
        assert_eq!(map.get("B").map(String::as_str), Some("two words"));
        assert!(!map.contains_key("invalid"));
    }

    fn sample_with(field: &str, value: &str) -> String {
        SAMPLE
            .lines()
            .map(|line| {
                if line.trim_start().starts_with(&format!("{field}:"))
                    && line.starts_with("        ")
                {
                    format!("        {field}: {value}")
                } else {
                    line.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn only_the_one_command_name_is_owned() {
        assert!(is_dsh_config_command(CAD_AI_AGENT_DSH_CONFIG_COMMAND));
        for name in [
            "cad_open_release_page",
            "cad_plugin_status",
            "cad_command",
            "",
        ] {
            assert!(!is_dsh_config_command(name), "{name}");
        }
    }
}
