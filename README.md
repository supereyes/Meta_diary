# diary_core

Pure local rule engine core, shared by Android (Kotlin) and later iOS (Swift) via UniFFI.

Boundary:
- Rust core: rule engine, extraction, scoring, later data layer (SQLite), backup crypto.
- Native shells: UI and system capabilities only (biometrics, file picker, share).

Step 1 skeleton: glucose / blood pressure / fuel / watering extraction,
person aliases, meal context, unit inference, negation and future shields.

Step 1.1: rule pack JSON (rules/builtin_rules.json) is loaded via serde and
embedded at compile time; keywords, shields, aliases and meal contexts live
in the JSON, not in code. Weight and temperature domains added; blood
pressure splits systolic/diastolic.

Run tests: cargo test
