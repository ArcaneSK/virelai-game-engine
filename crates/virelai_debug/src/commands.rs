use crate::perf::PerfStats;

/// Action returned from console commands for the game loop to apply.
#[derive(Debug, Clone)]
pub enum ConsoleAction {
    None,
    SetFlag { key: String, value: bool },
    AddItem { item_id: String },
    RemoveItem { item_id: String },
    Teleport { x: f32, y: f32 },
    ChangeRoom { room_id: String },
    ForceReload,
    Save { slot: usize },
    Load { slot: usize },
    ToggleOverlay { overlay_type: String },
    PyEval { code: String },
    PyExec { code: String },
}

/// Snapshot of game state for console display commands.
/// Built by the game loop each time a command executes. Plain data, no engine types.
pub struct ConsoleContext {
    pub all_flags: Vec<(String, bool)>,
    pub inventory_items: Vec<String>,
    pub room_id: String,
    pub hotspot_names: Vec<(String, String)>, // (id, display_name)
    pub player_pos: (f32, f32),
    pub perf: PerfStats,
    pub completion_candidates: Vec<String>,
}

/// List of all known command names (for tab completion and help).
pub const COMMAND_NAMES: &[&str] = &[
    "help", "flags", "flag", "inventory", "item", "teleport",
    "room", "hotspots", "stats", "reload", "save", "load", "clear", "overlay", "py",
];

/// Parse and execute a console command string.
/// Returns output lines to display and an action for the game loop.
pub fn execute_command(input: &str, ctx: &ConsoleContext) -> (Vec<String>, ConsoleAction) {
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.is_empty() {
        return (vec![], ConsoleAction::None);
    }

    match parts[0] {
        "help" => cmd_help(),
        "flags" => cmd_flags(ctx),
        "flag" => cmd_flag(&parts[1..], ctx),
        "inventory" => cmd_inventory(ctx),
        "item" => cmd_item(&parts[1..]),
        "teleport" => cmd_teleport(&parts[1..]),
        "room" => cmd_room(&parts[1..], ctx),
        "hotspots" => cmd_hotspots(ctx),
        "stats" => cmd_stats(ctx),
        "reload" => (vec!["Reloading assets...".to_string()], ConsoleAction::ForceReload),
        "save" => cmd_save(&parts[1..]),
        "load" => cmd_load(&parts[1..]),
        "clear" => (vec![], ConsoleAction::None),
        "overlay" => cmd_overlay(&parts[1..]),
        "py" => cmd_py(&parts[1..]),
        other => (
            vec![format!("Unknown command: '{}'. Type 'help' for a list.", other)],
            ConsoleAction::None,
        ),
    }
}

fn cmd_help() -> (Vec<String>, ConsoleAction) {
    let lines = vec![
        "Available commands:".to_string(),
        "  help           - Show this help".to_string(),
        "  flags          - List all game flags".to_string(),
        "  flag get <n>   - Get a flag value".to_string(),
        "  flag set <n> <bool> - Set a flag".to_string(),
        "  inventory      - List inventory items".to_string(),
        "  item add <id>  - Add item to inventory".to_string(),
        "  item remove <id> - Remove item".to_string(),
        "  teleport <x> <y> - Move player".to_string(),
        "  room           - Show current room".to_string(),
        "  room goto <id> - Change room".to_string(),
        "  hotspots       - List room hotspots".to_string(),
        "  stats          - Show perf stats".to_string(),
        "  reload         - Force asset reload".to_string(),
        "  save <slot>    - Save to slot".to_string(),
        "  load <slot>    - Load from slot".to_string(),
        "  overlay <type> - Toggle overlay layer".to_string(),
        "  py <expr>      - Evaluate Python expression".to_string(),
        "  py exec <code> - Execute Python statement(s)".to_string(),
        "  clear          - Clear console output".to_string(),
    ];
    (lines, ConsoleAction::None)
}

fn cmd_flags(ctx: &ConsoleContext) -> (Vec<String>, ConsoleAction) {
    let mut lines = vec!["Game flags:".to_string()];
    for (name, value) in &ctx.all_flags {
        lines.push(format!("  {} = {}", name, value));
    }
    if ctx.all_flags.is_empty() {
        lines.push("  (none)".to_string());
    }
    (lines, ConsoleAction::None)
}

fn cmd_flag(args: &[&str], ctx: &ConsoleContext) -> (Vec<String>, ConsoleAction) {
    if args.is_empty() {
        return (vec!["Usage: flag get <name> | flag set <name> <true|false>".to_string()], ConsoleAction::None);
    }
    match args[0] {
        "get" => {
            if args.len() < 2 {
                return (vec!["Usage: flag get <name>".to_string()], ConsoleAction::None);
            }
            let name = args[1];
            if let Some((_, val)) = ctx.all_flags.iter().find(|(k, _)| k == name) {
                (vec![format!("{} = {}", name, val)], ConsoleAction::None)
            } else {
                (vec![format!("Flag '{}' not found", name)], ConsoleAction::None)
            }
        }
        "set" => {
            if args.len() < 3 {
                return (vec!["Usage: flag set <name> <true|false>".to_string()], ConsoleAction::None);
            }
            let key = args[1].to_string();
            match args[2].parse::<bool>() {
                Ok(value) => (
                    vec![format!("Set {} = {}", key, value)],
                    ConsoleAction::SetFlag { key, value },
                ),
                Err(_) => (
                    vec!["Usage: flag set <name> <true|false>".to_string()],
                    ConsoleAction::None,
                ),
            }
        }
        _ => (vec!["Usage: flag get <name> | flag set <name> <true|false>".to_string()], ConsoleAction::None),
    }
}

