class_name MatchView
extends VBoxContainer

const ThemeBuilder = preload("res://scripts/theme_builder.gd")
const PitchRenderer = preload("res://scripts/pitch_renderer.gd")

## Live 2D Matchday Experience:
## - Broadcast scoreboard (club badges, score, clock, half, xG, possession)
## - Animated 60 FPS PitchRenderer with zoom & tactical overlays
## - Play / Pause / Speed (1x, 2x, 4x, 8x, 16x, Instant Finish) controls
## - Right sidebar tabs: Commentary, Live Match Stats, Live Tactics, Substitutions

signal match_completed(result_data: Dictionary)

var _pitch: PitchRenderer
var _home_swatch: ColorRect
var _away_swatch: ColorRect
var _home_label: Label
var _away_label: Label
var _score_label: Label
var _clock_label: Label
var _meta_label: Label

var _play_pause_btn: Button
var _finish_btn: Button
var _speed_btns: Array[Button] = []
var _zoom_opt: OptionButton

var _commentary_rtl: RichTextLabel
var _stats_vbox: VBoxContainer
var _subs_out_list: OptionButton
var _subs_in_list: OptionButton
var _subs_status_lbl: Label
var _subs_apply_btn: Button

var _live_ment_opt: OptionButton
var _live_line_opt: OptionButton
var _live_press_opt: OptionButton
var _live_direct_opt: OptionButton
var _live_tempo_opt: OptionButton
var _live_tactics_status: Label

var _is_playing: bool = false
var _is_finished: bool = false
var _speed_mult: float = 4.0 # Default 4x real-time so match flows excitingly (~1.5-2 min for 90 min, adjustable 1x..32x)
var _tick_accum: float = 0.0
var _stats_refresh_accum: float = 0.0

var _user_side: String = "Home"
var _user_tactics: Dictionary = {}
var _user_bench: Array = []
var _last_snapshot: Dictionary = {}
var _home_name: String = "Home"
var _away_name: String = "Away"

const MENTALITIES := ["VeryDefensive", "Defensive", "Balanced", "Attacking", "VeryAttacking"]
const DEF_LINES := ["VeryLow", "Low", "Standard", "High", "VeryHigh"]
const PRESSINGS := ["LowBlock", "MidBlock", "Balanced", "HighPress", "Gegenpress"]
const DIRECTNESS := ["Short", "Balanced", "Direct"]
const TEMPOS := ["Slow", "Standard", "High"]


func _ready() -> void:
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 8)
	_build_ui()


