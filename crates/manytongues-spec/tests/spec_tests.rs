use manytongues_spec::{
    ErrorCode, LanguageDescriptor, LanguageId, LanguageRegistry, ResourceTrajectory, RouteStatus,
    RuntimeConfig, ScriptCode, TrainingConfig, TransliterationPolicy,
};

#[test]
fn rejects_unknown_config_schema_version() {
    let mut cfg = RuntimeConfig::default();
    cfg.schema_version = "manytongues.config.v99".to_string();
    let err = cfg.validate().expect_err("must reject invalid schema version");
    assert_eq!(err.code, ErrorCode::InvalidSchemaVersion);
}

#[test]
fn validates_training_config_geometry() {
    let mut cfg = TrainingConfig::default();
    assert!(cfg.validate().is_ok());
    cfg.d_model = 250; // not divisible by 8
    let err = cfg.validate().expect_err("must reject non-divisible d_model");
    assert_eq!(err.code, ErrorCode::InvalidConfig);
}

#[test]
fn default_registry_covers_launch_languages_and_scripts() {
    let reg = LanguageRegistry::launch_default();
    assert!(reg.active_languages().len() >= 12);
    assert!(reg.active_scripts().len() >= 4);
    assert_eq!(reg.resolve("en").unwrap().id.as_str(), "eng_Latn");
    assert_eq!(reg.resolve("hi").unwrap().script, ScriptCode::Deva);
    assert_eq!(reg.resolve("urd_Arab").unwrap().trajectory, ResourceTrajectory::ReservedUnseen);
}

#[test]
fn dynamic_language_registration_extends_registry() {
    let mut reg = LanguageRegistry::launch_default();
    let rev_before = reg.registry_revision;
    reg.register_language(LanguageDescriptor {
        id: LanguageId::parse("pol_Latn").unwrap(),
        version: 1,
        iso639_1: Some("pl".to_string()),
        name: "Polish".to_string(),
        native_name: "Polski".to_string(),
        family: "Indo-European/Slavic".to_string(),
        script: ScriptCode::Latn,
        trajectory: ResourceTrajectory::MediumResource,
        transliteration_default: TransliterationPolicy::Never,
        enabled_for_training: true,
        enabled_for_inference: true,
        hub_pivot: Some(LanguageId("eng_Latn".to_string())),
    })
    .unwrap();
    assert!(reg.registry_revision > rev_before);
    assert_eq!(reg.resolve("pl").unwrap().name, "Polish");
}

#[test]
fn route_status_enforces_confidence_ceilings() {
    assert_eq!(RouteStatus::Unsupported.confidence_ceiling(), 0.0);
    assert!(RouteStatus::UnvalidatedPreview.confidence_ceiling() < 0.5);
    assert!(RouteStatus::ValidatedPivot.confidence_ceiling() < RouteStatus::ValidatedDirect.confidence_ceiling());
}
