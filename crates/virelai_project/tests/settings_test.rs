use virelai_project::config::*;
use virelai_project::settings::*;

#[test]
fn merge_engine_defaults_with_empty_project_and_player() {
    let project = DisplayConfig::default();
    let player = PlayerSettings::default();
    let resolved = ResolvedSettings::merge(&project, &AudioConfig::default(), &player, &[]);
    assert_eq!(resolved.display_width(), 1280);
    assert_eq!(resolved.display_height(), 720);
    assert!(!resolved.fullscreen());
    assert_eq!(resolved.music_volume(), 100);
    assert_eq!(resolved.sfx_volume(), 100);
}

#[test]
fn player_settings_override_project() {
    let project_display = DisplayConfig { width: 1280, height: 720, fullscreen: false };
    let project_audio = AudioConfig { music_volume: 80, sfx_volume: 90 };
    let mut player = PlayerSettings::default();
    player.display.width = Some(1920);
    player.display.height = Some(1080);
    player.display.fullscreen = Some(true);
    player.audio.music_volume = Some(60);
    let resolved = ResolvedSettings::merge(&project_display, &project_audio, &player, &[]);
    assert_eq!(resolved.display_width(), 1920);
    assert_eq!(resolved.display_height(), 1080);
    assert!(resolved.fullscreen());
    assert_eq!(resolved.music_volume(), 60);
    // sfx not overridden -- falls through to project
    assert_eq!(resolved.sfx_volume(), 90);
}

#[test]
fn custom_settings_merge() {
    let defs = vec![
        CustomSettingDef {
            id: "text_speed".into(), name: "Text Speed".into(),
            setting_type: "slider".into(),
            min: Some(1), max: Some(10), options: vec![], default: "5".into(),
        },
        CustomSettingDef {
            id: "subtitles".into(), name: "Subtitles".into(),
            setting_type: "toggle".into(),
            min: None, max: None, options: vec![], default: "true".into(),
        },
    ];
    let mut player = PlayerSettings::default();
    player.custom.insert("text_speed".into(), SettingValue::Int(8));
    let resolved = ResolvedSettings::merge(
        &DisplayConfig::default(), &AudioConfig::default(), &player, &defs,
    );
    // Overridden
    assert_eq!(resolved.get_custom("text_speed"), Some(SettingValue::Int(8)));
    // Fallback to default from def
    assert_eq!(resolved.get_custom("subtitles"), Some(SettingValue::Bool(true)));
    // Unknown
    assert_eq!(resolved.get_custom("nonexistent"), None);
}

#[test]
fn player_settings_round_trip_toml() {
    let mut settings = PlayerSettings::default();
    settings.display.width = Some(1920);
    settings.audio.music_volume = Some(50);
    settings.custom.insert("difficulty".into(), SettingValue::Text("Hard".into()));
    settings.custom.insert("text_speed".into(), SettingValue::Int(7));
    settings.custom.insert("subtitles".into(), SettingValue::Bool(true));

    let toml_str = settings.to_toml().expect("Failed to serialize");
    let loaded = PlayerSettings::from_toml(&toml_str).expect("Failed to deserialize");
    assert_eq!(loaded.display.width, Some(1920));
    assert_eq!(loaded.audio.music_volume, Some(50));
    assert_eq!(loaded.custom.get("difficulty"), Some(&SettingValue::Text("Hard".into())));
    assert_eq!(loaded.custom.get("text_speed"), Some(&SettingValue::Int(7)));
    assert_eq!(loaded.custom.get("subtitles"), Some(&SettingValue::Bool(true)));
}
