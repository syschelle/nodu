use nodu_core::{Endpoint, Service};
use serde::{Deserialize, Serialize};
use std::{env, fs, io, io::Write, path::{Path, PathBuf}};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    German,
    English,
}

impl Language {
    pub fn text(self, de: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::German => de,
            Self::English => en,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub nodu_host: String,
    pub dimse_host: String,
    pub keycloak_host: String,
    pub language: Language,
    pub dark: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            nodu_host: String::new(),
            dimse_host: String::new(),
            keycloak_host: String::new(),
            language: Language::German,
            dark: true,
        }
    }
}

impl Settings {
    pub fn endpoints(&self) -> [(&'static str, &str, Service); 3] {
        [
            ("nodu", &self.nodu_host, Service::Nodu),
            ("DIMSE", &self.dimse_host, Service::Dimse),
            ("Keycloak", &self.keycloak_host, Service::Keycloak),
        ]
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        for (name, value, service) in self.endpoints() {
            if Endpoint::parse(value, service).is_err() {
                return Err(name);
            }
        }
        Ok(())
    }
}

pub fn config_path() -> io::Result<PathBuf> {
    let root = if cfg!(target_os = "windows") {
        env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
    } else {
        env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    };
    root.filter(|path| path.is_absolute())
        .map(|path| path.join("nodu").join("settings.json"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "User configuration directory unavailable"))
}

pub fn load(path: &Path) -> io::Result<Settings> {
    let data = match fs::read(path) {
        Ok(data) => data,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Settings::default()),
        Err(error) => return Err(error),
    };
    let settings: Settings = serde_json::from_slice(&data).map_err(io::Error::other)?;
    settings.validate().map_err(|name| io::Error::new(io::ErrorKind::InvalidData, name))?;
    Ok(settings)
}

pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    settings.validate().map_err(|name| io::Error::new(io::ErrorKind::InvalidInput, name))?;
    let directory = path.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Missing parent directory"))?;
    fs::create_dir_all(directory)?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    serde_json::to_writer_pretty(temporary.as_file_mut(), settings).map_err(io::Error::other)?;
    temporary.write_all(b"\n")?;
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_settings() -> Settings {
        Settings {
            nodu_host: "nodu.example.org".into(),
            dimse_host: "192.0.2.1:11112".into(),
            keycloak_host: "[2001:db8::1]:8443".into(),
            ..Settings::default()
        }
    }

    #[test]
    fn round_trip_and_replace() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        assert_eq!(load(&path).unwrap(), Settings::default());
        let mut settings = valid_settings();
        save(&path, &settings).unwrap();
        assert_eq!(load(&path).unwrap(), settings);
        settings.dark = false;
        settings.language = Language::English;
        save(&path, &settings).unwrap();
        assert_eq!(load(&path).unwrap(), settings);
    }

    #[test]
    fn invalid_config_does_not_replace_valid_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        let mut settings = valid_settings();
        save(&path, &settings).unwrap();
        let previous = fs::read(&path).unwrap();
        settings.nodu_host = "https://nodu.example.org".into();
        assert!(save(&path, &settings).is_err());
        assert_eq!(fs::read(&path).unwrap(), previous);
    }

    #[test]
    fn malformed_file_is_reported() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        fs::write(&path, b"not-json").unwrap();
        assert!(load(&path).is_err());
    }
}