func _build_ui() -> void:
	# 1. Broadcast Scoreboard Bar
	var top_panel := PanelContainer.new()
	top_panel.add_theme_stylebox_override("panel", ThemeBuilder.make_box(ThemeBuilder.BG_CARD, ThemeBuilder.BORDER_SUBTLE, 8, 1))
	add_child(top_panel)

	var sb_margin := MarginContainer.new()
	sb_margin.add_theme_constant_override("margin_left", 16)
	sb_margin.add_theme_constant_override("margin_right", 16)
	sb_margin.add_theme_constant_override("margin_top", 10)
	sb_margin.add_theme_constant_override("margin_bottom", 10)
	top_panel.add_child(sb_margin)

	var sb_hbox := HBoxContainer.new()
	sb_hbox.alignment = BoxContainer.ALIGNMENT_CENTER
	sb_hbox.add_theme_constant_override("separation", 14)
	sb_margin.add_child(sb_hbox)

	_home_swatch = ColorRect.new()
	_home_swatch.custom_minimum_size = Vector2(18, 28)
	sb_hbox.add_child(_home_swatch)

	_home_label = Label.new()
	_home_label.add_theme_font_size_override("font_size", 20)
	_home_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_home_label.custom_minimum_size = Vector2(210, 0)
	sb_hbox.add_child(_home_label)

	var score_box := PanelContainer.new()
	score_box.add_theme_stylebox_override("panel", ThemeBuilder.make_box(Color("#0B1120"), ThemeBuilder.ACCENT_GREEN, 6, 1))
	sb_hbox.add_child(score_box)

	var score_pad := MarginContainer.new()
	score_pad.add_theme_constant_override("margin_left", 18)
	score_pad.add_theme_constant_override("margin_right", 18)
	score_pad.add_theme_constant_override("margin_top", 4)
	score_pad.add_theme_constant_override("margin_bottom", 4)
	score_box.add_child(score_pad)

	_score_label = Label.new()
	_score_label.text = "0 - 0"
	_score_label.add_theme_font_size_override("font_size", 24)
	score_pad.add_child(_score_label)

	_away_label = Label.new()
	_away_label.add_theme_font_size_override("font_size", 20)
	_away_label.custom_minimum_size = Vector2(210, 0)
	sb_hbox.add_child(_away_label)

	_away_swatch = ColorRect.new()
	_away_swatch.custom_minimum_size = Vector2(18, 28)
	sb_hbox.add_child(_away_swatch)

	var sep := VSeparator.new()
	sb_hbox.add_child(sep)

	var clock_vbox := VBoxContainer.new()
	sb_hbox.add_child(clock_vbox)
	_clock_label = Label.new()
	_clock_label.text = "00:00  |  1ST HALF"
	_clock_label.add_theme_font_size_override("font_size", 16)
	_clock_label.add_theme_color_override("font_color", ThemeBuilder.ACCENT_CYAN)
	clock_vbox.add_child(_clock_label)

	_meta_label = Label.new()
	_meta_label.text = "xG: 0.00 - 0.00   |   Possession: 50% - 50%"
	_meta_label.add_theme_font_size_override("font_size", 12)
	_meta_label.add_theme_color_override("font_color", ThemeBuilder.TEXT_SECONDARY)
	clock_vbox.add_child(_meta_label)

	# 2. Main Split: Live 2D Pitch (left, 68%) + Tactical/Stats/Commentary Panel (right, 32%)
	var body_hbox := HBoxContainer.new()
	body_hbox.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body_hbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body_hbox.add_theme_constant_override("separation", 10)
	add_child(body_hbox)

	var left_vbox := VBoxContainer.new()
	left_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left_vbox.size_flags_stretch_ratio = 2.2
	left_vbox.add_theme_constant_override("separation", 8)
	body_hbox.add_child(left_vbox)

	var pitch_frame := PanelContainer.new()
	pitch_frame.size_flags_vertical = Control.SIZE_EXPAND_FILL
	pitch_frame.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pitch_frame.add_theme_stylebox_override("panel", ThemeBuilder.make_box(Color("#0A1D12"), ThemeBuilder.BORDER_SUBTLE, 8, 1))
	left_vbox.add_child(pitch_frame)

	_pitch = PitchRenderer.new()
	_pitch.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_pitch.size_flags_vertical = Control.SIZE_EXPAND_FILL
	pitch_frame.add_child(_pitch)

	# Playback & Camera Control Toolbar
	var ctrl_bar := HBoxContainer.new()
	ctrl_bar.add_theme_constant_override("separation", 8)
	left_vbox.add_child(ctrl_bar)

	_play_pause_btn = Button.new()
	_play_pause_btn.text = "Play"
	ThemeBuilder.style_primary_button(_play_pause_btn)
	_play_pause_btn.pressed.connect(_toggle_play_pause)
	ctrl_bar.add_child(_play_pause_btn)

	for sp in [1.0, 2.0, 4.0, 8.0, 16.0, 32.0]:
		var sb := Button.new()
		sb.text = "%dx" % int(sp)
		sb.pressed.connect(func(): _set_speed(sp))
		ctrl_bar.add_child(sb)
		_speed_btns.append(sb)

	var sp_spacer := Control.new()
	sp_spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	ctrl_bar.add_child(sp_spacer)

	var names_chk := CheckBox.new()
	names_chk.text = "Names"
	names_chk.button_pressed = true
	names_chk.toggled.connect(func(v): _pitch.show_names = v; _pitch.queue_redraw())
	ctrl_bar.add_child(names_chk)

	var stam_chk := CheckBox.new()
	stam_chk.text = "Stamina"
	stam_chk.button_pressed = true
	stam_chk.toggled.connect(func(v): _pitch.show_stamina = v; _pitch.queue_redraw())
	ctrl_bar.add_child(stam_chk)

	var lines_chk := CheckBox.new()
	lines_chk.text = "Shape Lines"
	lines_chk.button_pressed = false
	lines_chk.toggled.connect(func(v): _pitch.show_tactical_lines = v; _pitch.queue_redraw())
	ctrl_bar.add_child(lines_chk)

	_zoom_opt = OptionButton.new()
	_zoom_opt.add_item("Full Pitch (1.0x)", 0)
	_zoom_opt.add_item("Tactical (1.4x)", 1)
	_zoom_opt.add_item("Close Action (1.9x)", 2)
	_zoom_opt.item_selected.connect(_on_zoom_selected)
	ctrl_bar.add_child(_zoom_opt)

	_finish_btn = Button.new()
	_finish_btn.text = "Sim to Full Time"
	_finish_btn.pressed.connect(_on_finish_clicked)
	ctrl_bar.add_child(_finish_btn)

	# 3. Right Side Tabs (Commentary / Live Stats / Live Tactics / Substitutions)
	var tabs := TabContainer.new()
	tabs.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tabs.size_flags_vertical = Control.SIZE_EXPAND_FILL
	tabs.size_flags_stretch_ratio = 1.0
	tabs.custom_minimum_size = Vector2(360, 0)
	body_hbox.add_child(tabs)

	# Tab 1: Commentary
	var comm_scroll := MarginContainer.new()
	comm_scroll.name = "Commentary"
	comm_scroll.add_theme_constant_override("margin_left", 10)
	comm_scroll.add_theme_constant_override("margin_right", 10)
	comm_scroll.add_theme_constant_override("margin_top", 10)
	comm_scroll.add_theme_constant_override("margin_bottom", 10)
	tabs.add_child(comm_scroll)

	_commentary_rtl = RichTextLabel.new()
	_commentary_rtl.bbcode_enabled = true
	_commentary_rtl.scroll_following = true
	_commentary_rtl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_commentary_rtl.size_flags_vertical = Control.SIZE_EXPAND_FILL
	comm_scroll.add_child(_commentary_rtl)

	# Tab 2: Live Match Stats
	var stats_scroll := ScrollContainer.new()
	stats_scroll.name = "Stats"
	tabs.add_child(stats_scroll)
	var stats_pad := MarginContainer.new()
	stats_pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	stats_pad.add_theme_constant_override("margin_left", 12)
	stats_pad.add_theme_constant_override("margin_right", 12)
	stats_pad.add_theme_constant_override("margin_top", 10)
	stats_scroll.add_child(stats_pad)
	_stats_vbox = VBoxContainer.new()
	_stats_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_stats_vbox.add_theme_constant_override("separation", 6)
	stats_pad.add_child(_stats_vbox)

	# Tab 3: Live Tactics
	var tac_pad := MarginContainer.new()
	tac_pad.name = "Tactics"
	tac_pad.add_theme_constant_override("margin_left", 12)
	tac_pad.add_theme_constant_override("margin_right", 12)
	tac_pad.add_theme_constant_override("margin_top", 12)
	tabs.add_child(tac_pad)

	var tac_vbox := VBoxContainer.new()
	tac_vbox.add_theme_constant_override("separation", 10)
	tac_pad.add_child(tac_vbox)

	_live_ment_opt = _add_labeled_option(tac_vbox, "Mentality", MENTALITIES)
	_live_line_opt = _add_labeled_option(tac_vbox, "Defensive Line", DEF_LINES)
	_live_press_opt = _add_labeled_option(tac_vbox, "Pressing Intensity", PRESSINGS)
	_live_direct_opt = _add_labeled_option(tac_vbox, "Passing Directness", DIRECTNESS)
	_live_tempo_opt = _add_labeled_option(tac_vbox, "Tempo", TEMPOS)

	var apply_tac_btn := Button.new()
	apply_tac_btn.text = "Apply Touchline Instructions"
	ThemeBuilder.style_primary_button(apply_tac_btn, Color("#2563EB"))
	apply_tac_btn.pressed.connect(_apply_live_tactics)
	tac_vbox.add_child(apply_tac_btn)

	_live_tactics_status = Label.new()
	_live_tactics_status.add_theme_color_override("font_color", ThemeBuilder.ACCENT_GREEN)
	_live_tactics_status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	tac_vbox.add_child(_live_tactics_status)

	# Tab 4: Live Substitutions
	var sub_pad := MarginContainer.new()
	sub_pad.name = "Subs"
	sub_pad.add_theme_constant_override("margin_left", 12)
	sub_pad.add_theme_constant_override("margin_right", 12)
	sub_pad.add_theme_constant_override("margin_top", 12)
	tabs.add_child(sub_pad)

	var sub_vbox := VBoxContainer.new()
	sub_vbox.add_theme_constant_override("separation", 10)
	sub_pad.add_child(sub_vbox)

	var out_lbl := Label.new()
	out_lbl.text = "Player Going Off (Stamina %):"
	sub_vbox.add_child(out_lbl)
	_subs_out_list = OptionButton.new()
	sub_vbox.add_child(_subs_out_list)

	var in_lbl := Label.new()
	in_lbl.text = "Substitute Coming On:"
	sub_vbox.add_child(in_lbl)
	_subs_in_list = OptionButton.new()
	sub_vbox.add_child(_subs_in_list)

	_subs_apply_btn = Button.new()
	_subs_apply_btn.text = "Make Substitution"
	ThemeBuilder.style_primary_button(_subs_apply_btn, Color("#16A34A"))
	_subs_apply_btn.pressed.connect(_apply_substitution)
	sub_vbox.add_child(_subs_apply_btn)

	_subs_status_lbl = Label.new()
	_subs_status_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_subs_status_lbl.add_theme_color_override("font_color", ThemeBuilder.TEXT_SECONDARY)
	sub_vbox.add_child(_subs_status_lbl)


