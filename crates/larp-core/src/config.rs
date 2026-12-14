//! Startup paths from larp-launch.json, with legacy environment/default fallback.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::policy::ensure_outside_repo;

#[derive(Debug, Default, Clone)]
pub struct Config {
    /// The user's dump of the title (`LARP_GAME_DIR`).
    pub game_dir: Option<PathBuf>,
    /// Root for all derived data (`LARP_CACHE_DIR`). Always outside the
    /// repository.
    pub cache_dir: PathBuf,
    /// What titles write and must keep, persistent local storage
    /// (`LARP_DATA_DIR`). Never inside the cache, which may be deleted at
    /// any time.
    pub data_dir: PathBuf,
}

impl Config {
    /// Loads file-backed startup paths before legacy environment variables.
    pub fn load() -> Result<Self> {
        if let Some(path) = launch_config_path() {
            return Self::from_file(&path);
        }
        let env_path = |k: &str| std::env::var_os(k).and_then(|v| env_path_value(&v));
        let cache_dir = env_path("LARP_CACHE_DIR").map_or_else(|| default_dir("cache"), Ok)?;
        let data_dir = env_path("LARP_DATA_DIR").map_or_else(|| default_dir("data"), Ok)?;
        Ok(Config {
            game_dir: env_path("LARP_GAME_DIR"),
            cache_dir,
            data_dir,
        })
    }

    pub fn from_file(path: &Path) -> Result<Self> {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Paths {
            game_dir: Option<PathBuf>,
            cache_dir: PathBuf,
            data_dir: PathBuf,
        }
        anyhow::ensure!(
            std::fs::metadata(path)?.len() <= 65536,
            "launch configuration exceeds 64 KiB"
        );
        let paths: Paths = serde_json::from_slice(&std::fs::read(path)?)
            .with_context(|| format!("reading {}", path.display()))?;
        let resolve = |p: PathBuf| -> Result<PathBuf> {
            anyhow::ensure!(!p.as_os_str().is_empty(), "startup paths must not be empty");
            Ok(if p.is_absolute() {
                p
            } else {
                path.parent().unwrap_or(Path::new(".")).join(p)
            })
        };
        Ok(Self {
            game_dir: paths.game_dir.map(resolve).transpose()?,
            cache_dir: resolve(paths.cache_dir)?,
            data_dir: resolve(paths.data_dir)?,
        })
    }

    pub fn mods_disabled() -> bool {
        if let Some(path) = launch_config_path()
            && let Ok(bytes) = std::fs::read(path)
        {
            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Mods {
                no_mods: bool,
            }
            return serde_json::from_slice::<Mods>(&bytes)
                .map(|value| value.no_mods)
                .unwrap_or(false);
        }
        std::env::var("LARP_NO_MODS").is_ok_and(|v| v.trim() == "1")
    }

    /// Returns `<cache>/<sub>`, creating it, after checking that it is outside the source tree.
    pub fn cache_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.cache_dir, sub)
    }

    /// Returns `<data>/<sub>`, creating it, after checking that it is outside the source tree.
    pub fn data_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.data_dir, sub)
    }
}

fn launch_config_path() -> Option<PathBuf> {
    let mut roots = vec![std::env::current_dir().ok()?];
    if let Ok(exe) = std::env::current_exe() {
        roots.extend(exe.ancestors().skip(1).take(2).map(Path::to_path_buf));
    }
    roots
        .into_iter()
        .map(|root| root.join("larp-launch.json"))
        .find(|path| path.is_file())
}

fn subdir(root: &Path, sub: &str) -> Result<PathBuf> {
    let dir = root.join(sub);
    ensure_outside_repo(&dir)?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    Ok(dir)
}

/// What asked for a pipelines folder other than `<cache>/pipelines`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelinesFrom {
    /// `LARP_PIPELINE_CACHE_DIR`.
    Env,
    /// `pipeline_cache_dir` in the title's settings file.
    Settings,
}

/// The pipelines folder asked for and what asked: the environment's
/// (`LARP_PIPELINE_CACHE_DIR`) before the settings file's
/// (`pipeline_cache_dir`). An empty value, or `default` in the file, asks
/// for none: `<cache>/pipelines` is then the folder.
pub fn pipelines_override(
    env: Option<&OsStr>,
    setting: Option<&str>,
) -> Option<(PathBuf, PipelinesFrom)> {
    // Surrounding spaces and quotes go, as cmd keeps them (`set X="D:\a b"`);
    // a value that is no Unicode is taken as it is.
    let env = env.map(|v| v.to_str().map_or(v, |s| OsStr::new(unquoted(s))));
    if let Some(dir) = env.filter(|v| !v.is_empty()) {
        return Some((PathBuf::from(dir), PipelinesFrom::Env));
    }
    let dir = setting
        .map(unquoted)
        .filter(|v| !v.is_empty() && !v.eq_ignore_ascii_case("default"))?;
    Some((PathBuf::from(dir), PipelinesFrom::Settings))
}

