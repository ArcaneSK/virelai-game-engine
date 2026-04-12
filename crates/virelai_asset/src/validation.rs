use std::collections::HashSet;

/// Severity of a validation finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

/// A single validation error or warning.
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub severity: Severity,
    pub message: String,
    pub source_file: String,
}

/// Validate cross-references between project data.
///
/// Takes sets of known IDs (extracted from loaded data) and reference lists
/// (tuples of source_file, target_id). Returns a list of validation errors.
///
/// Parameters:
/// - `known_rooms` -- set of loaded room IDs
/// - `known_dialogs` -- set of loaded dialog character IDs
/// - `known_items` -- set of loaded item IDs
/// - `exit_targets` -- (source_room, target_room) pairs from room exit definitions
/// - `dialog_refs` -- (source_room, character_id) pairs from room dialog_ref hotspots
/// - `pickup_refs` -- (source_room, item_id) pairs from room pickup_item hotspots
/// - `use_on_refs` -- (item_id, hotspot_id) pairs from item use_on definitions
/// - `known_hotspots` -- set of all hotspot IDs across all rooms (for use_on validation)
/// - `asset_files` -- list of (relative_path, absolute_path) for all cataloged assets to verify on disk
#[allow(clippy::too_many_arguments)]
pub fn validate(
    known_rooms: &HashSet<String>,
    known_dialogs: &HashSet<String>,
    known_items: &HashSet<String>,
    exit_targets: &[(String, String)],
    dialog_refs: &[(String, String)],
    pickup_refs: &[(String, String)],
    use_on_refs: &[(String, String)],
    known_hotspots: &HashSet<String>,
    asset_files: &[(String, std::path::PathBuf)],
) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    // Check exit targets reference known rooms
    for (source, target) in exit_targets {
        if !known_rooms.contains(target) {
            errors.push(ValidationError {
                severity: Severity::Error,
                message: format!("Exit target room '{}' not found", target),
                source_file: source.clone(),
            });
        }
    }

    // Check dialog references
    for (source, character_id) in dialog_refs {
        if !known_dialogs.contains(character_id) {
            errors.push(ValidationError {
                severity: Severity::Error,
                message: format!("Dialog reference '{}' not found", character_id),
                source_file: source.clone(),
            });
        }
    }

    // Check pickup item references
    for (source, item_id) in pickup_refs {
        if !known_items.contains(item_id) {
            errors.push(ValidationError {
                severity: Severity::Error,
                message: format!("Pickup item '{}' not found", item_id),
                source_file: source.clone(),
            });
        }
    }

    // Check use_on hotspot references: verify hotspot_id exists in some room's hotspot list
    for (item_id, hotspot_id) in use_on_refs {
        if !known_hotspots.contains(hotspot_id) {
            errors.push(ValidationError {
                severity: Severity::Error,
                message: format!(
                    "Item '{}' has use_on target hotspot '{}' which does not exist in any room",
                    item_id, hotspot_id
                ),
                source_file: item_id.clone(),
            });
        }
    }

    // Check file existence for all cataloged asset entries
    for (relative_path, absolute_path) in asset_files {
        if !absolute_path.is_file() {
            errors.push(ValidationError {
                severity: Severity::Error,
                message: format!("Referenced asset file does not exist on disk: {}", relative_path),
                source_file: relative_path.clone(),
            });
        }
    }

    errors
}