func _add_labeled_option(parent: Control, label_text: String, items: Array) -> OptionButton:
	var lbl := Label.new()
	lbl.text = label_text
	lbl.add_theme_color_override("font_color", ThemeBuilder.TEXT_SECONDARY)
	parent.add_child(lbl)
	var opt := OptionButton.new()
	for it in items:
		opt.add_item(str(it))
	parent.add_child(opt)
	return opt


func begin_match(init_data: Dictionary) -> void:
	_is_finished = false
	_is_playing = true
	_tick_accum = 0.0
	_stats_refresh_accum = 0.0
	_play_pause_btn.text = "Pause"
	_finish_btn.text = "Sim to Full Time"
	_commentary_rtl.clear()
	_live_tactics_status.text = ""
	_subs_status_lbl.text = ""

	var hc: Dictionary = init_data["home_club"]
	var ac: Dictionary = init_data["away_club"]
	_home_name = str(hc["name"])
	_away_name = str(ac["name"])
	_user_side = str(init_data.get("user_side", "Home"))
	_user_tactics = init_data.get("user_tactics", {})
	_user_bench = init_data.get("user_bench", [])

	_home_label.text = _home_name
	_away_label.text = _away_name
	_home_swatch.color = Color(str(hc["primary_color"]))
	_away_swatch.color = Color(str(ac["primary_color"]))
	_pitch.set_team_colors(
		str(hc["primary_color"]), str(hc["secondary_color"]),
		str(ac["primary_color"]), str(ac["secondary_color"])
	)

	_sync_live_tactics_dropdowns()

	var snap: Dictionary = init_data["snapshot"]
	_apply_snapshot(snap, 0.10)
	_refresh_sub_dropdowns()
	_refresh_live_stats()


