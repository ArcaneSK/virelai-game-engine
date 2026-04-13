/// Actions queued by Python scripts for the game loop to apply.
#[derive(Debug, Clone)]
pub enum ScriptAction {
    // Flags
    SetFlag { key: String, value: bool },

    // Inventory
    AddItem { item_id: String },
    RemoveItem { item_id: String },

    // Dialog
    StartDialog { character_id: String, start_node: String },

    // Scene
    GoToRoom { room_id: String },

    // Player
    SetPlayerPosition { x: f32, y: f32 },
    WalkPlayerTo { x: f32, y: f32 },

    // Camera
    SetCameraPosition { x: f32, y: f32 },
    SetCameraFollowSpeed { speed: f32 },

    // Audio
    PlayMusic { path: String },
    StopMusic,

    // Animation
    SetAnimationState { state_name: String },

    // Drawing
    DrawText { text: String, x: f32, y: f32, scale: f32, color: (u8, u8, u8, u8) },
    DrawRect { x: f32, y: f32, w: f32, h: f32, color: (u8, u8, u8, u8) },
    ClearDrawing,

    // Logging
    Log { message: String },
}

/// Persistent draw commands rendered at depth 890 each frame until cleared.
#[derive(Debug, Clone)]
pub enum ScriptDrawCommand {
    Text { text: String, x: f32, y: f32, scale: f32, color: (u8, u8, u8, u8) },
    Rect { x: f32, y: f32, w: f32, h: f32, color: (u8, u8, u8, u8) },
}
