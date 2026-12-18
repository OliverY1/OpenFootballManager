class_name TacticsPitchPreview
extends Control

## Visual 2D vertical formation pitch shown on the Tactics screen.
## Displays the 11 formation slots, assigned player surnames, and tactical roles.

var slots: Array = []
var squad_map: Dictionary = {}
var club_color := Color("#1B4D89")
var accent_color := Color("#E8F1FA")
var selected_slot_index: int = -1

signal slot_clicked(slot_index: int)


func _ready() -> void:
	custom_minimum_size = Vector2(360, 480)


func update_data(new_slots: Array, squad_players: Array, prim_hex: String, sec_hex: String) -> void:
	slots = new_slots
	squad_map.clear()
	for p in squad_players:
		squad_map[p["id"]] = p
	club_color = Color(prim_hex)
	accent_color = Color(sec_hex)
	queue_redraw()


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		var click: Vector2 = event.position
		for i in range(slots.size()):
			var pos := _slot_to_screen(slots[i])
			if pos.distance_to(click) <= 24.0:
				selected_slot_index = i
				slot_clicked.emit(i)
				queue_redraw()
				break


func _slot_to_screen(slot: Dictionary) -> Vector2:
	var pad := 24.0
	var w := size.x - pad * 2.0
	var h := size.y - pad * 2.0
	# Vertical tactical pitch: bottom = own goal (base_x=0), top = opponent goal (base_x=1)
	var sx: float = pad + float(slot.get("base_y", 0.5)) * w
	var sy: float = pad + (1.0 - float(slot.get("base_x", 0.5))) * h
	return Vector2(sx, sy)


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color("#133D22"))
	var pad := 16.0
	var rect := Rect2(Vector2(pad, pad), size - Vector2(pad * 2.0, pad * 2.0))
	var stripes := 10
	var sh := rect.size.y / float(stripes)
	for i in range(stripes):
		var c := Color("#1E6B38") if (i % 2 == 0) else Color("#23783F")
		draw_rect(Rect2(Vector2(rect.position.x, rect.position.y + i * sh), Vector2(rect.size.x, sh + 1.0)), c)

	var lc := Color(1, 1, 1, 0.72)
	draw_rect(rect, lc, false, 1.8)
	var mid_y := rect.position.y + rect.size.y * 0.5
	draw_line(Vector2(rect.position.x, mid_y), Vector2(rect.end.x, mid_y), lc, 1.6)
	draw_arc(Vector2(rect.position.x + rect.size.x * 0.5, mid_y), rect.size.x * 0.14, 0.0, TAU, 32, lc, 1.5)

	# Penalty boxes (top & bottom)
	var pen_w := rect.size.x * 0.56
	var pen_h := rect.size.y * 0.15
	draw_rect(Rect2(Vector2(rect.position.x + (rect.size.x - pen_w) * 0.5, rect.position.y), Vector2(pen_w, pen_h)), lc, false, 1.6)
	draw_rect(Rect2(Vector2(rect.position.x + (rect.size.x - pen_w) * 0.5, rect.end.y - pen_h), Vector2(pen_w, pen_h)), lc, false, 1.6)

	var font := ThemeDB.fallback_font
	for i in range(slots.size()):
		var s: Dictionary = slots[i]
		var pos := _slot_to_screen(s)
		var r := 17.0
		draw_circle(pos + Vector2(1.5, 2.5), r, Color(0, 0, 0, 0.35))
		draw_circle(pos, r, club_color)
		var ring := Color("#FACC15") if i == selected_slot_index else Color.WHITE
		draw_arc(pos, r, 0.0, TAU, 24, ring, 2.5 if i == selected_slot_index else 1.5, true)

		var lbl: String = str(s.get("label", ""))
		var lw := font.get_string_size(lbl, HORIZONTAL_ALIGNMENT_CENTER, -1, 11).x
		draw_string(font, pos + Vector2(-lw * 0.5, 4.0), lbl, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, accent_color)

		var pid = s.get("player_id", null)
		var pname := "Unassigned"
		if pid != null and squad_map.has(pid):
			var full: String = squad_map[pid]["name"]
			var parts := full.split(" ")
			pname = parts[parts.size() - 1]
		var nw := font.get_string_size(pname, HORIZONTAL_ALIGNMENT_CENTER, -1, 11).x
		draw_rect(Rect2(pos + Vector2(-nw * 0.5 - 4, r + 3), Vector2(nw + 8, 15)), Color(0.05, 0.08, 0.14, 0.85), true)
		draw_string(font, pos + Vector2(-nw * 0.5, r + 14), pname, HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color.WHITE)