func _process(delta: float) -> void:
	if not visible or not _is_playing or _is_finished:
		return

	# Rust engine runs at 10 ticks per match second.
	# Advance in crisp visual chunks (~15-20 RPC snapshots per real second) for silky 60 FPS interpolation!
	_tick_accum += delta * 10.0 * _speed_mult
	var min_chunk: int = maxi(1, int(round(_speed_mult * 0.5)))
	if _tick_accum >= float(min_chunk):
		var ticks_to_run: int = int(floor(_tick_accum))
		_tick_accum -= float(ticks_to_run)
		ticks_to_run = clampi(ticks_to_run, 1, 200)
		var resp := EngineClient.call_rpc("match_step", {"ticks": ticks_to_run})
		if resp.has("result"):
			var step_real_sec: float = float(ticks_to_run) / (10.0 * _speed_mult)
			_apply_snapshot(resp["result"], maxf(0.04, step_real_sec))
		else:
			_is_playing = false
			_play_pause_btn.text = "Play"

	_stats_refresh_accum += delta
	if _stats_refresh_accum >= 1.2:
		_stats_refresh_accum = 0.0
		_refresh_live_stats()
		_refresh_sub_dropdowns()


func _apply_snapshot(snap: Dictionary, step_sec: float) -> void:
	_last_snapshot = snap
	_pitch.push_snapshot(snap, step_sec)

	var h_sc := int(snap.get("home_score", 0))
	var a_sc := int(snap.get("away_score", 0))
	_score_label.text = "%d - %d" % [h_sc, a_sc]

	var minute := int(snap.get("minute", 0))
	var sec := int(snap.get("second", 0))
	var half := int(snap.get("half", 1))
	var half_str := "FULL TIME" if bool(snap.get("is_finished", false)) else ("1ST HALF" if half == 1 else "2ND HALF")
	_clock_label.text = "%02d:%02d  |  %s" % [minute, sec, half_str]

	var h_xg := float(snap.get("home_xg", 0.0))
	var a_xg := float(snap.get("away_xg", 0.0))
	var h_poss := float(snap.get("home_possession_pct", 50.0))
	var a_poss := float(snap.get("away_possession_pct", 50.0))
	_meta_label.text = "xG: %.2f - %.2f   |   Possession: %.0f%% - %.0f%%" % [h_xg, a_xg, h_poss, a_poss]

	# Append meaningful commentary events
	var new_events: Array = snap.get("new_events", [])
	for ev in new_events:
		if typeof(ev) != TYPE_DICTIONARY:
			continue
		var txt := str(ev.get("commentary", ""))
		if txt.strip_edges() == "":
			continue
		var em := int(ev.get("minute", 0))
		var kind = ev.get("kind", null)
		var col := "#E2E8F0"
		if typeof(kind) == TYPE_DICTIONARY:
			if kind.has("Goal"):
				col = "#4ADE80"
			elif kind.has("YellowCard"):
				col = "#FACC15"
			elif kind.has("RedCard"):
				col = "#F87171"
			elif kind.has("Shot") or kind.has("Save") or kind.has("PostHit"):
				col = "#38BDF8"
			elif kind.has("Substitution"):
				col = "#C084FC"
		_commentary_rtl.append_text("[color=#64748B]%02d'[/color] [color=%s]%s[/color]\n" % [em, col, txt])

	if bool(snap.get("is_finished", false)):
		_is_finished = true
		_is_playing = false
		_play_pause_btn.text = "Finished"
		_finish_btn.text = "Continue to Post-Match & Save"
		ThemeBuilder.style_primary_button(_finish_btn, Color("#16A34A"))
		_refresh_live_stats()


