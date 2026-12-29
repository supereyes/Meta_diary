use diary_core::{extract, extract_with_rules, KnownMatter, ProposalKind, RulePack};

fn known(person: &str, t: &str) -> KnownMatter {
    KnownMatter { id: format!("{}-{}", person, t), person: person.into(), matter_type: t.into() }
}

#[test]
fn mom_glucose_first_time_proposes_new_matter() {
    let r = extract("妈妈晚饭后血糖6.3", &[]);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].person.as_deref(), Some("妈妈"));
    assert_eq!(r[0].value, Some(6.3));
    assert_eq!(r[0].context.as_deref(), Some("晚餐后"));
    assert_eq!(r[0].kind, ProposalKind::NewMatter);
}

#[test]
fn alias_and_known_matter_records_silently() {
    let r = extract("老妈血糖6.5", &[known("妈妈", "glucose")]);
    assert_eq!(r[0].person.as_deref(), Some("妈妈"));
    assert_eq!(r[0].kind, ProposalKind::SilentRecord);
}

#[test]
fn bare_glucose_with_two_people_is_ambiguous() {
    let r = extract("血糖6.3", &[known("妈妈", "glucose"), known("爸爸", "glucose")]);
    assert_eq!(r[0].kind, ProposalKind::AmbiguousPerson);
}

#[test]
fn fuel_350_is_yuan_not_liters() {
    let r = extract("加油350", &[]);
    assert_eq!(r[0].unit.as_deref(), Some("元"));
}

#[test]
fn negation_shields_watering() {
    assert!(extract("今天没浇水", &[]).is_empty());
    assert!(extract("明天浇水", &[]).is_empty());
}

#[test]
fn watering_extracts_object() {
    let r = extract("芒果树浇水", &[]);
    assert_eq!(r[0].object.as_deref(), Some("芒果树"));
}

#[test]
fn builtin_rule_pack_loads_from_json() {
    let pack = RulePack::builtin();
    assert_eq!(pack.version, 2);
    assert_eq!(pack.domains.len(), 6);
    assert!(pack.domains.iter().any(|d| d.matter_type == "weight"));
}

#[test]
fn custom_rule_pack_drives_extraction() {
    let pack = RulePack::from_json(
        r#"{"version":99,"domains":[{"type":"glucose","keywords":["血糖值"],"unit":"mmol/L"}],
            "person_aliases":{"妈妈":["老妈"]},"meal_contexts":[]}"#,
    ).unwrap();
    let r = extract_with_rules("老妈血糖值6.3", &[], &pack);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].person.as_deref(), Some("妈妈"));
    assert_eq!(r[0].value, Some(6.3));
}

#[test]
fn glucose_value_is_after_keyword_not_meal_minutes() {
    let r = extract("妈妈餐后2小时血糖6.3", &[]);
    assert_eq!(r[0].value, Some(6.3));
}

#[test]
fn blood_pressure_splits_systolic_and_diastolic() {
    let r = extract("爸爸血压128/82", &[]);
    assert_eq!(r[0].person.as_deref(), Some("爸爸"));
    assert_eq!(r[0].value, Some(128.0));
    assert_eq!(r[0].value2, Some(82.0));
}

#[test]
fn weight_defaults_to_kg_and_detects_jin() {
    let r = extract("今早体重60.5", &[]);
    assert_eq!(r[0].matter_type, "weight");
    assert_eq!(r[0].value, Some(60.5));
    assert_eq!(r[0].unit.as_deref(), Some("kg"));
    assert_eq!(r[0].kind, ProposalKind::NewMatter);

    let r = extract("体重121斤", &[known("我", "weight")]);
    assert_eq!(r[0].unit.as_deref(), Some("斤"));
    assert_eq!(r[0].kind, ProposalKind::SilentRecord);
}

#[test]
fn temperature_extracts_value() {
    let r = extract("我体温36.8度", &[]);
    assert_eq!(r[0].matter_type, "temperature");
    assert_eq!(r[0].value, Some(36.8));
    assert_eq!(r[0].unit.as_deref(), Some("℃"));
}

#[test]
fn fuel_and_watering_propose_first_time_then_silent() {
    assert_eq!(extract("加油350", &[])[0].kind, ProposalKind::NewMatter);
    assert_eq!(
        extract("加油350", &[known("我", "fuel")])[0].kind,
        ProposalKind::SilentRecord
    );
    assert_eq!(extract("芒果树浇水", &[])[0].kind, ProposalKind::NewMatter);
    assert_eq!(
        extract("芒果树浇水", &[known("我", "watering")])[0].kind,
        ProposalKind::SilentRecord
    );
}
