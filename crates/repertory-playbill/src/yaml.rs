//! A small YAML subset: enough to read a role manifest, and no more.
//!
//! The subset is: block mappings, block sequences of scalars, flow mappings,
//! flow sequences, and scalars (plain or quoted). Tabs for indentation are
//! refused, duplicate keys are refused, and anything the subset does not
//! cover is refused rather than guessed at. A manifest that does not parse
//! is a manifest that cannot be trusted to dress a role.

use std::fmt;

/// A parsed YAML value.
#[derive(Debug, Clone, PartialEq)]
pub enum Yaml {
    /// A scalar, plain or quoted.
    Scalar(Scalar),
    /// A sequence.
    Seq(Vec<Yaml>),
    /// A mapping, in document order.
    Map(Vec<(String, Yaml)>),
}

/// A scalar, and whether the source had it in quotes.
#[derive(Debug, Clone, PartialEq)]
pub struct Scalar {
    /// The text, with the quotes removed.
    pub text: String,
    /// Whether the source was quoted. A quoted scalar is never a number.
    pub quoted: bool,
}

impl Scalar {
    /// A plain (unquoted) scalar.
    pub fn plain<S: Into<String>>(text: S) -> Scalar {
        Scalar {
            text: text.into(),
            quoted: false,
        }
    }
}

/// A YAML document that could not be read.
#[derive(Debug, Clone, PartialEq)]
pub struct YamlError {
    /// 1-based line of the problem, or 0 when the whole document failed.
    pub line: usize,
    /// What was wrong.
    pub message: String,
}

impl YamlError {
    fn new(line: usize, message: &str) -> YamlError {
        YamlError {
            line,
            message: message.to_string(),
        }
    }
}

impl fmt::Display for YamlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for YamlError {}

