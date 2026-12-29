use crate::model::{Extraction, KnownMatter, ProposalKind};

const MOM_ALIASES: [&str; 4] = ["妈妈", "老妈", "母亲", "妈"];
const DAD_ALIASES: [&str; 4] = ["爸爸", "老爸", "父亲", "爸"];
const SHIELDS: [&str; 6] = ["没浇水", "未浇水", "还没浇水", "明天浇水", "明早浇水", "下周浇水"];

fn detect_person(text: &str) -> Option<String> {
    if MOM_ALIASES.iter().any(|a| text.contains(a)) {
        return Some("妈妈".to_string());
    }
    if DAD_ALIASES.iter().any(|a| text.contains(a)) {
        return Some("爸爸".to_string());
    }
    if text.contains('我') {
        return Some("我".to_string());
    }
    None
}

fn detect_meal_context(text: &str) -> Option<String> {
    let pairs = [
        ("早饭后", "早餐后"), ("早餐后", "早餐后"),
        ("午饭后", "午餐后"), ("午餐后", "午餐后"), ("中饭后", "午餐后"),
        ("晚饭后", "晚餐后"), ("晚餐后", "晚餐后"),
        ("早饭前", "早餐前"), ("早餐前", "早餐前"),
        ("午饭前", "午餐前"), ("午餐前", "午餐前"),
        ("晚饭前", "晚餐前"), ("晚餐前", "晚餐前"),
        ("空腹", "空腹"), ("睡前", "睡前"),
        ("饭后", "餐后未注明"), ("餐后", "餐后未注明"),
        ("饭前", "餐前未注明"), ("餐前", "餐前未注明"),
    ];
    for (k, v) in pairs {
        if text.contains(k) { return Some(v.to_string()); }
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

pub fn extract(text: &str, known: &[KnownMatter]) -> Vec<Extraction> {
    let mut out = Vec::new();
    let person = detect_person(text);
    let nums = numbers_in(text);

    if text.contains("血糖") {
        let (kind, p) = classify("glucose", &person, known);
        out.push(Extraction {
            matter_type: "glucose".into(),
            person: p,
            value: nums.first().copied(),
            unit: Some("mmol/L".into()),
            context: detect_meal_context(text),
            object: None,
            kind,
            confidence: 95,
        });
    }

    if text.contains("血压") {
        let (kind, p) = classify("blood_pressure", &person, known);
        out.push(Extraction {
            matter_type: "blood_pressure".into(),
            person: p,
            value: nums.first().copied(),
            unit: Some("mmHg".into()),
            context: None,
            object: None,
            kind,
            confidence: 95,
        });
    }

    if text.contains("加油") {
        let value = nums.first().copied();
        let unit = if text.contains('升') {
            Some("升".to_string())
        } else if text.contains('元') || text.contains('块') {
            Some("元".to_string())
        } else {
            match value {
                Some(v) if v > 80.0 => Some("元".to_string()),
                _ => None,
            }
        };
        out.push(Extraction {
            matter_type: "fuel".into(),
            person: Some("我".into()),
            value,
            unit,
            context: None,
            object: None,
            kind: ProposalKind::SilentRecord,
            confidence: 90,
        });
    }

    if text.contains("浇水") && !SHIELDS.iter().any(|s| text.contains(s)) {
        let object = text.split("浇水").next().unwrap_or("")
            .trim()
            .trim_start_matches("今天")
            .trim_start_matches('给')
            .to_string();
        out.push(Extraction {
            matter_type: "watering".into(),
            person: Some("我".into()),
            value: None,
            unit: None,
            context: None,
            object: if object.is_empty() { None } else { Some(object) },
            kind: ProposalKind::SilentRecord,
            confidence: 90,
        });
    }

    out
}