fn cmd_inventory(ctx: &ConsoleContext) -> (Vec<String>, ConsoleAction) {
    let mut lines = vec!["Inventory:".to_string()];
    for item in &ctx.inventory_items {
        lines.push(format!("  {}", item));
    }
    if ctx.inventory_items.is_empty() {
        lines.push("  (empty)".to_string());
    }
    (lines, ConsoleAction::None)
}

fn cmd_item(args: &[&str]) -> (Vec<String>, ConsoleAction) {
    if args.len() < 2 {
        return (vec!["Usage: item add <id> | item remove <id>".to_string()], ConsoleAction::None);
    }
    match args[0] {
        "add" => {
            let item_id = args[1].to_string();
            (
                vec![format!("Added item: {}", item_id)],
                ConsoleAction::AddItem { item_id },
            )
        }
        "remove" => {
            let item_id = args[1].to_string();
            (
                vec![format!("Removed item: {}", item_id)],
                ConsoleAction::RemoveItem { item_id },
            )
        }
        _ => (vec!["Usage: item add <id> | item remove <id>".to_string()], ConsoleAction::None),
    }
}

fn cmd_teleport(args: &[&str]) -> (Vec<String>, ConsoleAction) {
    if args.len() < 2 {
        return (vec!["Usage: teleport <x> <y>".to_string()], ConsoleAction::None);
    }
    match (args[0].parse::<f32>(), args[1].parse::<f32>()) {
        (Ok(x), Ok(y)) => (
            vec![format!("Teleporting to ({}, {})", x, y)],
            ConsoleAction::Teleport { x, y },
        ),
        _ => (vec!["Usage: teleport <x> <y>".to_string()], ConsoleAction::None),
    }
}

fn cmd_room(args: &[&str], ctx: &ConsoleContext) -> (Vec<String>, ConsoleAction) {
    if args.is_empty() {
        return (vec![format!("Current room: {}", ctx.room_id)], ConsoleAction::None);
    }
    match args[0] {
        "goto" => {
            if args.len() < 2 {
                return (vec!["Usage: room goto <room_id>".to_string()], ConsoleAction::None);
            }
            let room_id = args[1].to_string();
            (
                vec![format!("Changing to room: {}", room_id)],
                ConsoleAction::ChangeRoom { room_id },
            )
        }
        _ => (vec!["Usage: room | room goto <room_id>".to_string()], ConsoleAction::None),
    }
}

fn cmd_hotspots(ctx: &ConsoleContext) -> (Vec<String>, ConsoleAction) {
    let mut lines = vec!["Hotspots:".to_string()];
    for (id, name) in &ctx.hotspot_names {
        lines.push(format!("  [{}] {}", id, name));
    }
    if ctx.hotspot_names.is_empty() {
        lines.push("  (none)".to_string());
    }
    (lines, ConsoleAction::None)
}

fn cmd_stats(ctx: &ConsoleContext) -> (Vec<String>, ConsoleAction) {
    let lines = vec![
        format!("FPS: {:.1}", ctx.perf.fps),
        format!("Frame time: {:.2}ms", ctx.perf.frame_time_ms),
        format!("Draw calls: {}", ctx.perf.draw_calls),
        format!("Textures: {}", ctx.perf.texture_count),
        format!("Player: ({:.0}, {:.0})", ctx.player_pos.0, ctx.player_pos.1),
    ];
    (lines, ConsoleAction::None)
}

fn cmd_save(args: &[&str]) -> (Vec<String>, ConsoleAction) {
    if args.is_empty() {
        return (vec!["Usage: save <slot>".to_string()], ConsoleAction::None);
    }
    match args[0].parse::<usize>() {
        Ok(slot) => (
            vec![format!("Saving to slot {}...", slot)],
            ConsoleAction::Save { slot },
        ),
        Err(_) => (vec!["Usage: save <slot>".to_string()], ConsoleAction::None),
    }
}

fn cmd_load(args: &[&str]) -> (Vec<String>, ConsoleAction) {
    if args.is_empty() {
        return (vec!["Usage: load <slot>".to_string()], ConsoleAction::None);
    }
    match args[0].parse::<usize>() {
        Ok(slot) => (
            vec![format!("Loading slot {}...", slot)],
            ConsoleAction::Load { slot },
        ),
        Err(_) => (vec!["Usage: load <slot>".to_string()], ConsoleAction::None),
    }
}

fn cmd_overlay(args: &[&str]) -> (Vec<String>, ConsoleAction) {
    if args.is_empty() {
        return (vec!["Usage: overlay <hotspots|walkgrid|walkareas|exits|perf|player>".to_string()], ConsoleAction::None);
    }
    let overlay_type = args[0].to_string();
    (
        vec![format!("Toggling overlay: {}", overlay_type)],
        ConsoleAction::ToggleOverlay { overlay_type },
    )
}

fn cmd_py(args: &[&str]) -> (Vec<String>, ConsoleAction) {
    if args.is_empty() {
        return (
            vec![
                "Usage: py <expression>     - Evaluate a Python expression".to_string(),
                "       py exec <statement> - Execute Python statement(s)".to_string(),
            ],
            ConsoleAction::None,
        );
    }

    if args[0] == "exec" {
        if args.len() < 2 {
            return (
                vec!["Usage: py exec <statement>".to_string()],
                ConsoleAction::None,
            );
        }
        let code = args[1..].join(" ");
        (
            vec![format!("Executing: {}", code)],
            ConsoleAction::PyExec { code },
        )
    } else {
        let code = args.join(" ");
        (
            vec![format!("Evaluating: {}", code)],
            ConsoleAction::PyEval { code },
        )
    }
}
