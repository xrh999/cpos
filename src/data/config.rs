use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

pub const MAX_PRACTICE_DIFFICULTY_OFFSET: u32 = 700;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PracticeTagMatch {
    And,
    #[default]
    Or,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub handles: HashMap<String, String>,
    pub default_language: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    pub compile_commands: HashMap<String, CompileConfig>,
    pub workspace_dir: Option<String>,
    /// Optional path to a solution template file used when scaffolding. When
    /// unset, a built-in per-language template is used.
    #[serde(default)]
    pub template_file: Option<String>,
    /// Per-language template paths shared by every CPOS client.
    #[serde(default)]
    pub template_files: HashMap<String, String>,
    /// Optional editor command to open solution files, with `{file}` as a
    /// placeholder. When unset, CPOS auto-detects `cursor`/`code`, then falls
    /// back to the OS default. Example: "nvim {file}" or "code -g {file}".
    #[serde(default)]
    pub editor: Option<String>,
    /// CSES session cookie (PHPSESSID). When set, CPOS reads your solved/attempted
    /// status from your logged-in CSES account. Grab it from your browser's
    /// devtools (Application → Cookies → cses.fi → PHPSESSID).
    #[serde(default)]
    pub cses_session: Option<String>,
    #[serde(default = "default_show_problem_tags")]
    pub show_problem_tags: bool,
    /// Persistent Codeforces rating goal for Practice; `None` follows the
    /// user's current rating.
    #[serde(default)]
    pub practice_goal_rating: Option<u32>,
    /// Extra rating points above the mode's usual target for learning-focused
    /// Practice recommendations.
    #[serde(default)]
    pub practice_difficulty_offset: u32,
    /// Tags that Practice recommendations must include.
    #[serde(default)]
    pub practice_include_tags: Vec<String>,
    /// Tags that Practice recommendations must exclude.
    #[serde(default)]
    pub practice_exclude_tags: Vec<String>,
    /// Whether all included tags or any included tag must match.
    #[serde(default)]
    pub practice_tag_match: PracticeTagMatch,
    /// Weight Practice recommendations by Singapore NOI / IOI Syllabus topic
    /// relevance.
    #[serde(default = "default_practice_noi_weighted")]
    pub practice_noi_weighted: bool,
    /// Create a starter solution file when opening/capturing a problem.
    #[serde(default = "default_auto_create_files")]
    pub auto_create_files: bool,
}

fn default_practice_noi_weighted() -> bool {
    true
}

fn default_auto_create_files() -> bool {
    true
}

fn default_theme() -> String {
    "purple".to_string()
}

fn default_show_problem_tags() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompileConfig {
    pub compile: Option<String>,
    pub run: String,
    pub extension: String,
}

impl Default for Config {
    fn default() -> Self {
        let mut handles = HashMap::new();
        handles.insert("codeforces".to_string(), String::new());
        handles.insert("cses".to_string(), String::new());
        handles.insert("atcoder".to_string(), String::new());

        let mut compile_commands = HashMap::new();
        let mut lang = |key: &str, compile: Option<&str>, run: &str, ext: &str| {
            compile_commands.insert(
                key.to_string(),
                CompileConfig {
                    compile: compile.map(|s| s.to_string()),
                    run: run.to_string(),
                    extension: ext.to_string(),
                },
            );
        };

        // The broad set of languages competitive-programming judges accept.
        // `{source}` is the absolute path to your file, `{output}` is the
        // compiled binary name, `{dir}` is the build directory, and
        // `{classname}` is the source file stem.
        lang("c", Some("gcc -std=c11 -O2 -o {output} {source} -lm"), "./{output}", "c");
        lang("cpp", Some("g++ -std=c++17 -O2 -o {output} {source}"), "./{output}", "cpp");
        lang("python", None, "python3 {source}", "py");
        lang("pypy", None, "pypy3 {source}", "py");
        lang("java", Some("javac -d {dir} {source}"), "java -cp {dir} {classname}", "java");
        lang("kotlin", Some("kotlinc {source} -include-runtime -d {output}.jar"), "java -jar {output}.jar", "kt");
        lang("rust", Some("rustc -O -o {output} {source}"), "./{output}", "rs");
        lang("go", None, "go run {source}", "go");
        lang("csharp", Some("mcs -out:{output}.exe {source}"), "mono {output}.exe", "cs");
        lang("javascript", None, "node {source}", "js");
        lang("ruby", None, "ruby {source}", "rb");
        lang("haskell", Some("ghc -O2 -o {output} {source} -outputdir {dir}"), "./{output}", "hs");
        lang("pascal", Some("fpc -O2 -o{output} {source}"), "./{output}", "pas");

        Config {
            handles,
            default_language: "cpp".to_string(),
            theme: default_theme(),
            compile_commands,
            workspace_dir: None,
            template_file: None,
            template_files: HashMap::new(),
            editor: None,
            cses_session: None,
            show_problem_tags: default_show_problem_tags(),
            practice_goal_rating: None,
            practice_difficulty_offset: 0,
            practice_include_tags: Vec::new(),
            practice_exclude_tags: Vec::new(),
            practice_tag_match: PracticeTagMatch::Or,
            practice_noi_weighted: default_practice_noi_weighted(),
            auto_create_files: default_auto_create_files(),
        }
    }
}