func _refresh_live_stats() -> void:
	var resp := EngineClient.call_rpc("match_get_stats", {})
	if not resp.has("result"):
		return
	var report: Dictionary = resp["result"]
	var h: Dictionary = report.get("home", {})
	var a: Dictionary = report.get("away", {})

	for c in _stats_vbox.get_children():
		c.queue_free()

	var rows := [
		["Possession", "%.0f%%" % float(h.get("possession_pct", 50.0)), "%.0f%%" % float(a.get("possession_pct", 50.0))],
		["Expected Goals (xG)", "%.2f" % float(h.get("xg", 0.0)), "%.2f" % float(a.get("xg", 0.0))],
		["Total Shots", str(int(h.get("shots", 0))), str(int(a.get("shots", 0)))],
		["Shots on Target", str(int(h.get("shots_on_target", 0))), str(int(a.get("shots_on_target", 0)))],
		["Pass Accuracy", "%.0f%%" % float(h.get("pass_accuracy_pct", 0.0)), "%.0f%%" % float(a.get("pass_accuracy_pct", 0.0))],
		["Passes Completed", "%d/%d" % [int(h.get("passes_completed", 0)), int(h.get("passes_attempted", 0))], "%d/%d" % [int(a.get("passes_completed", 0)), int(a.get("passes_attempted", 0))]],
		["Progressive Passes", str(int(h.get("progressive_passes", 0))), str(int(a.get("progressive_passes", 0)))],
		["Key Passes", str(int(h.get("key_passes", 0))), str(int(a.get("key_passes", 0)))],
		["Tackles Won", str(int(h.get("tackles_won", 0))), str(int(a.get("tackles_won", 0)))],
		["Interceptions", str(int(h.get("interceptions", 0))), str(int(a.get("interceptions", 0)))],
		["Saves", str(int(h.get("saves", 0))), str(int(a.get("saves", 0)))],
		["Corners", str(int(h.get("corners", 0))), str(int(a.get("corners", 0)))],
		["Fouls", str(int(h.get("fouls", 0))), str(int(a.get("fouls", 0)))],
		["Offsides", str(int(h.get("offsides", 0))), str(int(a.get("offsides", 0)))],
		["Yellow Cards", str(int(h.get("yellow_cards", 0))), str(int(a.get("yellow_cards", 0)))],
		["PPDA (Pressing)", "%.1f" % float(h.get("ppda", 0.0)), "%.1f" % float(a.get("ppda", 0.0))],
		["Avg Def Line", "%.1fm" % float(h.get("avg_defensive_line_x", 0.0)), "%.1fm" % float(a.get("avg_defensive_line_x", 0.0))],
	]

	for r in rows:
		var hb := HBoxContainer.new()
		var hl := Label.new()
		hl.text = r[1]
		hl.custom_minimum_size = Vector2(78, 0)
		hl.add_theme_color_override("font_color", ThemeBuilder.ACCENT_CYAN)
		hb.add_child(hl)

		var ml := Label.new()
		ml.text = r[0]
		ml.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		ml.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		ml.add_theme_color_override("font_color", ThemeBuilder.TEXT_SECONDARY)
		hb.add_child(ml)

		var al := Label.new()
		al.text = r[2]
		al.custom_minimum_size = Vector2(78, 0)
		al.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		al.add_theme_color_override("font_color", ThemeBuilder.ACCENT_AMBER)
		hb.add_child(al)
		_stats_vbox.add_child(hb)