fn unquoted(value: &str) -> &str {
    value.trim().trim_matches('"').trim()
}

/// An environment value as a path: surrounding spaces and quotes go, as cmd
/// keeps them (`set LARP_CACHE_DIR="D:\my cache"`); a value that is no
/// Unicode is taken as it is. Empty after that, as unset.
fn env_path_value(v: &OsStr) -> Option<PathBuf> {
    let v = v.to_str().map_or(v, |s| OsStr::new(unquoted(s)));
    if v.is_empty() {
        None
    } else {
        Some(PathBuf::from(v))
    }
}

/// Parses a non-negative decimal integer, saturating at `u128::MAX` so
/// callers can clamp oversized values instead of treating them as invalid.
/// Empty, negative, and non-decimal input returns `None`.
pub fn parse_saturating_u128(raw: &str) -> Option<u128> {
    let value = raw.trim().strip_prefix('+').unwrap_or(raw.trim());
    if value.is_empty() {
        return None;
    }
    let mut result = 0u128;
    for byte in value.bytes() {
        if !byte.is_ascii_digit() {
            return None;
        }
        result = result
            .saturating_mul(10)
            .saturating_add(u128::from(byte - b'0'));
    }
    Some(result)
}

/// Returns `dir` as an absolute path, creating it, after checking that it is
/// outside the source tree: a cache folder kept elsewhere than under the
/// cache's root.
pub fn cache_dir_at(dir: &Path) -> Result<PathBuf> {
    let dir = std::path::absolute(dir).with_context(|| format!("resolving {}", dir.display()))?;
    ensure_outside_repo(&dir)?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    Ok(dir)
}

