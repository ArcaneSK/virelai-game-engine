use std::path::{Path, PathBuf};
use crate::config::{
    AIConfig, ProjectConfig, DisplayConfig, AudioConfig,
    MenuTheme, CustomSettingDef, BuildConfig, LocalizationConfig, PluginsConfig,
    VoiceConfig,
};

/// Discover project.toml by walking up directories from `start`.
/// Returns the path to project.toml if found, or None.
pub fn discover_project_toml(start: &Path) -> Option<PathBuf> {
    let mut current = start.to_path_buf();
    loop {
        let candidate = current.join("project.toml");
        if candidate.is_file() {
            return Some(candidate);
        }
        if !current.pop() {
            return None;
        }
    }
}

/// Runtime project coordinator. Created from a ProjectConfig + project root path.
/// Provides resolved absolute paths for all project directories.
pub struct ProjectContext {
    root: PathBuf,
    config: ProjectConfig,
}

impl ProjectContext {
    /// Load a project from a project.toml file path.
    pub fn load(project_toml_path: &Path) -> Result<Self, String> {
        let contents = std::fs::read_to_string(project_toml_path)
            .map_err(|e| format!("Failed to read {}: {e}", project_toml_path.display()))?;
        let config: ProjectConfig = toml::from_str(&contents)
            .map_err(|e| format!("Failed to parse {}: {e}", project_toml_path.display()))?;
        let root = project_toml_path
            .parent()
            .ok_or_else(|| "project.toml has no parent directory".to_string())?
            .to_path_buf();
        Ok(Self { root, config })
    }

    /// Build a ProjectContext from an already-parsed config and root path.
    pub fn from_config(config: ProjectConfig, root: PathBuf) -> Self {
        Self { root, config }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn rooms_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.rooms)
    }

    pub fn dialogs_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.dialogs)
    }

    pub fn items_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.items)
    }

    pub fn saves_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.saves)
    }

    pub fn art_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.art)
    }

    pub fn audio_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.audio)
    }

    pub fn scripts_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.scripts)
    }

    pub fn start_room(&self) -> &str {
        &self.config.project.start_room
    }

    pub fn display_config(&self) -> &DisplayConfig {
        &self.config.display
    }

    pub fn audio_config(&self) -> &AudioConfig {
        &self.config.audio
    }

    pub fn menu_theme(&self) -> &MenuTheme {
        &self.config.menu_theme
    }

    pub fn custom_settings(&self) -> &[CustomSettingDef] {
        &self.config.custom_settings
    }

    pub fn build_config(&self) -> &BuildConfig {
        &self.config.build
    }

    pub fn ai_config(&self) -> &AIConfig {
        &self.config.ai
    }

    pub fn plugins_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.plugins)
    }

    pub fn locales_dir(&self) -> PathBuf {
        self.root.join(&self.config.paths.locales)
    }

    pub fn localization_config(&self) -> &LocalizationConfig {
        &self.config.localization
    }

    pub fn plugins_config(&self) -> &PluginsConfig {
        &self.config.plugins
    }

    pub fn voice_config(&self) -> &VoiceConfig {
        &self.config.voice
    }

    pub fn project_name(&self) -> &str {
        &self.config.project.name
    }

    pub fn project_version(&self) -> &str {
        &self.config.project.version
    }

    pub fn config(&self) -> &ProjectConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use crate::config::*;

    #[test]
    fn resolve_paths_from_root() {
        let config = ProjectConfig {
            project: ProjectInfo {
                name: "Test".into(),
                version: "0.1.0".into(),
                start_room: "tavern".into(),
            },
            paths: PathsConfig::default(),
            display: DisplayConfig::default(),
            audio: AudioConfig::default(),
            menu_theme: MenuTheme::default(),
            custom_settings: Vec::new(),
            build: BuildConfig::default(),
            ai: AIConfig::default(),
            localization: LocalizationConfig::default(),
            plugins: PluginsConfig::default(),
            voice: VoiceConfig::default(),
        };
        let root = std::env::temp_dir().join("virelai_ctx_test_resolve");
        let _ = fs::create_dir_all(&root);
        let ctx = ProjectContext::from_config(config, root.clone());
        assert_eq!(ctx.root(), root);
        assert_eq!(ctx.rooms_dir(), root.join("data/rooms"));
        assert_eq!(ctx.dialogs_dir(), root.join("dialogs"));
        assert_eq!(ctx.items_dir(), root.join("data/items"));
        assert_eq!(ctx.saves_dir(), root.join("saves"));
        assert_eq!(ctx.art_dir(), root.join("art"));
        assert_eq!(ctx.audio_dir(), root.join("audio"));
        assert_eq!(ctx.start_room(), "tavern");
        assert_eq!(ctx.plugins_dir(), root.join("plugins"));
        assert_eq!(ctx.locales_dir(), root.join("locales"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn discover_project_walks_up() {
        let base = std::env::temp_dir().join("virelai_ctx_test_discover");
        let nested = base.join("sub1").join("sub2");
        let _ = fs::create_dir_all(&nested);
        fs::write(base.join("project.toml"), "[project]\nname = \"Found\"").unwrap();
        let result = discover_project_toml(&nested);
        assert!(result.is_some());
        assert_eq!(result.unwrap(), base.join("project.toml"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn load_project_from_toml_file() {
        let base = std::env::temp_dir().join("virelai_ctx_test_load");
        let _ = fs::create_dir_all(&base);
        let toml_path = base.join("project.toml");
        fs::write(&toml_path, "[project]\nname = \"LoadTest\"\nstart_room = \"lobby\"").unwrap();
        let ctx = ProjectContext::load(&toml_path).expect("Failed to load project");
        assert_eq!(ctx.project_name(), "LoadTest");
        assert_eq!(ctx.start_room(), "lobby");
        assert_eq!(ctx.root(), base);
        let _ = fs::remove_dir_all(&base);
    }
}