func _refresh_sub_dropdowns() -> void:
	var prev_out = _subs_out_list.get_selected_metadata() if _subs_out_list.selected >= 0 else null
	_subs_out_list.clear()
	var players: Array = _last_snapshot.get("players", [])
	var select_idx := 0
	var idx := 0
	for p in players:
		if str(p.get("team", "")) != _user_side or bool(p.get("sent_off", false)):
			continue
		var stam_pct := int(round(float(p.get("stamina", 1.0)) * 100.0))
		_subs_out_list.add_item("#%d %s (%d%% stam)" % [int(p["shirt_number"]), p["name"], stam_pct])
		_subs_out_list.set_item_metadata(idx, str(p["id"]))
		if prev_out != null and str(p["id"]) == str(prev_out):
			select_idx = idx
		idx += 1
	if _subs_out_list.item_count > 0:
		_subs_out_list.select(select_idx)

	_subs_in_list.clear()
	for i in range(_user_bench.size()):
		var b: Dictionary = _user_bench[i]
		_subs_in_list.add_item("#%d %s [%s] (CA %d)" % [int(b["shirt_number"]), b["name"], b["position"], int(b["ca"])])
		_subs_in_list.set_item_metadata(i, str(b["id"]))

	var used := int(_last_snapshot.get("home_subs_used" if _user_side == "Home" else "away_subs_used", 0))
	_subs_apply_btn.disabled = used >= 5 or _user_bench.is_empty() or _is_finished
	if _subs_status_lbl.text == "":
		_subs_status_lbl.text = "Substitutions used: %d / 5" % used