impl Config {
    /// All CPOS user files (settings, templates, cache, progress) live under
    /// the standard XDG-style `~/.config/cpos` directory on every platform.
    pub fn config_dir() -> PathBuf {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| dirs::home_dir().map(|home| home.join(".config")))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("cpos")
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.toml")
    }

    /// Runtime data shares the same `~/.config/cpos` directory so all CPOS
    /// files can be found, backed up, and edited in one place.
    pub fn data_dir() -> PathBuf {
        Self::config_dir()
    }

    /// Move files from the legacy platform config/data directories into
    /// `~/.config/cpos`, without overwriting files that already exist there.
    pub fn migrate_legacy_files() {
        let current = Self::config_dir();
        let mut legacy = Vec::new();
        if let Some(dir) = dirs::config_dir() {
            legacy.push(dir.join("cpos"));
        }
        if let Some(dir) = dirs::data_dir() {
            legacy.push(dir.join("cpos"));
        }
        if let Some(home) = dirs::home_dir() {
            legacy.push(home.join(".cpos-vscode"));
        }
        legacy.retain(|dir| dir != &current);
        legacy.sort();
        legacy.dedup();
        if legacy.iter().any(|dir| dir.is_dir()) {
            let _ = std::fs::create_dir_all(&current);
            for old in legacy {
                if old.is_dir() {
                    merge_move_dir(&old, &current);
                }
            }
        }
    }

    pub fn template_path(&self, lang: &str) -> Option<PathBuf> {
        self.template_files
            .get(lang)
            .map(PathBuf::from)
            .or_else(|| {
                let shared = Self::shared_template_path(lang);
                shared.exists().then_some(shared)
            })
            .or_else(|| {
                if lang == self.default_language && self.template_files.is_empty() {
                    self.template_file.as_ref().map(PathBuf::from)
                } else {
                    None
                }
            })
    }

    pub fn shared_template_path(lang: &str) -> PathBuf {
        Self::config_dir()
            .join("templates")
            .join(format!("template.{}", template_extension(lang)))
    }

    pub fn read_template(&self, lang: &str) -> Option<String> {
        self.template_path(lang)
            .and_then(|path| std::fs::read_to_string(path).ok())
    }

    pub fn write_template(&mut self, lang: &str, content: &str) -> Result<PathBuf> {
        let path = Self::shared_template_path(lang);
        if content.trim().is_empty() {
            if path.exists() {
                std::fs::remove_file(&path)?;
            }
            self.template_files.remove(lang);
            if self.template_file.as_deref() == Some(path.to_string_lossy().as_ref()) {
                self.template_file = None;
            }
            self.save()?;
            return Ok(path);
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, content)?;
        self.template_files
            .insert(lang.to_string(), path.to_string_lossy().to_string());
        if lang == self.default_language {
            self.template_file = Some(path.to_string_lossy().to_string());
        }
        self.save()?;
        Ok(path)
    }

    pub fn load() -> Result<Self> {
        // Legacy migration is invoked once at app startup (see `run_tui`),
        // keeping library/test calls from touching real user files.
        let path = Self::config_path();
        if path.exists() {
            let contents = std::fs::read_to_string(&path)?;
            let mut config: Config = toml::from_str(&contents)?;
            // Backfill any languages added in newer versions so existing users
            // pick up new compile/run commands without re-doing setup.
            let defaults = Config::default();
            let mut changed = false;
            for (lang, cmd) in defaults.compile_commands {
                config
                    .compile_commands
                    .entry(lang)
                    .or_insert_with(|| {
                        changed = true;
                        cmd
                    });
            }
            if changed {
                let _ = config.save();
            }
            // Drop stale editor commands that spam "command not found" in the
            // terminal (common when `code` isn't on PATH).
            if config
                .editor
                .as_deref()
                .is_some_and(|e| e.contains("code") || e.contains("cursor"))
            {
                let prog = config
                    .editor
                    .as_deref()
                    .and_then(|e| e.split_whitespace().next())
                    .unwrap_or("");
                if !prog.is_empty() {
                    let ok = std::process::Command::new("sh")
                        .arg("-c")
                        .arg(format!("command -v {prog} >/dev/null 2>&1"))
                        .status()
                        .map(|s| s.success())
                        .unwrap_or(false);
                    if !ok {
                        config.editor = None;
                        let _ = config.save();
                    }
                }
            }
            Ok(config)
        } else {
            let config = Config::default();
            config.save()?;
            Ok(config)
        }
    }

    pub fn save(&self) -> Result<()> {
        let dir = Self::config_dir();
        std::fs::create_dir_all(&dir)?;
        let contents = toml::to_string_pretty(self)?;
        std::fs::write(Self::config_path(), contents)?;
        Ok(())
    }

    pub fn cf_handle(&self) -> Option<&str> {
        self.handles
            .get("codeforces")
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
    }

    pub fn cses_handle(&self) -> Option<&str> {
        self.handles
            .get("cses")
            .map(|s| s.as_str())
            .filter(|s| !s.is_empty())
    }
}

