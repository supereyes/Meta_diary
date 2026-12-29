#[derive(Debug, Clone, PartialEq)]
pub enum ProposalKind {
    /// First time seeing this matter: ask user whether to follow it.
    NewMatter,
    /// Known matter: record silently, do not disturb.
    SilentRecord,
    /// Identity cannot be determined: ask who it belongs to.
    AmbiguousPerson,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KnownMatter {
    pub id: String,
    pub person: String,
    pub matter_type: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Extraction {
    pub matter_type: String,
    pub person: Option<String>,
    pub value: Option<f64>,
    /// Second number where the matter has one, e.g. diastolic blood pressure.
    pub value2: Option<f64>,
    pub unit: Option<String>,
    pub context: Option<String>,
    pub object: Option<String>,
    pub kind: ProposalKind,
    pub confidence: u8,
}
