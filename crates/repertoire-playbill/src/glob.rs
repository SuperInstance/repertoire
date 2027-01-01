//! Path globs for the sandbox policy.
//!
//! The rules are the ones a shell already knows: `*` stays inside one path
//! segment, `?` is one character, and `**` spans segments. There is no
//! brace expansion and no character class, because a sandbox rule that the
//! reader has to guess at is a sandbox rule that will be wrong.

/// Does a path match a glob?
pub fn glob_match(pattern: &str, path: &str) -> bool {
    let pat: Vec<&str> = pattern.split('/').collect();
    let p: Vec<&str> = path.split('/').collect();
    match_segments(&pat, &p)
}

fn match_segments(pat: &[&str], path: &[&str]) -> bool {
    if pat.is_empty() {
        return path.is_empty();
    }
    if pat[0] == "**" {
        for skip in 0..=path.len() {
            if match_segments(&pat[1..], &path[skip..]) {
                return true;
            }
        }
        return false;
    }
    if path.is_empty() {
        return false;
    }
    if !segment_match(pat[0], path[0]) {
        return false;
    }
    match_segments(&pat[1..], &path[1..])
}

fn segment_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let mut pi = 0usize;
    let mut ti = 0usize;
    let mut star: Option<usize> = None;
    let mut back = 0usize;
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            pi += 1;
            back = ti;
        } else if let Some(s) = star {
            pi = s + 1;
            back += 1;
            ti = back;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// Can two rules cover the same path?
///
/// The test is witness-based: each rule is expanded into a small set of
/// paths it would cover, and the rules conflict when one rule's witness is
/// covered by the other. It is a sound test for the rules the fleet uses
/// (a literal path, a prefix with `**`, and a single-segment `*`) and a
/// best-effort test for anything else. The runtime sandbox is the
/// authority; this is the manifest-level warning.
pub fn rules_conflict(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    for witness in witnesses(a) {
        if glob_match(b, &witness) {
            return true;
        }
    }
    for witness in witnesses(b) {
        if glob_match(a, &witness) {
            return true;
        }
    }
    false
}

/// The paths a rule would cover, one per way of reading its wildcards.
fn witnesses(pattern: &str) -> Vec<String> {
    let mut current: Vec<String> = vec![String::new()];
    for segment in pattern.split('/') {
        let mut next: Vec<String> = Vec::new();
        for base in &current {
            if segment == "**" {
                next.push(base.clone());
                next.push(join(base, "x"));
                next.push(join(base, "x/y"));
            } else {
                for expansion in expand_segment(segment) {
                    next.push(join(base, &expansion));
                }
            }
        }
        current = next;
        if current.len() > 64 {
            current.truncate(64);
        }
    }
    current.retain(|p| !p.is_empty());
    current
}

fn expand_segment(segment: &str) -> Vec<String> {
    if !segment.contains('*') && !segment.contains('?') {
        return vec![segment.to_string()];
    }
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    for c in segment.chars() {
        match c {
            '*' => {
                out.push(std::mem::take(&mut current));
            }
            '?' => {
                out.push(std::mem::take(&mut current));
                out.push("x".to_string());
            }
            c => current.push(c),
        }
    }
    out.push(current);
    out.retain(|s| !s.is_empty());
    if out.is_empty() {
        out.push("x".to_string());
    }
    out
}

fn join(base: &str, segment: &str) -> String {
    if base.is_empty() {
        segment.to_string()
    } else {
        format!("{}/{}", base, segment)
    }
}