impl Yaml {
    /// The value of a key in a mapping.
    pub fn get(&self, key: &str) -> Option<&Yaml> {
        match self {
            Yaml::Map(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The entries of a mapping.
    pub fn as_map(&self) -> Option<&[(String, Yaml)]> {
        match self {
            Yaml::Map(entries) => Some(entries.as_slice()),
            _ => None,
        }
    }

    /// The items of a sequence.
    pub fn as_seq(&self) -> Option<&[Yaml]> {
        match self {
            Yaml::Seq(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    /// The scalar, if this is one.
    pub fn as_scalar(&self) -> Option<&Scalar> {
        match self {
            Yaml::Scalar(s) => Some(s),
            _ => None,
        }
    }

    /// The name of the value's kind, for error messages.
    pub fn type_name(&self) -> &'static str {
        match self {
            Yaml::Scalar(_) => "scalar",
            Yaml::Seq(_) => "sequence",
            Yaml::Map(_) => "mapping",
        }
    }
}

/// Read one YAML document out of the subset.
pub fn parse(text: &str) -> Result<Yaml, YamlError> {
    let lines = scan_lines(text)?;
    if lines.is_empty() {
        return Err(YamlError::new(0, "the document is empty"));
    }
    let mut index = 0usize;
    let indent = lines[0].indent;
    let value = parse_block(&lines, &mut index, indent)?;
    if index < lines.len() {
        return Err(YamlError::new(
            lines[index].number,
            "unexpected content after the document",
        ));
    }
    Ok(value)
}

struct Line {
    indent: usize,
    number: usize,
    content: String,
}

fn scan_lines(text: &str) -> Result<Vec<Line>, YamlError> {
    let mut out: Vec<Line> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let number = i + 1;
        let mut indent = 0usize;
        let mut content = String::new();
        let mut quote: Option<char> = None;
        for c in raw.chars() {
            if let Some(q) = quote {
                content.push(c);
                if c == q {
                    quote = None;
                }
                continue;
            }
            match c {
                ' ' => {
                    if content.is_empty() {
                        indent += 1;
                    } else {
                        content.push(c);
                    }
                }
                '\t' if content.is_empty() => {
                    return Err(YamlError::new(
                        number,
                        "indentation must use spaces, not tabs",
                    ))
                }
                '"' | '\'' => {
                    quote = Some(c);
                    content.push(c);
                }
                '#' if content.is_empty() || content.ends_with(' ') => break,
                c => content.push(c),
            }
        }
        let content = content.trim_end().to_string();
        if content.is_empty() {
            continue;
        }
        out.push(Line {
            indent,
            number,
            content,
        });
    }
    Ok(out)
}

fn is_seq_item(content: &str) -> bool {
    content == "-" || content.starts_with("- ")
}

fn parse_block(lines: &[Line], index: &mut usize, indent: usize) -> Result<Yaml, YamlError> {
    if is_seq_item(&lines[*index].content) {
        parse_seq(lines, index, indent)
    } else {
        parse_map(lines, index, indent)
    }
}

fn parse_map(lines: &[Line], index: &mut usize, indent: usize) -> Result<Yaml, YamlError> {
    let mut entries: Vec<(String, Yaml)> = Vec::new();
    while *index < lines.len() {
        let line = &lines[*index];
        if line.indent < indent {
            break;
        }
        if line.indent > indent {
            return Err(YamlError::new(
                line.number,
                "unexpected indentation: the line is deeper than the mapping it is in",
            ));
        }
        if is_seq_item(&line.content) {
            return Err(YamlError::new(
                line.number,
                "a sequence cannot sit where a mapping key was expected",
            ));
        }
        let (key, rest) = split_key(&line.content).ok_or_else(|| {
            YamlError::new(line.number, "a mapping entry needs a key and a colon")
        })?;
        if entries.iter().any(|(k, _)| *k == key) {
            return Err(YamlError::new(
                line.number,
                &format!("the key '{}' appears twice", key),
            ));
        }
        *index += 1;
        let value = if rest.is_empty() {
            if *index < lines.len() {
                let next = &lines[*index];
                if next.indent > indent {
                    parse_block(lines, index, next.indent)?
                } else if next.indent == indent && is_seq_item(&next.content) {
                    parse_seq(lines, index, indent)?
                } else {
                    return Err(YamlError::new(
                        line.number,
                        &format!("the key '{}' has no value", key),
                    ));
                }
            } else {
                return Err(YamlError::new(
                    line.number,
                    &format!("the key '{}' has no value", key),
                ));
            }
        } else {
            parse_inline(&rest, line.number)?
        };
        entries.push((key, value));
    }
    Ok(Yaml::Map(entries))
}

fn parse_seq(lines: &[Line], index: &mut usize, indent: usize) -> Result<Yaml, YamlError> {
    let mut items: Vec<Yaml> = Vec::new();
    while *index < lines.len() {
        let line = &lines[*index];
        if line.indent < indent {
            break;
        }
        if line.indent > indent {
            return Err(YamlError::new(
                line.number,
                "unexpected indentation: the line is deeper than the sequence it is in",
            ));
        }
        if !is_seq_item(&line.content) {
            break;
        }
        let rest = line.content[1..].trim().to_string();
        let number = line.number;
        *index += 1;
        if rest.is_empty() {
            if *index < lines.len() && lines[*index].indent > indent {
                items.push(parse_block(lines, index, lines[*index].indent)?);
            } else {
                return Err(YamlError::new(number, "the sequence item is empty"));
            }
        } else {
            items.push(parse_inline(&rest, number)?);
        }
    }
    Ok(Yaml::Seq(items))
}

/// Parse a value that sits on one line.
fn parse_inline(text: &str, line: usize) -> Result<Yaml, YamlError> {
    let trimmed = text.trim();
    if trimmed.starts_with('{') {
        return parse_flow_map(trimmed, line);
    }
    if trimmed.starts_with('[') {
        return parse_flow_seq(trimmed, line);
    }
    if trimmed.starts_with('"') || trimmed.starts_with('\'') {
        let unquoted = unquote(trimmed)
            .ok_or_else(|| YamlError::new(line, "the quoted scalar is not closed"))?;
        return Ok(Yaml::Scalar(Scalar {
            text: unquoted,
            quoted: true,
        }));
    }
    if trimmed.contains(": ") {
        return Err(YamlError::new(
            line,
            "a mapping cannot sit on one line without braces",
        ));
    }
    Ok(Yaml::Scalar(Scalar::plain(trimmed)))
}

fn parse_flow_map(text: &str, line: usize) -> Result<Yaml, YamlError> {
    let inner = text
        .strip_prefix('{')
        .and_then(|t| t.strip_suffix('}'))
        .ok_or_else(|| YamlError::new(line, "a flow mapping must be closed with '}'"))?;
    let mut entries: Vec<(String, Yaml)> = Vec::new();
    for part in split_top_level(inner) {
        if part.trim().is_empty() {
            continue;
        }
        let (key, rest) = split_key(part.trim())
            .ok_or_else(|| YamlError::new(line, "a flow mapping entry needs a key and a colon"))?;
        if entries.iter().any(|(k, _)| *k == key) {
            return Err(YamlError::new(
                line,
                &format!("the key '{}' appears twice", key),
            ));
        }
        entries.push((key, parse_inline(&rest, line)?));
    }
    Ok(Yaml::Map(entries))
}

fn parse_flow_seq(text: &str, line: usize) -> Result<Yaml, YamlError> {
    let inner = text
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .ok_or_else(|| YamlError::new(line, "a flow sequence must be closed with a bracket"))?;
    let mut items: Vec<Yaml> = Vec::new();
    for part in split_top_level(inner) {
        if part.trim().is_empty() {
            continue;
        }
        items.push(parse_inline(part.trim(), line)?);
    }
    Ok(Yaml::Seq(items))
}

/// Split a flow collection on its top-level commas.
fn split_top_level(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    let mut quote: Option<char> = None;
    for c in text.chars() {
        if let Some(q) = quote {
            current.push(c);
            if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => {
                quote = Some(c);
                current.push(c);
            }
            '{' | '[' => {
                depth += 1;
                current.push(c);
            }
            '}' | ']' => {
                depth = depth.saturating_sub(1);
                current.push(c);
            }
            ',' if depth == 0 => {
                out.push(std::mem::take(&mut current));
            }
            c => current.push(c),
        }
    }
    out.push(current);
    out
}

/// Split "key: value" at the first top-level colon followed by a space.
fn split_key(content: &str) -> Option<(String, String)> {
    let chars: Vec<char> = content.chars().collect();
    let mut depth = 0usize;
    let mut quote: Option<char> = None;
    for (i, &c) in chars.iter().enumerate() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '{' | '[' => depth += 1,
            '}' | ']' => depth = depth.saturating_sub(1),
            ':' if depth == 0 => {
                let next = chars.get(i + 1).copied();
                if next.is_none() || next == Some(' ') {
                    let key_text: String = chars[..i].iter().collect();
                    let key =
                        unquote(key_text.trim()).unwrap_or_else(|| key_text.trim().to_string());
                    let rest: String = chars[i + 1..].iter().collect();
                    return Some((key, rest.trim().to_string()));
                }
            }
            _ => {}
        }
    }
    None
}

/// Remove the quotes from a quoted scalar. `None` when it is not closed.
fn unquote(text: &str) -> Option<String> {
    let mut chars = text.chars();
    let quote = chars.next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let body: String = chars.collect();
    if !body.ends_with(quote) {
        return None;
    }
    let body = &body[..body.len() - quote.len_utf8()];
    if quote == '\'' {
        return Some(body.replace("''", "'"));
    }
    let mut out = String::new();
    let mut iter = body.chars();
    while let Some(c) = iter.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match iter.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    Some(out)
}
