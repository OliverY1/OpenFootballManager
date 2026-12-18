class_name PitchRenderer
extends Control

## Live 2D top-down football pitch renderer for Open Football Manager.
## Purely visual presentation layer — receives authoritative snapshots from Rust `ofm-match`
## and renders smooth 60 FPS interpolated 22-player + 3D-ball motion.

const PITCH_L := 105.0
const PITCH_W := 68.0
const GOAL_W := 7.32
const PEN_L := 16.5
const PEN_W := 40.32
const SIX_L := 5.5
const SIX_W := 18.32
const CENTER_R := 9.15

var home_primary := Color("#1B4D89")
var home_secondary := Color("#E8F1FA")
var away_primary := Color("#C82333")
var away_secondary := Color("#FFD166")

var show_names: bool = true
var show_stamina: bool = true
var show_tactical_lines: bool = false
var zoom_level: float = 1.0 # 1.0 = full pitch, 1.4 = tactical, 1.9 = close

var _prev_snapshot: Dictionary = {}
var _curr_snapshot: Dictionary = {}
var _interp_t: float = 1.0
var _interp_duration: float = 0.12

var _cam_center_world := Vector2(PITCH_L * 0.5, PITCH_W * 0.5)
var _ball_trail: Array[Vector2] = []
var _goal_banner_timer: float = 0.0
var _goal_banner_text: String = ""


func _ready() -> void:
	clip_contents = true
	custom_minimum_size = Vector2(720, 460)


func set_team_colors(h_prim: String, h_sec: String, a_prim: String, a_sec: String) -> void:
	home_primary = Color(h_prim)
	home_secondary = Color(h_sec)
	away_primary = Color(a_prim)
	away_secondary = Color(a_sec)
	# Ensure away team is visually distinguishable if kits are too similar
	if _color_dist(home_primary, away_primary) < 0.35:
		away_primary = away_secondary
		away_secondary = Color("#111827")
	queue_redraw()


func push_snapshot(snap: Dictionary, step_duration_sec: float = 0.10) -> void:
	if _curr_snapshot.is_empty():
		_prev_snapshot = snap
	else:
		_prev_snapshot = _curr_snapshot
	_curr_snapshot = snap
	_interp_t = 0.0
	_interp_duration = max(0.03, step_duration_sec)

	var ball: Dictionary = snap.get("ball", {})
	if not ball.is_empty():
		var bp := Vector2(float(ball.get("x", 52.5)), float(ball.get("y", 34.0)))
		_ball_trail.append(bp)
		if _ball_trail.size() > 14:
			_ball_trail.pop_front()

	var events: Array = snap.get("new_events", [])
	for ev in events:
		if typeof(ev) == TYPE_DICTIONARY:
			var kind = ev.get("kind", null)
			if typeof(kind) == TYPE_DICTIONARY and kind.has("Goal"):
				_goal_banner_timer = 2.6
				_goal_banner_text = str(ev.get("commentary", "GOAL!"))

	queue_redraw()


func _process(delta: float) -> void:
	var dirty := false
	if _interp_t < 1.0:
		_interp_t = min(1.0, _interp_t + delta / _interp_duration)
		dirty = true

	if _goal_banner_timer > 0.0:
		_goal_banner_timer = max(0.0, _goal_banner_timer - delta)
		dirty = true

	# Smoothly track ball when zoomed in
	if not _curr_snapshot.is_empty():
		var target_cam := Vector2(PITCH_L * 0.5, PITCH_W * 0.5)
		if zoom_level > 1.05:
			var b := _get_interp_ball()
			target_cam = Vector2(b.x, b.y)
		var next_cam := _cam_center_world.lerp(target_cam, min(1.0, delta * 5.0))
		if next_cam.distance_to(_cam_center_world) > 0.01:
			_cam_center_world = next_cam
			dirty = true

	if dirty:
		queue_redraw()


func _get_world_transform() -> Dictionary:
	var pad := 22.0
	var avail_w: float = max(100.0, size.x - pad * 2.0)
	var avail_h: float = max(80.0, size.y - pad * 2.0)
	var base_scale: float = min(avail_w / (PITCH_L + 4.0), avail_h / (PITCH_W + 4.0))
	var scale: float = base_scale * zoom_level

	var view_w_world: float = size.x / scale
	var view_h_world: float = size.y / scale

	var cx := _cam_center_world.x
	var cy := _cam_center_world.y
	if zoom_level <= 1.01:
		cx = PITCH_L * 0.5
		cy = PITCH_W * 0.5
	else:
		var half_vw := view_w_world * 0.5
		var half_vh := view_h_world * 0.5
		cx = clamp(cx, min(PITCH_L * 0.5, half_vw - 3.0), max(PITCH_L * 0.5, PITCH_L - half_vw + 3.0))
		cy = clamp(cy, min(PITCH_W * 0.5, half_vh - 3.0), max(PITCH_W * 0.5, PITCH_W - half_vh + 3.0))

	var origin := Vector2(size.x * 0.5 - cx * scale, size.y * 0.5 - cy * scale)
	return {"scale": scale, "origin": origin}


