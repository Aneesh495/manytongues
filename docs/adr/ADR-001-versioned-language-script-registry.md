# ADR-001: Versioned Language and Script Registry Without Core Rewrites

## Status
Accepted

## Context
Multilingual machine translation systems frequently hardcode ISO 639-1 two-letter language tags inside tokenizer logic, router enums, and frontend dropdowns. That coupling breaks when distinguishing writing systems (such as Arabic vs Latinized scripts), adding low-resource trajectories, or reserving unseen evaluation languages.

## Decision
ManyTongues models every language as a versioned `<iso639-3>_<Script>` `LanguageId` paired with an explicit `ScriptCode` (ISO 15924), `ScriptProfile`, `ResourceTrajectory`, and `TransliterationPolicy` inside `crates/manytongues-spec/src/registry.rs`. Dynamic registration via `LanguageRegistry::register_language` validates script invariants and updates lookup aliases without altering core contracts or model architecture code.

## Consequences
- Fourteen launch languages across five writing systems (`Latn`, `Cyrl`, `Arab`, `Deva`, `Grek`) and three reserved unseen trajectories (`urd_Arab`, `bel_Cyrl`, `ben_Beng`) share a uniform data model.
- Legacy two-letter codes (`en`, `hi`, `fa`) resolve cleanly through versioned aliases without losing script specificity.
- Registry changes increment `registry_revision`, which is embedded into translation provenance records.