/// Merge `src` into `dst`, moving entries that do not exist in `dst` and
/// leaving conflicting legacy files untouched. Directories are merged
/// recursively and empty legacy directories are removed.
fn merge_move_dir(src: &std::path::Path, dst: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(src) else {
        return;
    };
    let _ = std::fs::create_dir_all(dst);
    for entry in entries.flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            if !to.exists() {
                let _ = std::fs::create_dir_all(&to);
            }
            if to.is_dir() {
                merge_move_dir(&from, &to);
            }
        } else if !to.exists() && std::fs::rename(&from, &to).is_err() {
            if let Ok(bytes) = std::fs::read(&from)
                && std::fs::write(&to, bytes).is_ok()
            {
                let _ = std::fs::remove_file(&from);
            }
        }
    }
    let _ = std::fs::remove_dir(src);
}

fn template_extension(lang: &str) -> &str {
    match lang {
        "c" => "c",
        "cpp" => "cpp",
        "python" | "pypy" => "py",
        "java" => "java",
        "kotlin" => "kt",
        "rust" => "rs",
        "go" => "go",
        "csharp" => "cs",
        "javascript" => "js",
        "ruby" => "rb",
        "haskell" => "hs",
        "pascal" => "pas",
        _ => "txt",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_problem_tag_setting_defaults_to_shown() {
        let serialized = toml::to_string(&Config::default()).unwrap();
        let previous_config = serialized
            .lines()
            .filter(|line| !line.starts_with("show_problem_tags ="))
            .collect::<Vec<_>>()
            .join("\n");

        let config: Config = toml::from_str(&previous_config).unwrap();
        assert!(config.show_problem_tags);
    }

    #[test]
    fn missing_practice_goal_setting_defaults_to_auto() {
        let serialized = toml::to_string(&Config::default()).unwrap();
        let previous_config = serialized
            .lines()
            .filter(|line| !line.starts_with("practice_goal_rating ="))
            .collect::<Vec<_>>()
            .join("\n");

        let config: Config = toml::from_str(&previous_config).unwrap();
        assert_eq!(config.practice_goal_rating, None);
    }

    #[test]
    fn practice_goal_setting_round_trips() {
        let config = Config {
            practice_goal_rating: Some(1750),
            ..Config::default()
        };
        let serialized = toml::to_string(&config).unwrap();
        let restored: Config = toml::from_str(&serialized).unwrap();

        assert_eq!(restored.practice_goal_rating, Some(1750));
    }

    #[test]
    fn missing_noi_weighting_setting_defaults_to_enabled() {
        let serialized = toml::to_string(&Config::default()).unwrap();
        let previous_config = serialized
            .lines()
            .filter(|line| !line.starts_with("practice_noi_weighted ="))
            .collect::<Vec<_>>()
            .join("\n");

        let config: Config = toml::from_str(&previous_config).unwrap();
        assert!(config.practice_noi_weighted);
    }

    #[test]
    fn missing_auto_create_setting_defaults_to_enabled() {
        let serialized = toml::to_string(&Config::default()).unwrap();
        let previous_config = serialized
            .lines()
            .filter(|line| !line.starts_with("auto_create_files ="))
            .collect::<Vec<_>>()
            .join("\n");

        let config: Config = toml::from_str(&previous_config).unwrap();
        assert!(config.auto_create_files);
    }

    #[test]
    fn config_and_data_directories_are_the_same() {
        assert_eq!(Config::config_dir(), Config::data_dir());
        assert_eq!(
            Config::config_dir().file_name().and_then(|name| name.to_str()),
            Some("cpos")
        );
    }

    #[test]
    fn legacy_file_migration_moves_new_files_without_overwriting() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let root = std::env::temp_dir().join(format!(
            "cpos-config-migration-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let old = root.join("legacy");
        let new = root.join("current");
        std::fs::create_dir_all(old.join("templates")).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join("config.toml"), "old").unwrap();
        std::fs::write(new.join("config.toml"), "new").unwrap();
        std::fs::write(old.join("templates").join("template.cpp"), "template").unwrap();

        merge_move_dir(&old, &new);

        assert_eq!(std::fs::read_to_string(new.join("config.toml")).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(old.join("config.toml")).unwrap(), "old");
        assert_eq!(
            std::fs::read_to_string(new.join("templates").join("template.cpp")).unwrap(),
            "template"
        );
        assert!(!old.join("templates").join("template.cpp").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_practice_difficulty_setting_defaults_to_zero() {
        let serialized = toml::to_string(&Config::default()).unwrap();
        let previous_config = serialized
            .lines()
            .filter(|line| !line.starts_with("practice_difficulty_offset ="))
            .collect::<Vec<_>>()
            .join("\n");

        let config: Config = toml::from_str(&previous_config).unwrap();
        assert_eq!(config.practice_difficulty_offset, 0);
    }

    #[test]
    fn practice_difficulty_setting_round_trips() {
        let config = Config {
            practice_difficulty_offset: 250,
            ..Config::default()
        };
        let serialized = toml::to_string(&config).unwrap();
        let restored: Config = toml::from_str(&serialized).unwrap();

        assert_eq!(restored.practice_difficulty_offset, 250);
    }

    #[test]
    fn practice_tag_filters_round_trip() {
        let config = Config {
            practice_include_tags: vec!["dp".into(), "graphs".into()],
            practice_exclude_tags: vec!["math".into()],
            practice_tag_match: PracticeTagMatch::And,
            ..Config::default()
        };
        let serialized = toml::to_string(&config).unwrap();
        let restored: Config = toml::from_str(&serialized).unwrap();

        assert_eq!(restored.practice_include_tags, vec!["dp", "graphs"]);
        assert_eq!(restored.practice_exclude_tags, vec!["math"]);
        assert_eq!(restored.practice_tag_match, PracticeTagMatch::And);
    }

    #[test]
    fn missing_practice_tag_filters_default_to_empty_or() {
        let serialized = toml::to_string(&Config::default()).unwrap();
        let previous_config = serialized
            .lines()
            .filter(|line| !line.starts_with("practice_include_tags ="))
            .filter(|line| !line.starts_with("practice_exclude_tags ="))
            .filter(|line| !line.starts_with("practice_tag_match ="))
            .collect::<Vec<_>>()
            .join("\n");

        let config: Config = toml::from_str(&previous_config).unwrap();
        assert!(config.practice_include_tags.is_empty());
        assert!(config.practice_exclude_tags.is_empty());
        assert_eq!(config.practice_tag_match, PracticeTagMatch::Or);
    }
}
