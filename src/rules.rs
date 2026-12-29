use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
pub struct DomainRule {
    #[serde(rename = "type")]
    pub matter_type: String,
    pub keywords: Vec<String>,
    #[serde(default)]
    pub fields: Vec<String>,
    #[serde(default)]
    pub unit: Option<String>,
    /// Phrases that cancel this domain, e.g. negation or future intent.
    #[serde(default)]
    pub shields: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RulePack {
    pub version: u32,
    #[serde(default)]
    pub note: String,
    pub domains: Vec<DomainRule>,
    /// Canonical person name -> aliases. The canonical name itself also matches.
    #[serde(default)]
    pub person_aliases: BTreeMap<String, Vec<String>>,
    /// Ordered (phrase, normalized context) pairs, most specific first.
    #[serde(default)]
    pub meal_contexts: Vec<(String, String)>,
}

impl RulePack {
    pub fn from_json(text: &str) -> Result<RulePack, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Built-in rule pack, embedded at compile time. No file or network access.
    pub fn builtin() -> &'static RulePack {
        static PACK: OnceLock<RulePack> = OnceLock::new();
        PACK.get_or_init(|| {
            RulePack::from_json(include_str!("../rules/builtin_rules.json"))
                .expect("builtin rule pack must be valid JSON")
        })
    }
}