func _w2s(wx: float, wy: float, xf: Dictionary) -> Vector2:
	var s: float = xf["scale"]
	var o: Vector2 = xf["origin"]
	return Vector2(o.x + wx * s, o.y + wy * s)


func _draw() -> void:
	# Outer stadium apron background
	draw_rect(Rect2(Vector2.ZERO, size), Color("#102418"))

	var xf := _get_world_transform()
	var s: float = xf["scale"]

	# 1. Lush mown grass stripes
	var pitch_tl := _w2s(0.0, 0.0, xf)
	var pitch_br := _w2s(PITCH_L, PITCH_W, xf)
	var pitch_rect := Rect2(pitch_tl, pitch_br - pitch_tl)

	var apron_rect := pitch_rect.grow(s * 2.2)
	draw_rect(apron_rect, Color("#174C2A"))

	var stripes := 14
	var stripe_w := PITCH_L / float(stripes)
	for i in range(stripes):
		var col := Color("#1E6B38") if (i % 2 == 0) else Color("#23783F")
		var x0 := i * stripe_w
		var r := Rect2(_w2s(x0, 0.0, xf), Vector2(stripe_w * s + 1.0, PITCH_W * s))
		draw_rect(r, col)

	# 2. Crisp FIFA Pitch Markings
	var line_col := Color(0.95, 0.98, 0.95, 0.88)
	var lw: float = clamp(s * 0.20, 1.4, 2.8)

	draw_rect(pitch_rect, line_col, false, lw)
	# Halfway line
	draw_line(_w2s(PITCH_L * 0.5, 0.0, xf), _w2s(PITCH_L * 0.5, PITCH_W, xf), line_col, lw)
	# Center circle & spot
	draw_arc(_w2s(PITCH_L * 0.5, PITCH_W * 0.5, xf), CENTER_R * s, 0.0, TAU, 48, line_col, lw, true)
	draw_circle(_w2s(PITCH_L * 0.5, PITCH_W * 0.5, xf), max(2.5, s * 0.35), line_col)

	# Penalty areas & 6-yard boxes
	var pen_y0 := (PITCH_W - PEN_W) * 0.5
	var six_y0 := (PITCH_W - SIX_W) * 0.5
	draw_rect(Rect2(_w2s(0.0, pen_y0, xf), Vector2(PEN_L * s, PEN_W * s)), line_col, false, lw)
	draw_rect(Rect2(_w2s(PITCH_L - PEN_L, pen_y0, xf), Vector2(PEN_L * s, PEN_W * s)), line_col, false, lw)
	draw_rect(Rect2(_w2s(0.0, six_y0, xf), Vector2(SIX_L * s, SIX_W * s)), line_col, false, lw)
	draw_rect(Rect2(_w2s(PITCH_L - SIX_L, six_y0, xf), Vector2(SIX_L * s, SIX_W * s)), line_col, false, lw)

	# Penalty spots & penalty arcs
	var l_pen := _w2s(11.0, PITCH_W * 0.5, xf)
	var r_pen := _w2s(PITCH_L - 11.0, PITCH_W * 0.5, xf)
	draw_circle(l_pen, max(2.2, s * 0.30), line_col)
	draw_circle(r_pen, max(2.2, s * 0.30), line_col)
	draw_arc(l_pen, CENTER_R * s, -0.92, 0.92, 24, line_col, lw, true)
	draw_arc(r_pen, CENTER_R * s, PI - 0.92, PI + 0.92, 24, line_col, lw, true)

	# Corner arcs
	draw_arc(_w2s(0.0, 0.0, xf), 1.5 * s, 0.0, PI * 0.5, 12, line_col, lw)
	draw_arc(_w2s(0.0, PITCH_W, xf), 1.5 * s, -PI * 0.5, 0.0, 12, line_col, lw)
	draw_arc(_w2s(PITCH_L, 0.0, xf), 1.5 * s, PI * 0.5, PI, 12, line_col, lw)
	draw_arc(_w2s(PITCH_L, PITCH_W, xf), 1.5 * s, PI, PI * 1.5, 12, line_col, lw)

	# Goal frames & subtle net mesh
	var goal_y0 := (PITCH_W - GOAL_W) * 0.5
	var goal_depth := 2.2
	var l_goal := Rect2(_w2s(-goal_depth, goal_y0, xf), Vector2(goal_depth * s, GOAL_W * s))
	var r_goal := Rect2(_w2s(PITCH_L, goal_y0, xf), Vector2(goal_depth * s, GOAL_W * s))
	draw_rect(l_goal, Color(1, 1, 1, 0.14), true)
	draw_rect(r_goal, Color(1, 1, 1, 0.14), true)
	draw_rect(l_goal, Color.WHITE, false, lw * 1.25)
	draw_rect(r_goal, Color.WHITE, false, lw * 1.25)

	if _curr_snapshot.is_empty():
		return

	var players := _get_interp_players()

	# 3. Optional Tactical Shape Lines (shows defensive line height & midfield shape live!)
	if show_tactical_lines:
		_draw_tactical_lines(players, xf)

	# 4. Ball Motion Trail
	if _ball_trail.size() >= 2:
		for i in range(1, _ball_trail.size()):
			var alpha := float(i) / float(_ball_trail.size()) * 0.35
			var p0 := _w2s(_ball_trail[i - 1].x, _ball_trail[i - 1].y, xf)
			var p1 := _w2s(_ball_trail[i].x, _ball_trail[i].y, xf)
			draw_line(p0, p1, Color(1.0, 1.0, 1.0, alpha), max(1.5, s * 0.22))

	# 5. Draw all 22 Players
	var font := ThemeDB.fallback_font
	var p_radius: float = clamp(s * 1.32, 7.5, 16.5)

	for p in players:
		if p["sent_off"]:
			continue
		var screen_pos := _w2s(p["x"], p["y"], xf)
		var is_home: bool = p["team"] == "Home"
		var fill_col: Color = home_primary if is_home else away_primary
		var text_col: Color = home_secondary if is_home else away_secondary
		var is_gk: bool = int(p["slot_index"]) == 0

		# Ground shadow
		draw_circle(screen_pos + Vector2(1.5, 2.2), p_radius, Color(0, 0, 0, 0.34))

		# Ball-carrier pulse ring
		if p["has_ball"]:
			draw_arc(screen_pos, p_radius + 4.5, 0.0, TAU, 24, Color("#FDE047"), 2.4, true)

		# Directional facing triangle
		var ang: float = p["facing"]
		var tip := screen_pos + Vector2(cos(ang), sin(ang)) * (p_radius + 4.2)
		var left_v := screen_pos + Vector2(cos(ang + 2.4), sin(ang + 2.4)) * (p_radius * 0.65)
		var right_v := screen_pos + Vector2(cos(ang - 2.4), sin(ang - 2.4)) * (p_radius * 0.65)
		draw_colored_polygon(PackedVector2Array([tip, left_v, right_v]), text_col)

		# Player kit circle
		draw_circle(screen_pos, p_radius, fill_col)
		var border_col := Color("#FACC15") if is_gk else Color(1, 1, 1, 0.88)
		draw_arc(screen_pos, p_radius, 0.0, TAU, 24, border_col, 2.0 if is_gk else 1.5, true)

		# Stamina arc around perimeter
		if show_stamina:
			var stam: float = clamp(p["stamina"], 0.0, 1.0)
			var stam_col := Color("#22C55E") if stam > 0.65 else (Color("#F59E0B") if stam > 0.42 else Color("#EF4444"))
			draw_arc(screen_pos, p_radius + 2.3, -PI * 0.5, -PI * 0.5 + TAU * stam, 18, stam_col, 1.8, true)

		# Yellow card badge
		if int(p["yellow_cards"]) > 0:
			draw_rect(Rect2(screen_pos + Vector2(p_radius * 0.55, -p_radius * 1.05), Vector2(5, 7)), Color("#FACC15"), true)

		# Shirt number inside circle
		var num_str := str(int(p["shirt_number"]))
		var num_size := int(clamp(p_radius * 0.95, 9, 13))
		var num_w := font.get_string_size(num_str, HORIZONTAL_ALIGNMENT_CENTER, -1, num_size).x
		draw_string(font, screen_pos + Vector2(-num_w * 0.5, num_size * 0.36), num_str, HORIZONTAL_ALIGNMENT_LEFT, -1, num_size, text_col)

		# Surname label pill beneath player
		if show_names:
			var full_name: String = p["name"]
			var parts := full_name.split(" ")
			var surname := parts[parts.size() - 1] if parts.size() > 0 else full_name
			var lbl_sz := 10
			var tw := font.get_string_size(surname, HORIZONTAL_ALIGNMENT_CENTER, -1, lbl_sz).x
			var label_pos := screen_pos + Vector2(-tw * 0.5, p_radius + 12.5)
			draw_rect(Rect2(label_pos + Vector2(-3, -10), Vector2(tw + 6, 13)), Color(0.05, 0.08, 0.14, 0.72), true)
			draw_string(font, label_pos, surname, HORIZONTAL_ALIGNMENT_LEFT, -1, lbl_sz, Color("#F8FAFC"))

	# 6. Draw 3D Ball with Height Shadow & Scaling
	var b := _get_interp_ball()
	var ball_ground := _w2s(b.x, b.y, xf)
	var base_ball_r: float = clamp(s * 0.58, 4.2, 8.0)
	var z_lift: float = b.z * s * 0.55
	var ball_screen := ball_ground + Vector2(0.0, -z_lift)
	var ball_r: float = base_ball_r * (1.0 + clamp(b.z * 0.085, 0.0, 0.75))

	# Soft ground shadow
	draw_circle(ball_ground + Vector2(b.z * 1.4, b.z * 1.4 + 1.5), base_ball_r * (1.0 + b.z * 0.04), Color(0, 0, 0, 0.38))
	# Ball body + crisp dark border
	draw_circle(ball_screen, ball_r, Color.WHITE)
	draw_arc(ball_screen, ball_r, 0.0, TAU, 16, Color("#0F172A"), 1.5, true)
	draw_circle(ball_screen, ball_r * 0.32, Color("#1E293B"))

	# 7. Goal Celebration Banner Overlay
	if _goal_banner_timer > 0.0:
		var banner_h := 48.0
		var banner_rect := Rect2(Vector2(size.x * 0.15, 22.0), Vector2(size.x * 0.70, banner_h))
		draw_rect(banner_rect, Color(0.06, 0.45, 0.22, 0.92), true)
		draw_rect(banner_rect, Color("#4ADE80"), false, 2.0)
		var g_sz := 18
		var gw := font.get_string_size(_goal_banner_text, HORIZONTAL_ALIGNMENT_CENTER, -1, g_sz).x
		draw_string(
			font,
			Vector2(size.x * 0.5 - gw * 0.5, 52.0),
			_goal_banner_text,
			HORIZONTAL_ALIGNMENT_LEFT,
			-1,
			g_sz,
			Color.WHITE
		)


