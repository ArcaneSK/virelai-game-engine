use virelai_script::decorators::HandlerRegistry;

#[test]
fn register_and_list_handlers() {
    let mut reg = HandlerRegistry::new();
    reg.register("hotspot.interact", "scripts/door.py", "handle_door");
    reg.register("room.enter", "scripts/tavern.py", "on_enter");
    let handlers = reg.list_handlers();
    assert_eq!(handlers.len(), 2);
}

#[test]
fn multiple_handlers_same_event() {
    let mut reg = HandlerRegistry::new();
    reg.register("hotspot.interact", "scripts/door.py", "handle_door");
    reg.register("hotspot.interact", "scripts/chest.py", "handle_chest");
    let handlers = reg.handlers_for("hotspot.interact");
    assert_eq!(handlers.len(), 2);
}

#[test]
fn unregister_by_script() {
    let mut reg = HandlerRegistry::new();
    reg.register("hotspot.interact", "scripts/door.py", "handle_door");
    reg.register("room.enter", "scripts/door.py", "on_enter");
    reg.register("room.enter", "scripts/tavern.py", "on_tavern");
    let removed = reg.unregister_by_script("scripts/door.py");
    assert_eq!(removed, 2);
    assert_eq!(reg.handlers_for("hotspot.interact").len(), 0);
    assert_eq!(reg.handlers_for("room.enter").len(), 1);
}

#[test]
fn handler_count_for_script() {
    let mut reg = HandlerRegistry::new();
    reg.register("hotspot.interact", "scripts/door.py", "h1");
    reg.register("room.enter", "scripts/door.py", "h2");
    reg.register("room.enter", "scripts/tavern.py", "h3");
    assert_eq!(reg.handler_count_for_script("scripts/door.py"), 2);
    assert_eq!(reg.handler_count_for_script("scripts/tavern.py"), 1);
    assert_eq!(reg.handler_count_for_script("scripts/unknown.py"), 0);
}
