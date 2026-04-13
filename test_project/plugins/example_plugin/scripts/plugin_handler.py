from virelai import ctx, on_event

@on_event("room.enter")
def plugin_room_enter(event):
    ctx.log(f"[example_plugin] Room entered: {event.get('room_id', 'unknown')}")