func _sync_live_tactics_dropdowns() -> void:
	var ins: Dictionary = _user_tactics.get("instructions", {})
	_select_by_text(_live_ment_opt, str(ins.get("mentality", "Balanced")))
	_select_by_text(_live_line_opt, str(ins.get("defensive_line", "Standard")))
	_select_by_text(_live_press_opt, str(ins.get("pressing_intensity", "Balanced")))
	_select_by_text(_live_direct_opt, str(ins.get("passing_directness", "Balanced")))
	_select_by_text(_live_tempo_opt, str(ins.get("tempo", "Standard")))


func _select_by_text(opt: OptionButton, target: String) -> void:
	for i in range(opt.item_count):
		if opt.get_item_text(i) == target:
			opt.select(i)
			return


func _apply_live_tactics() -> void:
	if _user_tactics.is_empty() or _is_finished:
		return
	var ins: Dictionary = _user_tactics.get("instructions", {})
	ins["mentality"] = _live_ment_opt.get_item_text(_live_ment_opt.selected)
	ins["defensive_line"] = _live_line_opt.get_item_text(_live_line_opt.selected)
	ins["pressing_intensity"] = _live_press_opt.get_item_text(_live_press_opt.selected)
	ins["passing_directness"] = _live_direct_opt.get_item_text(_live_direct_opt.selected)
	ins["tempo"] = _live_tempo_opt.get_item_text(_live_tempo_opt.selected)
	_user_tactics["instructions"] = ins

	var resp := EngineClient.call_rpc("match_set_tactics", {"tactics": _user_tactics})
	if resp.has("result"):
		_live_tactics_status.text = "Touchline instructions shouted! Players adjusting shape immediately."
	else:
		_live_tactics_status.text = "Error: " + str(resp.get("error", "Unknown"))


func _apply_substitution() -> void:
	if _subs_out_list.selected < 0 or _subs_in_list.selected < 0:
		return
	var out_id := str(_subs_out_list.get_item_metadata(_subs_out_list.selected))
	var in_id := str(_subs_in_list.get_item_metadata(_subs_in_list.selected))
	var resp := EngineClient.call_rpc("match_make_substitution", {
		"player_out_id": out_id,
		"player_in_id": in_id,
	})
	if resp.has("result"):
		var res: Dictionary = resp["result"]
		_user_bench = res.get("user_bench", [])
		_apply_snapshot(res["snapshot"], 0.05)
		var used := int(res["snapshot"].get("home_subs_used" if _user_side == "Home" else "away_subs_used", 0))
		_subs_status_lbl.text = "Substitution completed! (%d / 5 used)" % used
		_refresh_sub_dropdowns()
	else:
		_subs_status_lbl.text = "Sub failed: " + str(resp.get("error", ""))


func _toggle_play_pause() -> void:
	if _is_finished:
		return
	_is_playing = not _is_playing
	_play_pause_btn.text = "Pause" if _is_playing else "Play"


func _set_speed(sp: float) -> void:
	_speed_mult = sp


func _on_zoom_selected(idx: int) -> void:
	match idx:
		0: _pitch.zoom_level = 1.0
		1: _pitch.zoom_level = 1.4
		2: _pitch.zoom_level = 1.9
	_pitch.queue_redraw()


func _on_finish_clicked() -> void:
	_is_playing = false
	var resp := EngineClient.call_rpc("match_finish", {})
	if resp.has("result"):
		match_completed.emit(resp["result"])
