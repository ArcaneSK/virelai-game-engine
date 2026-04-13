from virelai import ctx, on_event

@on_event("room.enter")
def on_room_enter(event):
    room_id = event.get("room_id", "unknown")
    ctx.log(f"Entered room: {room_id}")

@on_event("hotspot.interact")
def on_hotspot(event):
    hotspot_id = event.get("hotspot_id", "")
    if hotspot_id == "locked_chest":
        if ctx.inventory.has("rusty_key"):
            ctx.flags.set("chest_opened", True)
            ctx.inventory.remove("rusty_key")
            ctx.draw.text("The chest creaks open!", 400, 300, 2.0, (255, 255, 200, 255))
        else:
            ctx.draw.text("It's locked.", 400, 300, 2.0, (255, 200, 200, 255))
