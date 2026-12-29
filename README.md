# diary_core

Pure local rule engine core, shared by Android (Kotlin) and later iOS (Swift) via UniFFI.

Boundary:
- Rust core: rule engine, extraction, scoring, later data layer (SQLite), backup crypto.
- Native shells: UI and system capabilities only (biometrics, file picker, share).

Step 1 skeleton: glucose / blood pressure / fuel / watering extraction,
person aliases, meal context, unit inference, negation and future shields.
No external dependencies yet; serde JSON rule loading is step 1.1.

Run tests: cargo test