func _draw_tactical_lines(players: Array, xf: Dictionary) -> void:
	for team_name in ["Home", "Away"]:
		var col: Color = home_primary.lightened(0.35) if team_name == "Home" else away_primary.lightened(0.35)
		col.a = 0.55
		var defs: Array = []
		var mids: Array = []
		for p in players:
			if p["team"] != team_name or p["sent_off"]:
				continue
			var slot: int = int(p["slot_index"])
			if slot >= 1 and slot <= 4:
				defs.append(p)
			elif slot >= 5 and slot <= 7:
				mids.append(p)
		defs.sort_custom(func(a, b): return a["y"] < b["y"])
		mids.sort_custom(func(a, b): return a["y"] < b["y"])
		for group in [defs, mids]:
			for i in range(1, group.size()):
				var p0 := _w2s(group[i - 1]["x"], group[i - 1]["y"], xf)
				var p1 := _w2s(group[i]["x"], group[i]["y"], xf)
				draw_dashed_line(p0, p1, col, 2.0, 6.0)


func _get_interp_ball() -> Vector3:
	var cb: Dictionary = _curr_snapshot.get("ball", {})
	var pb: Dictionary = _prev_snapshot.get("ball", cb)
	var t := _interp_t
	return Vector3(
		lerp(float(pb.get("x", 52.5)), float(cb.get("x", 52.5)), t),
		lerp(float(pb.get("y", 34.0)), float(cb.get("y", 34.0)), t),
		lerp(float(pb.get("z", 0.0)), float(cb.get("z", 0.0)), t)
	)


func _get_interp_players() -> Array:
	var curr_list: Array = _curr_snapshot.get("players", [])
	var prev_list: Array = _prev_snapshot.get("players", curr_list)
	var prev_by_id := {}
	for pp in prev_list:
		prev_by_id[pp["id"]] = pp

	var out: Array = []
	var t := _interp_t
	for cp in curr_list:
		var pp: Dictionary = prev_by_id.get(cp["id"], cp)
		out.append({
			"id": cp["id"],
			"name": cp["name"],
			"shirt_number": cp["shirt_number"],
			"team": cp["team"],
			"slot_index": cp["slot_index"],
			"x": lerp(float(pp["x"]), float(cp["x"]), t),
			"y": lerp(float(pp["y"]), float(cp["y"]), t),
			"facing": lerp_angle(float(pp["facing"]), float(cp["facing"]), t),
			"stamina": float(cp["stamina"]),
			"has_ball": bool(cp["has_ball"]),
			"yellow_cards": int(cp["yellow_cards"]),
			"sent_off": bool(cp["sent_off"]),
		})
	return out


func _color_dist(a: Color, b: Color) -> float:
	return sqrt(pow(a.r - b.r, 2) + pow(a.g - b.g, 2) + pow(a.b - b.b, 2))
