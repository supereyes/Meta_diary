use crate::model::{Extraction, KnownMatter, ProposalKind};
use crate::rules::RulePack;

fn detect_person(text: &str, pack: &RulePack) -> Option<String> {
    // Longest alias first, so a specific name wins over a one-char alias.
    let mut candidates: Vec<(&str, &str)> = Vec::new();
    for (canonical, aliases) in &pack.person_aliases {
        candidates.push((canonical.as_str(), canonical.as_str()));
        for alias in aliases {
            candidates.push((alias.as_str(), canonical.as_str()));
        }
    }
    candidates.sort_by_key(|(alias, _)| std::cmp::Reverse(alias.chars().count()));
    for (alias, canonical) in candidates {
        if text.contains(alias) {
            return Some(canonical.to_string());
        }
    }
    if text.contains('我') {
        return Some("我".to_string());
    }
    None
}

fn detect_meal_context(text: &str, pack: &RulePack) -> Option<String> {
    for (phrase, normalized) in &pack.meal_contexts {
        if text.contains(phrase.as_str()) {
            return Some(normalized.clone());
        }
    }
    None
}

fn numbers_in(text: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            cur.push(ch);
        } else if !cur.is_empty() {
            if let Ok(n) = cur.parse::<f64>() { out.push(n); }
            cur.clear();
        }
    }
    if !cur.is_empty() {
        if let Ok(n) = cur.parse::<f64>() { out.push(n); }
    }
    out
}

/// Numbers after the keyword, so "餐后2小时血糖6.3" yields 6.3, not 2.
fn numbers_after(text: &str, keyword: &str) -> Vec<f64> {
    match text.find(keyword) {
        Some(idx) => numbers_in(&text[idx + keyword.len()..]),
        None => Vec::new(),
    }
}

fn classify(matter_type: &str, person: &Option<String>, known: &[KnownMatter]) -> (ProposalKind, Option<String>) {
    let same_type: Vec<&KnownMatter> = known.iter().filter(|m| m.matter_type == matter_type).collect();
    match person {
        Some(p) => {
            if same_type.iter().any(|m| &m.person == p) {
                (ProposalKind::SilentRecord, Some(p.clone()))
            } else {
                (ProposalKind::NewMatter, Some(p.clone()))
            }
        }
        None => {
            if same_type.len() == 1 {
                (ProposalKind::SilentRecord, Some(same_type[0].person.clone()))
            } else if same_type.len() > 1 {
                (ProposalKind::AmbiguousPerson, None)
            } else {
                (ProposalKind::NewMatter, Some("我".to_string()))
            }
        }
    }
}

fn base(matter_type: &str, kind: ProposalKind, person: Option<String>) -> Extraction {
    Extraction {
        matter_type: matter_type.to_string(),
        person,
        value: None,
        value2: None,
        unit: None,
        context: None,
        object: None,
        kind,
        confidence: 90,
    }
}

pub fn extract(text: &str, known: &[KnownMatter]) -> Vec<Extraction> {
    extract_with_rules(text, known, RulePack::builtin())
}

pub fn extract_with_rules(text: &str, known: &[KnownMatter], pack: &RulePack) -> Vec<Extraction> {
    let mut out = Vec::new();
    let person = detect_person(text, pack);
    let all_nums = numbers_in(text);
    let me = Some("我".to_string());

    for domain in &pack.domains {
        if domain.shields.iter().any(|s| text.contains(s.as_str())) {
            continue;
        }
        let keyword = match domain.keywords.iter().find(|k| text.contains(k.as_str())) {
            Some(k) => k.as_str(),
            None => continue,
        };
        let after = numbers_after(text, keyword);
        let nums: &[f64] = if after.is_empty() { &all_nums } else { &after };
        let matter_type = domain.matter_type.as_str();

        let mut e = match matter_type {
            "glucose" => {
                let (kind, p) = classify(matter_type, &person, known);
                let mut e = base(matter_type, kind, p);
                e.value = nums.first().copied();
                e.unit = domain.unit.clone();
                e.context = detect_meal_context(text, pack);
                e.confidence = 95;
                e
            }
            "blood_pressure" => {
                let (kind, p) = classify(matter_type, &person, known);
                let mut e = base(matter_type, kind, p);
                e.value = nums.first().copied();
                e.value2 = nums.get(1).copied();
                e.unit = domain.unit.clone();
                e.confidence = 95;
                e
            }
            "fuel" => {
                let (kind, p) = classify(matter_type, &me, known);
                let mut e = base(matter_type, kind, p);
                e.value = nums.first().copied();
                e.unit = if text.contains('升') {
                    Some("升".to_string())
                } else if text.contains('元') || text.contains('块') {
                    Some("元".to_string())
                } else {
                    match e.value {
                        Some(v) if v > 80.0 => Some("元".to_string()),
                        _ => None,
                    }
                };
                e
            }
            "watering" => {
                let (kind, p) = classify(matter_type, &me, known);
                let mut e = base(matter_type, kind, p);
                let before = text.split(keyword).next().unwrap_or("");
                let mut object = before.trim().trim_matches(|c| c == '，' || c == '。' || c == ',').to_string();
                for prefix in ["今天", "今早", "今晚", "给", "把"] {
                    object = object.trim_start_matches(prefix).trim().to_string();
                }
                e.object = if object.is_empty() { None } else { Some(object) };
                e
            }
            // Generic numeric health matters: weight, temperature, future domains.
            _ => {
                let (kind, p) = classify(matter_type, &person, known);
                let mut e = base(matter_type, kind, p);
                e.value = nums.first().copied();
                e.unit = if matter_type == "weight" && text.contains('斤') {
                    Some("斤".to_string())
                } else {
                    domain.unit.clone()
                };
                e
            }
        };
        e.matter_type = matter_type.to_string();
        out.push(e);
    }

    out
}
