//! Thin JNI bridge for the Android shell.
//! Input: diary text, known matters as "person:type;person:type".
//! Output: one extraction per line,
//! "type|person|value|value2|unit|context|object|kind".

use jni::objects::{JObject, JString};
use jni::sys::jstring;
use jni::JNIEnv;

use crate::model::KnownMatter;

fn fmt_num(v: Option<f64>) -> String {
    match v {
        Some(n) if n.fract() == 0.0 => format!("{}", n as i64),
        Some(n) => format!("{}", n),
        None => String::new(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_supereyes_metadiary_MainActivity_extractNative(
    mut env: JNIEnv,
    _this: JObject,
    text: JString,
    known: JString,
) -> jstring {
    let text: String = env
        .get_string(&text)
        .map(|s| s.into())
        .unwrap_or_default();
    let known_text: String = env
        .get_string(&known)
        .map(|s| s.into())
        .unwrap_or_default();

    let known_matters: Vec<KnownMatter> = known_text
        .split(';')
        .filter(|entry| !entry.trim().is_empty())
        .filter_map(|entry| entry.split_once(':'))
        .map(|(person, matter_type)| KnownMatter {
            id: format!("{}-{}", person, matter_type),
            person: person.to_string(),
            matter_type: matter_type.to_string(),
        })
        .collect();

    let out = crate::extract(&text, &known_matters)
        .iter()
        .map(|e| {
            format!(
                "{}|{}|{}|{}|{}|{}|{}|{:?}",
                e.matter_type,
                e.person.clone().unwrap_or_default(),
                fmt_num(e.value),
                fmt_num(e.value2),
                e.unit.clone().unwrap_or_default(),
                e.context.clone().unwrap_or_default(),
                e.object.clone().unwrap_or_default(),
                e.kind
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    match env.new_string(out) {
        Ok(s) => s.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}