/// `%LOCALAPPDATA%/larp/<name>` (elsewhere the XDG or home cache).
fn default_dir(name: &str) -> Result<PathBuf> {
    let base = default_base(
        std::env::var_os("LOCALAPPDATA").as_deref(),
        std::env::var_os("XDG_CACHE_HOME").as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
    .context("cannot determine a user directory; set LARP_CACHE_DIR and LARP_DATA_DIR")?;
    Ok(base.join("larp").join(name))
}

/// Empty or relative base-directory variables are unset so paths never depend
/// on the directory from which larp was launched.
fn default_base(
    local: Option<&OsStr>,
    xdg: Option<&OsStr>,
    home: Option<&OsStr>,
) -> Option<PathBuf> {
    let absolute =
        |value: Option<&OsStr>| value.map(PathBuf::from).filter(|path| path.is_absolute());
    absolute(local)
        .or_else(|| absolute(xdg))
        .or_else(|| absolute(home).map(|path| path.join(".cache")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(v: &str) -> Option<&OsStr> {
        Some(OsStr::new(v))
    }

    #[test]
    fn saturating_decimal_parse_keeps_overflow_as_a_large_value() {
        assert_eq!(parse_saturating_u128("0"), Some(0));
        assert_eq!(parse_saturating_u128("  +42 "), Some(42));
        assert_eq!(
            parse_saturating_u128("18446744073709551616"),
            Some(18446744073709551616)
        );
        let max = "340282366920938463463374607431768211455";
        let over = "340282366920938463463374607431768211456";
        assert_eq!(parse_saturating_u128(max), Some(u128::MAX));
        assert_eq!(parse_saturating_u128(over), Some(u128::MAX));
        for bad in ["", " ", "+", "-1", "1.5", "12x", "x12"] {
            assert_eq!(parse_saturating_u128(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn startup_file_resolves_paths_relative_to_its_own_directory() {
        let root = scratch("launch-file");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("larp-launch.json");
        std::fs::write(
            &path,
            r#"{"gameDir":"game","cacheDir":"cache","dataDir":"data","noMods":true}"#,
        )
        .unwrap();
        let config = Config::from_file(&path).unwrap();
        assert_eq!(config.game_dir, Some(root.join("game")));
        assert_eq!(config.cache_dir, root.join("cache"));
        assert_eq!(config.data_dir, root.join("data"));
        std::fs::write(&path, r#"{"cacheDir":"","dataDir":"data"}"#).unwrap();
        assert!(Config::from_file(&path).is_err());
        std::fs::write(&path, "{").unwrap();
        assert!(Config::from_file(&path).is_err());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn empty_or_relative_default_bases_fall_back_to_absolute_home() {
        let home = std::env::temp_dir().join("larp-config-home");
        let expected = Some(home.join(".cache"));
        assert_eq!(
            default_base(None, env(""), Some(home.as_os_str())),
            expected
        );
        assert_eq!(
            default_base(env(""), None, Some(home.as_os_str())),
            expected
        );
        assert_eq!(
            default_base(env("relative"), env("cache"), Some(home.as_os_str())),
            expected
        );
        assert_eq!(default_base(None, None, Some(OsStr::new(""))), None);

        let absolute = std::env::temp_dir();
        assert_eq!(
            default_base(None, Some(absolute.as_os_str()), Some(home.as_os_str())),
            Some(absolute)
        );
    }

    #[test]
    fn neither_asks_for_no_pipelines_folder() {
        assert_eq!(pipelines_override(None, None), None);
    }

    #[test]
    fn the_environment_names_the_pipelines_folder() {
        assert_eq!(
            pipelines_override(env(r"D:\pso"), None),
            Some((PathBuf::from(r"D:\pso"), PipelinesFrom::Env))
        );
    }

    #[test]
    fn the_settings_file_names_the_pipelines_folder() {
        assert_eq!(
            pipelines_override(None, Some(r"E:\larp\pipelines")),
            Some((PathBuf::from(r"E:\larp\pipelines"), PipelinesFrom::Settings))
        );
    }

    #[test]
    fn the_environment_wins_over_the_settings_file() {
        assert_eq!(
            pipelines_override(env(r"D:\pso"), Some(r"E:\larp\pipelines")),
            Some((PathBuf::from(r"D:\pso"), PipelinesFrom::Env))
        );
    }

    #[test]
    fn an_empty_environment_value_is_as_unset() {
        assert_eq!(pipelines_override(env(""), None), None);
        assert_eq!(
            pipelines_override(env(""), Some(r"E:\larp\pipelines")),
            Some((PathBuf::from(r"E:\larp\pipelines"), PipelinesFrom::Settings))
        );
    }

    #[test]
    fn default_or_nothing_in_the_settings_file_is_as_unset() {
        for nothing in ["", "   ", "default", "Default", " default ", "\"\""] {
            assert_eq!(pipelines_override(None, Some(nothing)), None, "{nothing:?}");
        }
        assert_eq!(
            pipelines_override(env(r"D:\pso"), Some("default")),
            Some((PathBuf::from(r"D:\pso"), PipelinesFrom::Env))
        );
    }

    #[test]
    fn the_settings_file_value_is_trimmed_and_unquoted() {
        assert_eq!(
            pipelines_override(None, Some("  \"E:\\my cache\\pipelines\" ")),
            Some((
                PathBuf::from(r"E:\my cache\pipelines"),
                PipelinesFrom::Settings
            ))
        );
    }

    /// cmd keeps the quotes of `set LARP_PIPELINE_CACHE_DIR="D:\my pso"` and
    /// the space before `&&`; the variable is read as the file's value is.
    #[test]
    fn the_environment_value_is_trimmed_and_unquoted() {
        for value in ["\"D:\\my pso\"", "D:\\my pso ", " \"D:\\my pso\" "] {
            assert_eq!(
                pipelines_override(env(value), None),
                Some((PathBuf::from(r"D:\my pso"), PipelinesFrom::Env)),
                "{value:?}"
            );
        }
        // Quotes alone are as unset.
        assert_eq!(pipelines_override(env("\"\""), None), None);
    }

    /// A plain, unquoted value passes through byte-identical.
    #[test]
    fn a_plain_environment_value_is_taken_as_it_is() {
        assert_eq!(
            env_path_value(OsStr::new(r"D:\pso")),
            Some(PathBuf::from(r"D:\pso"))
        );
    }

    /// cmd keeps the quotes of `set LARP_CACHE_DIR="D:\my pso"`; the value is
    /// read as `pipelines_override` reads it, and quotes alone are as unset.
    #[test]
    fn an_environment_path_value_is_trimmed_and_unquoted() {
        assert_eq!(
            env_path_value(OsStr::new("\"D:\\my pso\"")),
            Some(PathBuf::from(r"D:\my pso"))
        );
        assert_eq!(env_path_value(OsStr::new("\"\"")), None);
    }

    /// A folder of this test's own under the system's temporary folder.
    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("larp-core-config-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_cache_folder_elsewhere_is_created_and_absolute() {
        let root = scratch("made");
        let made = cache_dir_at(&root.join("a").join("pipelines"))
            .expect("a folder under the temporary folder");
        assert!(made.is_absolute());
        assert!(made.is_dir());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_cache_folder_that_cannot_be_made_is_refused() {
        let root = scratch("refused");
        std::fs::create_dir_all(&root).expect("the scratch folder");
        let file = root.join("a-file");
        std::fs::write(&file, b"").expect("the scratch file");
        assert!(cache_dir_at(&file.join("pipelines")).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_cache_folder_inside_the_source_tree_is_refused() {
        let inside = Path::new(env!("CARGO_MANIFEST_DIR")).join("pipelines-never-made");
        assert!(cache_dir_at(&inside).is_err());
        assert!(!inside.exists());
    }
}
