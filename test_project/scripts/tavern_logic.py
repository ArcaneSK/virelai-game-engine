from virelai import ctx, on_event

@on_event("room.enter")
def tavern_intro(event):
    if event.get("room_id") == "tavern" and not ctx.flags.get("tavern_visited"):
        ctx.dialog.start("innkeeper", "greeting")
        ctx.flags.set("tavern_visited", True)
