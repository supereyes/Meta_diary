use diary_core::{extract, KnownMatter, ProposalKind};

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
