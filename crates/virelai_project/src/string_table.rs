use std::collections::HashMap;
use std::path::Path;

/// A string table for a single locale, loaded from a TOML file.
/// Nested TOML tables are flattened to dotted keys:
///   [dialog.innkeeper] greeting = "Hello" -> "dialog.innkeeper.greeting" = "Hello"
pub struct StringTable {
    locale: String,
    entries: HashMap<String, String>,
}

impl StringTable {
    /// Load a string table from `<locale_dir>/<locale_name>.toml`.
    pub fn load(locale_dir: &Path, locale_name: &str) -> Result<Self, String> {
        let path = locale_dir.join(format!("{locale_name}.toml"));
        let contents = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        Self::from_toml_str(locale_name, &contents)
    }

    /// Load from raw bytes (for vpak loading).
    pub fn load_from_bytes(locale_name: &str, data: &[u8]) -> Result<Self, String> {
        let contents = std::str::from_utf8(data)
            .map_err(|e| format!("Invalid UTF-8 in locale {locale_name}: {e}"))?;
        Self::from_toml_str(locale_name, contents)
    }

    /// Parse a TOML string into a StringTable, flattening nested tables to dotted keys.
    fn from_toml_str(locale_name: &str, toml_str: &str) -> Result<Self, String> {
        let value: toml::Value = toml::from_str(toml_str)
            .map_err(|e| format!("Failed to parse locale {locale_name}: {e}"))?;
        let mut entries = HashMap::new();
        Self::flatten(&value, "", &mut entries);
        Ok(Self {
            locale: locale_name.to_string(),
            entries,
        })
    }

    /// Recursively flatten a TOML Value tree into dotted-key string entries.
    fn flatten(value: &toml::Value, prefix: &str, entries: &mut HashMap<String, String>) {
        match value {
            toml::Value::Table(table) => {
                for (key, val) in table {
                    let full_key = if prefix.is_empty() {
                        key.clone()
                    } else {
                        format!("{prefix}.{key}")
                    };
                    Self::flatten(val, &full_key, entries);
                }
            }
            toml::Value::String(s) => {
                entries.insert(prefix.to_string(), s.clone());
            }
            // Non-string leaf values are ignored (localization is strings only)
            _ => {}
        }
    }

    /// Look up a translation by dotted key.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(|s| s.as_str())
    }

    /// Look up a translation, returning fallback if not found.
    pub fn get_or<'a>(&'a self, key: &str, fallback: &'a str) -> &'a str {
        self.entries.get(key).map(|s| s.as_str()).unwrap_or(fallback)
    }

    /// Iterate over all keys in the string table.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(|s| s.as_str())
    }

    /// Which locale this table is for.
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// Number of entries in the table.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the table is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const SAMPLE_TOML: &str = r#"
[dialog.innkeeper]
greeting = "Welcome to the tavern, stranger!"
farewell = "Safe travels!"

[item]
rusty_key.name = "Rusty Key"
rusty_key.description = "An old, rusty key."

[ui]
inventory = "Inventory"
save = "Save"
"#;

    #[test]
    fn load_from_toml_string() {
        let table = StringTable::from_toml_str("en", SAMPLE_TOML).unwrap();
        assert_eq!(table.locale(), "en");
        assert_eq!(table.len(), 6);
    }

    #[test]
    fn get_existing_key() {
        let table = StringTable::from_toml_str("en", SAMPLE_TOML).unwrap();
        assert_eq!(table.get("dialog.innkeeper.greeting"), Some("Welcome to the tavern, stranger!"));
        assert_eq!(table.get("ui.save"), Some("Save"));
    }

    #[test]
    fn get_missing_key_returns_none() {
        let table = StringTable::from_toml_str("en", SAMPLE_TOML).unwrap();
        assert_eq!(table.get("dialog.innkeeper.nonexistent"), None);
    }

    #[test]
    fn get_or_with_fallback() {
        let table = StringTable::from_toml_str("en", SAMPLE_TOML).unwrap();
        assert_eq!(table.get_or("ui.inventory", "default"), "Inventory");
        assert_eq!(table.get_or("ui.missing", "default"), "default");
    }

    #[test]
    fn load_from_bytes() {
        let data = SAMPLE_TOML.as_bytes();
        let table = StringTable::load_from_bytes("en", data).unwrap();
        assert_eq!(table.get("dialog.innkeeper.farewell"), Some("Safe travels!"));
    }

    #[test]
    fn keys_returns_all_keys() {
        let table = StringTable::from_toml_str("en", SAMPLE_TOML).unwrap();
        let mut keys: Vec<&str> = table.keys().collect();
        keys.sort();
        assert_eq!(keys, vec![
            "dialog.innkeeper.farewell",
            "dialog.innkeeper.greeting",
            "item.rusty_key.description",
            "item.rusty_key.name",
            "ui.inventory",
            "ui.save",
        ]);
    }

    #[test]
    fn load_from_file() {
        let dir = std::env::temp_dir().join("virelai_string_table_test");
        let _ = fs::create_dir_all(&dir);
        fs::write(dir.join("fr.toml"), r#"
[ui]
inventory = "Inventaire"
save = "Sauvegarder"
"#).unwrap();
        let table = StringTable::load(&dir, "fr").unwrap();
        assert_eq!(table.locale(), "fr");
        assert_eq!(table.get("ui.inventory"), Some("Inventaire"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn nested_dotted_keys_flattened_correctly() {
        let toml_str = r#"
[a.b]
c = "value1"
[a]
d = "value2"
"#;
        let table = StringTable::from_toml_str("test", toml_str).unwrap();
        assert_eq!(table.get("a.b.c"), Some("value1"));
        assert_eq!(table.get("a.d"), Some("value2"));
    }
}
