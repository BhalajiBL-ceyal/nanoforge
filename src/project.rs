// project.rs — Arduino project structure management.
// Enforces the required <name>/<name>.ino layout for Arduino CLI.

use std::fs;
use std::path::{Path, PathBuf};

/// Default sketch template for Nano 33 BLE Sense Rev2.
const DEFAULT_SKETCH: &str = r#"// NanoForge — Arduino Nano 33 BLE Sense Rev2

void setup() {
    Serial.begin(115200);
    while (!Serial);

    Serial.println("Hello from Nano 33 BLE Sense Rev2!");
    pinMode(LED_BUILTIN, OUTPUT);
}

void loop() {
    digitalWrite(LED_BUILTIN, HIGH);
    Serial.println("LED ON");
    delay(1000);

    digitalWrite(LED_BUILTIN, LOW);
    Serial.println("LED OFF");
    delay(1000);
}
"#;

// ── Project ──────────────────────────────────────────────────────────────────

/// Represents an Arduino project with enforced directory structure.
#[derive(Clone, Debug)]
pub struct Project {
    pub name: String,
    pub dir: PathBuf,
    pub ino_path: PathBuf,
}

impl Project {
    /// Create a new project in the Documents folder.
    pub fn create_new(name: &str) -> Result<Self, String> {
        let dir = documents_dir().join(name);
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Cannot create {}: {}", dir.display(), e))?;

        let ino_path = dir.join(format!("{}.ino", name));
        fs::write(&ino_path, DEFAULT_SKETCH)
            .map_err(|e| format!("Cannot write {}: {}", ino_path.display(), e))?;

        Ok(Self {
            name: name.to_string(),
            dir,
            ino_path,
        })
    }

    /// Open an existing project from a .ino file path.
    /// Auto-fixes name mismatches between directory and file.
    pub fn from_ino_path(path: &Path) -> Result<(Self, Option<String>), String> {
        if !path.exists() {
            return Err(format!("File not found: {}", path.display()));
        }

        let file_stem = path
            .file_stem()
            .ok_or("Invalid file name")?
            .to_string_lossy()
            .to_string();

        let dir = path
            .parent()
            .ok_or("No parent directory")?
            .to_path_buf();

        let dir_name = dir
            .file_name()
            .ok_or("No directory name")?
            .to_string_lossy()
            .to_string();

        // Check if structure is correct
        if file_stem == dir_name {
            return Ok((
                Self {
                    name: file_stem,
                    dir,
                    ino_path: path.to_path_buf(),
                },
                None,
            ));
        }

        // Auto-fix: rename .ino file to match directory name
        let correct_path = dir.join(format!("{}.ino", dir_name));
        if !correct_path.exists() {
            fs::rename(path, &correct_path)
                .map_err(|e| format!("Cannot rename: {}", e))?;
            return Ok((
                Self {
                    name: dir_name.clone(),
                    dir,
                    ino_path: correct_path,
                },
                Some(format!(
                    "Sketch structure corrected: renamed to {}.ino",
                    dir_name
                )),
            ));
        }

        // Both file and correct file exist — use the directory name version
        Ok((
            Self {
                name: dir_name,
                dir,
                ino_path: correct_path,
            },
            Some("Using sketch matching directory name".to_string()),
        ))
    }

    /// The path to pass to `arduino-cli compile` (always the folder).
    #[allow(dead_code)]
    pub fn compile_path(&self) -> &Path {
        &self.dir
    }

    /// Verify and fix the project structure. Returns a message if fixed.
    pub fn ensure_structure(&mut self) -> Result<Option<String>, String> {
        if !self.dir.exists() {
            fs::create_dir_all(&self.dir)
                .map_err(|e| format!("Missing project folder: {} ({})", self.dir.display(), e))?;
        }
        if !self.dir.is_dir() {
            return Err(format!("Project path is not a folder: {}", self.dir.display()));
        }

        let dir_name = self
            .dir
            .file_name()
            .ok_or_else(|| format!("Invalid project folder: {}", self.dir.display()))?
            .to_string_lossy()
            .to_string();

        let file_stem = self
            .ino_path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let new_path = self.dir.join(format!("{}.ino", dir_name));

        if dir_name == file_stem && self.ino_path == new_path && self.ino_path.exists() {
            return Ok(None);
        }

        if new_path.exists() {
            self.ino_path = new_path;
            self.name = dir_name.clone();
            return Ok(Some("Using sketch matching directory name".to_string()));
        }

        if self.ino_path.exists() {
            fs::rename(&self.ino_path, &new_path)
                .map_err(|e| format!("Cannot rename sketch to {}: {}", new_path.display(), e))?;
            self.ino_path = new_path;
            self.name = dir_name.clone();
            return Ok(Some(format!(
                "Sketch structure corrected: renamed to {}.ino",
                dir_name
            )));
        }

        self.ino_path = new_path.clone();
        self.name = dir_name;
        Ok(Some(format!(
            "Missing sketch recreated: {}",
            new_path.display()
        )))
    }
}

// ── File operations ──────────────────────────────────────────────────────────

pub fn default_sketch() -> String {
    DEFAULT_SKETCH.to_string()
}

pub fn open_sketch(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("Cannot read {}: {}", path.display(), e))
}

pub fn save_sketch(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create dir: {}", e))?;
    }
    fs::write(path, content).map_err(|e| format!("Cannot write {}: {}", path.display(), e))
}

/// Open the project folder in the system file explorer.
pub fn open_in_explorer(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer")
            .arg(path)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open")
            .arg(path)
            .spawn();
    }
}

// ── Utility ──────────────────────────────────────────────────────────────────

/// Get the user's Documents directory (cross-platform).
pub fn documents_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let path = PathBuf::from(profile).join("Documents");
            if path.exists() {
                return path;
            }
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let path = PathBuf::from(home).join("Documents");
        if path.exists() {
            return path;
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}
