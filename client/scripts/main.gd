extends Control

const ThemeBuilder = preload("res://scripts/theme_builder.gd")
const TacticsPitchPreview = preload("res://scripts/tactics_pitch_preview.gd")
const MatchView = preload("res://scripts/match_view.gd")

## Open Football Manager v0.1.0 — Main Desktop Management Interface.
## Connects to the Rust simulation engine via `EngineClient` autoload and renders
## all career management screens + live 2D matchday view.

var _root_stack: Control
var _start_screen: Control
var _career_shell: Control

# Start screen controls
var _club_list_vbox: VBoxContainer
var _selected_club_id: String = ""
var _seed_input: LineEdit
var _saves_vbox: VBoxContainer
var _start_status_lbl: Label

# Header controls
var _hdr_swatch: ColorRect
var _hdr_club_lbl: Label
var _hdr_meta_lbl: Label
var _hdr_fin_lbl: Label
var _hdr_play_btn: Button
var _hdr_save_btn: Button
var _status_toast: Label

# Navigation & content area
var _nav_buttons: Dictionary = {}
var _content_container: Control
var _views: Dictionary = {}
var _match_view: MatchView

# Cached active career dashboard & squad
var _dashboard_data: Dictionary = {}
var _squad_players: Array = []
var _current_tactics: Dictionary = {}
var _available_roles: Array = []

# Dynamic view sub-references
var _dashboard_vbox: VBoxContainer
var _squad_tree: Tree
var _profile_vbox: VBoxContainer
var _tactics_pitch: TacticsPitchPreview
var _tactics_form_opt: OptionButton
var _tactics_slot_list: VBoxContainer
var _tactics_inst_controls: Dictionary = {}
var _table_tree: Tree
var _fixtures_tree: Tree
var _fixtures_only_user_chk: CheckBox
var _transfers_tree: Tree
var _transfers_search: LineEdit
var _transfers_pos_opt: OptionButton
var _transfers_free_chk: CheckBox
var _transfers_offer_box: VBoxContainer
var _transfers_selected_player: Dictionary = {}
var _transfers_budget_lbl: Label
var _club_info_vbox: VBoxContainer

const MENTALITIES := ["VeryDefensive", "Defensive", "Balanced", "Attacking", "VeryAttacking"]
const DEF_LINES := ["VeryLow", "Low", "Standard", "High", "VeryHigh"]
const PRESSINGS := ["LowBlock", "MidBlock", "Balanced", "HighPress", "Gegenpress"]
const WIDTHS := ["Narrow", "Standard", "Wide"]
const DIRECTNESS := ["Short", "Balanced", "Direct"]
const TEMPOS := ["Slow", "Standard", "High"]


func _ready() -> void:
	theme = ThemeBuilder.build_theme()
	set_anchors_preset(Control.PRESET_FULL_RECT)

	var bg := ColorRect.new()
	bg.color = ThemeBuilder.BG_DARK
	bg.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(bg)

	_root_stack = Control.new()
	_root_stack.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(_root_stack)

	_build_start_screen()
	_build_career_shell()

	_show_start_screen()


# ==============================================================================
# START MENU (NEW CAREER / LOAD CAREER)
# ==============================================================================
func _build_start_screen() -> void:
	_start_screen = MarginContainer.new()
	_start_screen.set_anchors_preset(Control.PRESET_FULL_RECT)
	_start_screen.add_theme_constant_override("margin_left", 48)
	_start_screen.add_theme_constant_override("margin_right", 48)
	_start_screen.add_theme_constant_override("margin_top", 32)
	_start_screen.add_theme_constant_override("margin_bottom", 32)
	_root_stack.add_child(_start_screen)

	var outer := VBoxContainer.new()
	outer.add_theme_constant_override("separation", 18)
	_start_screen.add_child(outer)

	# Title Banner
	var title_box := VBoxContainer.new()
	outer.add_child(title_box)
	var title := Label.new()
	title.text = "OPEN FOOTBALL MANAGER"
	title.add_theme_font_size_override("font_size", 32)
	title.add_theme_color_override("font_color", Color.WHITE)
	title_box.add_child(title)

	var subtitle := Label.new()
	subtitle.text = "v0.1.0  •  Deterministic Rust Spatial Match Simulation & Club Management"
	subtitle.add_theme_font_size_override("font_size", 14)
	subtitle.add_theme_color_override("font_color", ThemeBuilder.ACCENT_CYAN)
	title_box.add_child(subtitle)

	_start_status_lbl = Label.new()
	_start_status_lbl.add_theme_color_override("font_color", ThemeBuilder.ACCENT_AMBER)
	outer.add_child(_start_status_lbl)

	# Split: Club Selector (left) + Saved Careers (right)
	var cols := HBoxContainer.new()
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	cols.add_theme_constant_override("separation", 24)
	outer.add_child(cols)

	# Left: New Career Panel
	var new_panel := PanelContainer.new()
	new_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	new_panel.size_flags_stretch_ratio = 2.0
	cols.add_child(new_panel)

	var np_pad := MarginContainer.new()
	np_pad.add_theme_constant_override("margin_left", 18)
	np_pad.add_theme_constant_override("margin_right", 18)
	np_pad.add_theme_constant_override("margin_top", 16)
	np_pad.add_theme_constant_override("margin_bottom", 16)
	new_panel.add_child(np_pad)

	var np_vbox := VBoxContainer.new()
	np_vbox.add_theme_constant_override("separation", 12)
	np_pad.add_child(np_vbox)

	var nh := Label.new()
	nh.text = "Start New Career — Select Your Club (Valoria Premier League)"
	nh.add_theme_font_size_override("font_size", 18)
	np_vbox.add_child(nh)

	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	np_vbox.add_child(scroll)

	_club_list_vbox = VBoxContainer.new()
	_club_list_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_club_list_vbox.add_theme_constant_override("separation", 6)
	scroll.add_child(_club_list_vbox)

	var launch_bar := HBoxContainer.new()
	launch_bar.add_theme_constant_override("separation", 12)
	np_vbox.add_child(launch_bar)

	var seed_lbl := Label.new()
	seed_lbl.text = "World Seed:"
	seed_lbl.add_theme_color_override("font_color", ThemeBuilder.TEXT_SECONDARY)
	launch_bar.add_child(seed_lbl)

	_seed_input = LineEdit.new()
	_seed_input.text = "20260808"
	_seed_input.custom_minimum_size = Vector2(140, 0)
	launch_bar.add_child(_seed_input)

	var spacer := Control.new()
	spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	launch_bar.add_child(spacer)

	var start_btn := Button.new()
	start_btn.text = "Take Charge of Selected Club"
	ThemeBuilder.style_primary_button(start_btn)
	start_btn.pressed.connect(_on_start_new_career)
	launch_bar.add_child(start_btn)

	# Right: Load Career Panel
	var load_panel := PanelContainer.new()
	load_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	load_panel.size_flags_stretch_ratio = 1.0
	cols.add_child(load_panel)

	var lp_pad := MarginContainer.new()
	lp_pad.add_theme_constant_override("margin_left", 18)
	lp_pad.add_theme_constant_override("margin_right", 18)
	lp_pad.add_theme_constant_override("margin_top", 16)
	lp_pad.add_theme_constant_override("margin_bottom", 16)
	load_panel.add_child(lp_pad)

	var lp_vbox := VBoxContainer.new()
	lp_vbox.add_theme_constant_override("separation", 12)
	lp_pad.add_child(lp_vbox)

	var lh := Label.new()
	lh.text = "Load Saved Career (SQLite)"
	lh.add_theme_font_size_override("font_size", 18)
	lp_vbox.add_child(lh)

	var saves_scroll := ScrollContainer.new()
	saves_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	lp_vbox.add_child(saves_scroll)

	_saves_vbox = VBoxContainer.new()
	_saves_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_saves_vbox.add_theme_constant_override("separation", 8)
	saves_scroll.add_child(_saves_vbox)


func _show_start_screen() -> void:
	_start_screen.visible = true
	_career_shell.visible = false
	_start_status_lbl.text = "Connecting to Rust simulation engine..."

	var ping := EngineClient.call_rpc("ping", {})
	if not ping.has("result"):
		_start_status_lbl.text = "ERROR: " + str(ping.get("error", "Could not start ofm-bridge"))
		return
	_start_status_lbl.text = "Connected to Rust Engine v%s" % str(ping["result"].get("version", "0.1.0"))
	_start_status_lbl.add_theme_color_override("font_color", ThemeBuilder.ACCENT_GREEN)

	# Load clubs from default_world pack
	for c in _club_list_vbox.get_children():
		c.queue_free()
	var pack_resp := EngineClient.call_rpc("list_clubs_in_pack", {"pack_id": "default_world"})
	if pack_resp.has("result"):
		var clubs: Array = pack_resp["result"].get("clubs", [])
		for i in range(clubs.size()):
			var club: Dictionary = clubs[i]
			if i == 0 and _selected_club_id == "":
				_selected_club_id = str(club["id"])
			_add_club_card(club)

	# Load saved SQLite careers
	for c in _saves_vbox.get_children():
		c.queue_free()
	var saves_resp := EngineClient.call_rpc("list_saves", {})
	if saves_resp.has("result"):
		var saves: Array = saves_resp["result"].get("saves", [])
		if saves.is_empty():
			var empty_lbl := Label.new()
			empty_lbl.text = "No saved careers yet.\nStart a new career and click 'Save Career' anytime."
			empty_lbl.add_theme_color_override("font_color", ThemeBuilder.TEXT_MUTED)
			empty_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			_saves_vbox.add_child(empty_lbl)
		else:
			for s in saves:
				var btn := Button.new()
				btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
				btn.text = "%s\n%s  •  MD %d  (%s)" % [
					str(s["slot_name"]),
					str(s["user_club_name"]),
					int(s["current_matchday"]),
					str(s["current_date"])
				]
				var slot_name := str(s["slot_name"])
				btn.pressed.connect(func(): _on_load_career(slot_name))
				_saves_vbox.add_child(btn)


func _add_club_card(club: Dictionary) -> void:
	var cid := str(club["id"])
	var btn := Button.new()
	btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
	btn.text = "%s (%s)  —  %s  |  Budget: %s  |  Rep: %d" % [
		str(club["name"]),
		str(club["short_name"]),
		str(club["board_expectation"]),
		ThemeBuilder.format_money(int(club["transfer_budget"])),
		int(club["reputation"])
	]
	if cid == _selected_club_id:
		btn.add_theme_stylebox_override("normal", ThemeBuilder.make_box(Color("#1E3A5F"), ThemeBuilder.ACCENT_CYAN, 5, 2))
	btn.pressed.connect(func():
		_selected_club_id = cid
		_show_start_screen()
	)
	_club_list_vbox.add_child(btn)


func _on_start_new_career() -> void:
	if _selected_club_id == "":
		return
	var seed_val := int(_seed_input.text) if _seed_input.text.is_valid_int() else 20260808
	var resp := EngineClient.call_rpc("new_career", {
		"pack_id": "default_world",
		"club_id": _selected_club_id,
		"seed": seed_val,
	})
	if resp.has("result"):
		_enter_career(resp["result"])
	else:
		_start_status_lbl.text = "Failed to start career: " + str(resp.get("error", ""))


func _on_load_career(slot_name: String) -> void:
	var resp := EngineClient.call_rpc("load_career", {"slot_name": slot_name})
	if resp.has("result"):
		_enter_career(resp["result"])
	else:
		_start_status_lbl.text = "Failed to load save: " + str(resp.get("error", ""))


# ==============================================================================
# MAIN CAREER SHELL (HEADER + SIDEBAR + ALL VIEWS)
# ==============================================================================
func _build_career_shell() -> void:
	_career_shell = VBoxContainer.new()
	_career_shell.set_anchors_preset(Control.PRESET_FULL_RECT)
	_career_shell.add_theme_constant_override("separation", 0)
	_root_stack.add_child(_career_shell)

	# Top Bar
	var top_bar := PanelContainer.new()
	top_bar.add_theme_stylebox_override("panel", ThemeBuilder.make_box(Color("#0F172A"), ThemeBuilder.BORDER_SUBTLE, 0, 1))
	_career_shell.add_child(top_bar)

	var tb_pad := MarginContainer.new()
	tb_pad.add_theme_constant_override("margin_left", 16)
	tb_pad.add_theme_constant_override("margin_right", 16)
	tb_pad.add_theme_constant_override("margin_top", 10)
	tb_pad.add_theme_constant_override("margin_bottom", 10)
	top_bar.add_child(tb_pad)

	var tb_hbox := HBoxContainer.new()
	tb_hbox.add_theme_constant_override("separation", 14)
	tb_pad.add_child(tb_hbox)

	_hdr_swatch = ColorRect.new()
	_hdr_swatch.custom_minimum_size = Vector2(14, 34)
	tb_hbox.add_child(_hdr_swatch)

	var club_col := VBoxContainer.new()
	tb_hbox.add_child(club_col)
	_hdr_club_lbl = Label.new()
	_hdr_club_lbl.add_theme_font_size_override("font_size", 18)
	club_col.add_child(_hdr_club_lbl)
	_hdr_meta_lbl = Label.new()
	_hdr_meta_lbl.add_theme_font_size_override("font_size", 12)
	_hdr_meta_lbl.add_theme_color_override("font_color", ThemeBuilder.TEXT_SECONDARY)
	club_col.add_child(_hdr_meta_lbl)

	var sp1 := Control.new()
	sp1.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tb_hbox.add_child(sp1)

	_hdr_fin_lbl = Label.new()
	_hdr_fin_lbl.add_theme_font_size_override("font_size", 13)
	_hdr_fin_lbl.add_theme_color_override("font_color", ThemeBuilder.ACCENT_CYAN)
	tb_hbox.add_child(_hdr_fin_lbl)

	_status_toast = Label.new()
	_status_toast.add_theme_color_override("font_color", ThemeBuilder.ACCENT_GREEN)
	tb_hbox.add_child(_status_toast)

	_hdr_save_btn = Button.new()
	_hdr_save_btn.text = "Save Career"
	_hdr_save_btn.pressed.connect(_on_save_career)
	tb_hbox.add_child(_hdr_save_btn)

	var menu_btn := Button.new()
	menu_btn.text = "Main Menu"
	menu_btn.pressed.connect(_show_start_screen)
	tb_hbox.add_child(menu_btn)

	_hdr_play_btn = Button.new()
	_hdr_play_btn.text = "Play Next Match ▶"
	ThemeBuilder.style_primary_button(_hdr_play_btn)
	_hdr_play_btn.pressed.connect(_on_play_next_match)
	tb_hbox.add_child(_hdr_play_btn)

	# Body: Left Navigation Rail + Right Main View Area
	var body := HBoxContainer.new()
	body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_theme_constant_override("separation", 0)
	_career_shell.add_child(body)

	var sidebar := PanelContainer.new()
	sidebar.custom_minimum_size = Vector2(188, 0)
	sidebar.add_theme_stylebox_override("panel", ThemeBuilder.make_box(Color("#111A2B"), ThemeBuilder.BORDER_SUBTLE, 0, 1))
	body.add_child(sidebar)

	var sb_pad := MarginContainer.new()
	sb_pad.add_theme_constant_override("margin_left", 10)
	sb_pad.add_theme_constant_override("margin_right", 10)
	sb_pad.add_theme_constant_override("margin_top", 14)
	sidebar.add_child(sb_pad)

	var nav_vbox := VBoxContainer.new()
	nav_vbox.add_theme_constant_override("separation", 6)
	sb_pad.add_child(nav_vbox)

	var nav_items := [
		["dashboard", "Dashboard"],
		["squad", "Squad"],
		["tactics", "Tactics"],
		["table", "League Table"],
		["fixtures", "Fixtures"],
		["transfers", "Transfers"],
		["club_info", "Club Info"],
	]
	for item in nav_items:
		var key: String = item[0]
		var lbl: String = item[1]
		var b := Button.new()
		b.text = lbl
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.pressed.connect(func(): _switch_view(key))
		nav_vbox.add_child(b)
		_nav_buttons[key] = b

	var content_pad := MarginContainer.new()
	content_pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	content_pad.size_flags_vertical = Control.SIZE_EXPAND_FILL
	content_pad.add_theme_constant_override("margin_left", 16)
	content_pad.add_theme_constant_override("margin_right", 16)
	content_pad.add_theme_constant_override("margin_top", 14)
	content_pad.add_theme_constant_override("margin_bottom", 14)
	body.add_child(content_pad)

	_content_container = Control.new()
	_content_container.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_content_container.size_flags_vertical = Control.SIZE_EXPAND_FILL
	content_pad.add_child(_content_container)

	_build_dashboard_view()
	_build_squad_view()
	_build_profile_view()
	_build_tactics_view()
	_build_table_view()
	_build_fixtures_view()
	_build_transfers_view()
	_build_club_info_view()

	_match_view = MatchView.new()
	_match_view.set_anchors_preset(Control.PRESET_FULL_RECT)
	_match_view.match_completed.connect(_on_match_completed)
	_content_container.add_child(_match_view)
	_views["match"] = _match_view


func _enter_career(dash_data: Dictionary) -> void:
	_start_screen.visible = false
	_career_shell.visible = true
	_update_header(dash_data)
	_switch_view("dashboard")


func _update_header(dash: Dictionary) -> void:
	_dashboard_data = dash
	var uc: Dictionary = dash.get("user_club", {})
	_hdr_swatch.color = Color(str(uc.get("primary_color", "#1B4D89")))
	_hdr_club_lbl.text = str(uc.get("name", "Club"))
	_hdr_meta_lbl.text = "%s  •  Pos #%d  •  Matchday %d  •  %s" % [
		str(dash.get("competition_name", "League")),
		int(uc.get("league_position", 1)),
		int(dash.get("current_matchday", 1)),
		str(dash.get("current_date", ""))
	]
	_hdr_fin_lbl.text = "Budget: %s   |   Wages: %s / %s wk" % [
		ThemeBuilder.format_money(int(uc.get("transfer_budget", 0))),
		ThemeBuilder.format_money(int(uc.get("weekly_wage_bill", 0))),
		ThemeBuilder.format_money(int(uc.get("wage_budget_weekly", 0)))
	]
	_hdr_play_btn.disabled = (dash.get("next_fixture", null) == null)


func _switch_view(key: String) -> void:
	for k in _views.keys():
		_views[k].visible = (k == key)
	for k in _nav_buttons.keys():
		var b: Button = _nav_buttons[k]
		if k == key:
			b.add_theme_stylebox_override("normal", ThemeBuilder.make_box(Color("#1E3A5F"), ThemeBuilder.ACCENT_CYAN, 5, 1))
		else:
			b.remove_theme_stylebox_override("normal")

	match key:
		"dashboard": _refresh_dashboard()
		"squad": _refresh_squad()
		"tactics": _refresh_tactics()
		"table": _refresh_table()
		"fixtures": _refresh_fixtures()
		"transfers": _refresh_transfers()
		"club_info": _refresh_club_info()


func _on_save_career() -> void:
	var uc: Dictionary = _dashboard_data.get("user_club", {})
	var slot := str(uc.get("short_name", "career")).to_lower() + "_career"
	var resp := EngineClient.call_rpc("save_career", {"slot_name": slot})
	if resp.has("result"):
		_status_toast.text = "Saved to saves/%s.db" % slot
	else:
		_status_toast.text = "Save failed!"


func _on_play_next_match() -> void:
	var resp := EngineClient.call_rpc("start_next_match", {})
	if resp.has("result"):
		_switch_view("match")
		_match_view.begin_match(resp["result"])
		_hdr_play_btn.disabled = true
	else:
		_status_toast.text = str(resp.get("error", "Cannot start match"))


func _on_match_completed(res: Dictionary) -> void:
	if res.has("dashboard"):
		_update_header(res["dashboard"])
	_status_toast.text = "Matchday completed & table updated!"
	_switch_view("dashboard")


# ==============================================================================
# VIEW 1: DASHBOARD
# ==============================================================================
func _build_dashboard_view() -> void:
	var scroll := ScrollContainer.new()
	scroll.set_anchors_preset(Control.PRESET_FULL_RECT)
	_content_container.add_child(scroll)
	_dashboard_vbox = VBoxContainer.new()
	_dashboard_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_dashboard_vbox.add_theme_constant_override("separation", 14)
	scroll.add_child(_dashboard_vbox)
	_views["dashboard"] = scroll


func _refresh_dashboard() -> void:
	var resp := EngineClient.call_rpc("get_dashboard", {})
	if not resp.has("result"):
		return
	var d: Dictionary = resp["result"]
	_update_header(d)

	for c in _dashboard_vbox.get_children():
		c.queue_free()

	var uc: Dictionary = d.get("user_club", {})
	var top_grid := HBoxContainer.new()
	top_grid.add_theme_constant_override("separation", 14)
	_dashboard_vbox.add_child(top_grid)

	# Card 1: Next Fixture
	var fx_card := _make_card("Next Fixture")
	fx_card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top_grid.add_child(fx_card)
	var fx_v: VBoxContainer = fx_card.get_meta("body")
	var nf = d.get("next_fixture", null)
	if nf != null:
		var vs_lbl := Label.new()
		vs_lbl.text = "%s  vs  %s" % [str(nf["home_name"]), str(nf["away_name"])]
		vs_lbl.add_theme_font_size_override("font_size", 18)
		fx_v.add_child(vs_lbl)
		var sub := Label.new()
		sub.text = "Matchday %d  •  %s  •  %s" % [int(nf["matchday"]), str(nf["date"]), "HOME" if bool(nf["is_home"]) else "AWAY"]
		sub.add_theme_color_override("font_color", ThemeBuilder.ACCENT_CYAN)
		fx_v.add_child(sub)
		var play_btn := Button.new()
		play_btn.text = "Go to Live 2D Match ▶"
		ThemeBuilder.style_primary_button(play_btn)
		play_btn.pressed.connect(_on_play_next_match)
		fx_v.add_child(play_btn)
	else:
		var done_lbl := Label.new()
		done_lbl.text = "Season complete! Review final standings and club statistics."
		fx_v.add_child(done_lbl)

	# Card 2: Club Snapshot & Finances
	var fin_card := _make_card("Club Status & Finances")
	fin_card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top_grid.add_child(fin_card)
	var fin_v: VBoxContainer = fin_card.get_meta("body")
	for line in [
		"Board Expectation: %s" % str(uc.get("board_expectation", "")),
		"League Position: #%d" % int(uc.get("league_position", 1)),
		"Club Balance: %s" % ThemeBuilder.format_money(int(uc.get("balance", 0))),
		"Transfer Budget: %s" % ThemeBuilder.format_money(int(uc.get("transfer_budget", 0))),
		"Weekly Wages: %s / %s" % [ThemeBuilder.format_money(int(uc.get("weekly_wage_bill", 0))), ThemeBuilder.format_money(int(uc.get("wage_budget_weekly", 0)))],
	]:
		var l := Label.new()
		l.text = line
		fin_v.add_child(l)

	# Bottom Row: Top Standings + Club News
	var bot_grid := HBoxContainer.new()
	bot_grid.add_theme_constant_override("separation", 14)
	_dashboard_vbox.add_child(bot_grid)

	var tbl_card := _make_card("League Standings (Top 8)")
	tbl_card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bot_grid.add_child(tbl_card)
	var tbl_v: VBoxContainer = tbl_card.get_meta("body")
	for row in d.get("top_table", []):
		var l := Label.new()
		l.text = "%2d. %-22s  P:%2d  GD:%+3d  Pts:%2d" % [
			int(row["position"]), str(row["club_name"]), int(row["played"]), int(row["goal_difference"]), int(row["points"])
		]
		if str(row["club_id"]) == str(uc.get("id", "")):
			l.add_theme_color_override("font_color", ThemeBuilder.ACCENT_GREEN)
		tbl_v.add_child(l)

	var news_card := _make_card("Latest Club News & Match Reports")
	news_card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bot_grid.add_child(news_card)
	var news_v: VBoxContainer = news_card.get_meta("body")
	for item in d.get("news", []):
		var hl := Label.new()
		hl.text = "[%s] %s" % [str(item["date"]), str(item["headline"])]
		hl.add_theme_color_override("font_color", ThemeBuilder.ACCENT_CYAN)
		news_v.add_child(hl)
		var bd := Label.new()
		bd.text = str(item["body"])
		bd.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		bd.add_theme_color_override("font_color", ThemeBuilder.TEXT_SECONDARY)
		news_v.add_child(bd)


# ==============================================================================
# VIEW 2: SQUAD TABLE
# ==============================================================================
func _build_squad_view() -> void:
	var vbox := VBoxContainer.new()
	vbox.set_anchors_preset(Control.PRESET_FULL_RECT)
	vbox.add_theme_constant_override("separation", 8)
	_content_container.add_child(vbox)

	var hdr := Label.new()
	hdr.text = "First Team Squad  (Click any player to inspect full profile, attributes & contract)"
	hdr.add_theme_font_size_override("font_size", 17)
	vbox.add_child(hdr)

	_squad_tree = Tree.new()
	_squad_tree.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_squad_tree.columns = 11
	_squad_tree.column_titles_visible = true
	_squad_tree.hide_root = true
	var cols := ["#", "Name", "Pos", "Age", "Ability", "Pot. Est.", "Cond", "Wage/wk", "Value", "Apps (G/A)", "Avg Rat"]
	for i in range(cols.size()):
		_squad_tree.set_column_title(i, cols[i])
	_squad_tree.set_column_custom_minimum_width(0, 42)
	_squad_tree.set_column_custom_minimum_width(1, 200)
	_squad_tree.set_column_custom_minimum_width(2, 55)
	_squad_tree.item_selected.connect(_on_squad_player_selected)
	vbox.add_child(_squad_tree)
	_views["squad"] = vbox


func _refresh_squad() -> void:
	var resp := EngineClient.call_rpc("get_squad", {})
	if not resp.has("result"):
		return
	_squad_players = resp["result"].get("players", [])
	_squad_tree.clear()
	var root := _squad_tree.create_item()
	for p in _squad_players:
		var it := _squad_tree.create_item(root)
		it.set_metadata(0, str(p["id"]))
		var est: Dictionary = p.get("scout_estimate", {})
		it.set_text(0, str(int(p["shirt_number"])))
		it.set_text(1, str(p["name"]))
		it.set_text(2, str(p["position"]))
		it.set_text(3, str(int(p["age"])))
		it.set_text(4, str(int(p["current_ability"])))
		it.set_text(5, "%d-%d" % [int(est.get("potential_low", 100)), int(est.get("potential_high", 140))])
		var cond_pct := int(round(float(p["condition"]) * 100.0))
		it.set_text(6, "%d%%" % cond_pct)
		it.set_custom_color(6, ThemeBuilder.ACCENT_GREEN if cond_pct >= 80 else ThemeBuilder.ACCENT_AMBER)
		it.set_text(7, ThemeBuilder.format_money(int(p["weekly_wage"])))
		it.set_text(8, ThemeBuilder.format_money(int(p["market_value"])))
		it.set_text(9, "%d (%d/%d)" % [int(p["appearances"]), int(p["goals"]), int(p["assists"])])
		var rat := float(p["avg_rating"])
		it.set_text(10, "%.2f" % rat if rat > 0.0 else "-")


func _on_squad_player_selected() -> void:
	var sel := _squad_tree.get_selected()
	if sel == null:
		return
	var pid := str(sel.get_metadata(0))
	_open_player_profile(pid)


# ==============================================================================
# VIEW 3: PLAYER PROFILE (3-COLUMN ATTRIBUTES + CONTRACT RENEWAL + STATS)
# ==============================================================================
func _build_profile_view() -> void:
	var scroll := ScrollContainer.new()
	scroll.set_anchors_preset(Control.PRESET_FULL_RECT)
	_content_container.add_child(scroll)
	_profile_vbox = VBoxContainer.new()
	_profile_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_profile_vbox.add_theme_constant_override("separation", 12)
	scroll.add_child(_profile_vbox)
	_views["profile"] = scroll


func _open_player_profile(player_id: String) -> void:
	var resp := EngineClient.call_rpc("get_player_profile", {"player_id": player_id})
	if not resp.has("result"):
		return
	_switch_view("profile")
	for c in _profile_vbox.get_children():
		c.queue_free()

	var data: Dictionary = resp["result"]
	var p: Dictionary = data["player"]
	var est: Dictionary = data["scout_estimate"]

	var top_bar := HBoxContainer.new()
	_profile_vbox.add_child(top_bar)
	var back_btn := Button.new()
	back_btn.text = "← Back to Squad"
	back_btn.pressed.connect(func(): _switch_view("squad"))
	top_bar.add_child(back_btn)

	var header := Label.new()
	header.text = "  #%d %s  (%s)  —  %s  |  Age %d  |  %s  |  %dcm / %dkg  |  Foot: %s" % [
		int(p["shirt_number"]), str(p["name"]), str(p["position"]), str(data["club_name"]),
		int(data["age"]), str(p["nationality"]), int(p["height_cm"]), int(p["weight_kg"]), str(p["preferred_foot"])
	]
	header.add_theme_font_size_override("font_size", 18)
	top_bar.add_child(header)

	# Summary + Contract Row
	var info_row := HBoxContainer.new()
	info_row.add_theme_constant_override("separation", 12)
	_profile_vbox.add_child(info_row)

	var bio_card := _make_card("Ability, Scouting & Personality")
	bio_card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	info_row.add_child(bio_card)
	var bv: VBoxContainer = bio_card.get_meta("body")
	var pers: Dictionary = p["personality"]
	for line in [
		"Current Ability: %d / 200   |   Scouted Potential Range: %d – %d (%.0f%% conf.)" % [
			int(data["current_ability"]), int(est["potential_low"]), int(est["potential_high"]), float(est["confidence"]) * 100.0
		],
		"Market Value: %s   |   Condition: %.0f%%   |   Morale: %.0f%%" % [
			ThemeBuilder.format_money(int(data["market_value"])), float(p["condition"]) * 100.0, float(p["morale"]) * 100.0
		],
		"Personality — Prof: %d | Amb: %d | Det: %d | Cons: %d | Temp: %d" % [
			int(pers["professionalism"]), int(pers["ambition"]), int(pers["determination"]), int(pers["consistency"]), int(pers["temperament"])
		],
	]:
		var l := Label.new()
		l.text = line
		bv.add_child(l)

	var con_card := _make_card("Contract & Renewal")
	con_card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	info_row.add_child(con_card)
	var cv: VBoxContainer = con_card.get_meta("body")
	var con: Dictionary = p["contract"]
	var cl := Label.new()
	cl.text = "Salary: %s / week   |   Expires: %d" % [ThemeBuilder.format_money(int(con["weekly_wage"])), int(con["expiry_year"])]
	cv.add_child(cl)

	if bool(data.get("is_user_player", false)):
		var r_row := HBoxContainer.new()
		r_row.add_theme_constant_override("separation", 8)
		cv.add_child(r_row)
		var wage_in := LineEdit.new()
		wage_in.text = str(int(con["weekly_wage"]) + 2000)
		wage_in.custom_minimum_size = Vector2(110, 0)
		r_row.add_child(wage_in)
		var yrs_opt := OptionButton.new()
		for y in [2, 3, 4, 5]:
			yrs_opt.add_item("%d yrs" % y, y)
		yrs_opt.select(1)
		r_row.add_child(yrs_opt)
		var ren_lbl := Label.new()
		var ren_btn := Button.new()
		ren_btn.text = "Offer New Contract"
		ren_btn.pressed.connect(func():
			var w := int(wage_in.text) if wage_in.text.is_valid_int() else int(con["weekly_wage"])
			var yrs := yrs_opt.get_selected_id()
			var r := EngineClient.call_rpc("renew_contract", {"player_id": player_id, "weekly_wage": w, "contract_years": yrs})
			if r.has("result"):
				ren_lbl.text = str(r["result"]["message"])
				ren_lbl.add_theme_color_override("font_color", ThemeBuilder.ACCENT_GREEN if bool(r["result"]["accepted"]) else ThemeBuilder.ACCENT_RED)
		)
		r_row.add_child(ren_btn)
		cv.add_child(ren_lbl)

	# 3-Column Football Manager Attribute Grid (Technical / Mental / Physical)
	var attr_cols := HBoxContainer.new()
	attr_cols.add_theme_constant_override("separation", 12)
	_profile_vbox.add_child(attr_cols)

	_add_attr_panel(attr_cols, "Technical", p["technical"], [
		["Finishing", "finishing"], ["Passing", "passing"], ["First Touch", "first_touch"],
		["Dribbling", "dribbling"], ["Crossing", "crossing"], ["Tackling", "tackling"],
		["Heading", "heading"], ["Long Shots", "long_shots"], ["Technique", "technique"],
		["GK Reflexes", "gk_reflexes"], ["GK Handling", "gk_handling"], ["GK Positioning", "gk_positioning"],
	])
	_add_attr_panel(attr_cols, "Mental", p["mental"], [
		["Decisions", "decisions"], ["Anticipation", "anticipation"], ["Vision", "vision"],
		["Composure", "composure"], ["Positioning", "positioning"], ["Concentration", "concentration"],
		["Teamwork", "teamwork"], ["Work Rate", "work_rate"], ["Off The Ball", "off_the_ball"],
	])
	_add_attr_panel(attr_cols, "Physical", p["physical"], [
		["Acceleration", "acceleration"], ["Pace", "pace"], ["Stamina", "stamina"],
		["Strength", "strength"], ["Agility", "agility"], ["Balance", "balance"], ["Jumping", "jumping"],
	])

	# Season Performance Statistics
	var st: Dictionary = p["season_stats"]
	var st_card := _make_card("Current Season Statistics (Derived from Simulated Match Events)")
	_profile_vbox.add_child(st_card)
	var sv: VBoxContainer = st_card.get_meta("body")
	var sl := Label.new()
	var p_acc: float = (float(st["passes_completed"]) / maxf(1.0, float(st["passes_attempted"]))) * 100.0
	sl.text = "Apps: %d  |  Mins: %d  |  Goals: %d (xG %.2f)  |  Assists: %d (xA %.2f)  |  Pass Acc: %.0f%%  |  Key Passes: %d  |  Tackles Won: %d  |  Int: %d  |  Saves: %d" % [
		int(st["appearances"]), int(st["minutes_played"]), int(st["goals"]), float(st["xg"]),
		int(st["assists"]), float(st["xa"]), p_acc, int(st["key_passes"]),
		int(st["tackles_won"]), int(st["interceptions"]), int(st["saves"])
	]
	sv.add_child(sl)


func _add_attr_panel(parent: Control, title: String, dict: Dictionary, pairs: Array) -> void:
	var card := _make_card(title)
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(card)
	var v: VBoxContainer = card.get_meta("body")
	for pair in pairs:
		var row := HBoxContainer.new()
		var n := Label.new()
		n.text = pair[0]
		n.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		n.add_theme_color_override("font_color", ThemeBuilder.TEXT_SECONDARY)
		row.add_child(n)
		var val := int(dict.get(pair[1], 10))
		var vl := Label.new()
		vl.text = "%2d" % val
		vl.add_theme_color_override("font_color", ThemeBuilder.attr_color(val))
		row.add_child(vl)
		v.add_child(row)


# ==============================================================================
# VIEW 4: TACTICS BOARD & LINEUP EDITOR
# ==============================================================================
func _build_tactics_view() -> void:
	var hbox := HBoxContainer.new()
	hbox.set_anchors_preset(Control.PRESET_FULL_RECT)
	hbox.add_theme_constant_override("separation", 14)
	_content_container.add_child(hbox)

	# Left: Visual 2D Formation Pitch
	var left := VBoxContainer.new()
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 1.15
	left.add_theme_constant_override("separation", 8)
	hbox.add_child(left)

	var top_bar := HBoxContainer.new()
	top_bar.add_theme_constant_override("separation", 8)
	left.add_child(top_bar)
	var fl := Label.new()
	fl.text = "Formation:"
	top_bar.add_child(fl)
	_tactics_form_opt = OptionButton.new()
	_tactics_form_opt.item_selected.connect(_on_formation_changed)
	top_bar.add_child(_tactics_form_opt)

	var auto_btn := Button.new()
	auto_btn.text = "Auto-Pick Best XI"
	auto_btn.pressed.connect(_on_auto_pick_lineup)
	top_bar.add_child(auto_btn)

	_tactics_pitch = TacticsPitchPreview.new()
	_tactics_pitch.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_tactics_pitch.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.add_child(_tactics_pitch)

	# Center: Starting XI Role & Player Assignment
	var mid_card := _make_card("Starting XI — Player & Role Assignment")
	mid_card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	mid_card.size_flags_stretch_ratio = 1.4
	hbox.add_child(mid_card)
	var mid_scroll := ScrollContainer.new()
	mid_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	(mid_card.get_meta("body") as VBoxContainer).add_child(mid_scroll)
	_tactics_slot_list = VBoxContainer.new()
	_tactics_slot_list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_tactics_slot_list.add_theme_constant_override("separation", 6)
	mid_scroll.add_child(_tactics_slot_list)

	# Right: Team Instructions
	var right_card := _make_card("Team Tactical Instructions")
	right_card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right_card.size_flags_stretch_ratio = 1.0
	hbox.add_child(right_card)
	var rv: VBoxContainer = right_card.get_meta("body")

	_tactics_inst_controls["mentality"] = _add_inst_opt(rv, "Team Mentality", MENTALITIES)
	_tactics_inst_controls["defensive_line"] = _add_inst_opt(rv, "Defensive Line", DEF_LINES)
	_tactics_inst_controls["pressing_intensity"] = _add_inst_opt(rv, "Pressing Intensity", PRESSINGS)
	_tactics_inst_controls["playing_width"] = _add_inst_opt(rv, "Playing Width", WIDTHS)
	_tactics_inst_controls["passing_directness"] = _add_inst_opt(rv, "Passing Directness", DIRECTNESS)
	_tactics_inst_controls["tempo"] = _add_inst_opt(rv, "Tempo", TEMPOS)

	for chk_pair in [["counter_attack", "Counter-Attack on Transitions"], ["play_out_from_back", "Play Out From the Back"], ["offside_trap", "Use Offside Trap"]]:
		var cb := CheckBox.new()
		cb.text = chk_pair[1]
		rv.add_child(cb)
		_tactics_inst_controls[chk_pair[0]] = cb

	var save_tac_btn := Button.new()
	save_tac_btn.text = "Save Tactical Setup"
	ThemeBuilder.style_primary_button(save_tac_btn, Color("#2563EB"))
	save_tac_btn.pressed.connect(_save_tactics_to_engine)
	rv.add_child(save_tac_btn)

	_views["tactics"] = hbox


func _add_inst_opt(parent: Control, label_txt: String, items: Array) -> OptionButton:
	var l := Label.new()
	l.text = label_txt
	l.add_theme_color_override("font_color", ThemeBuilder.TEXT_SECONDARY)
	parent.add_child(l)
	var o := OptionButton.new()
	for it in items:
		o.add_item(str(it))
	parent.add_child(o)
	return o


func _refresh_tactics() -> void:
	var sq_resp := EngineClient.call_rpc("get_squad", {})
	if sq_resp.has("result"):
		_squad_players = sq_resp["result"].get("players", [])

	var resp := EngineClient.call_rpc("get_tactics", {})
	if not resp.has("result"):
		return
	var res: Dictionary = resp["result"]
	_current_tactics = res["tactics"]
	_available_roles = res.get("roles", [])

	_tactics_form_opt.clear()
	var forms: Array = res.get("formations", [])
	var cur_form := str(_current_tactics.get("formation_name", "4-3-3"))
	for i in range(forms.size()):
		_tactics_form_opt.add_item(str(forms[i]))
		if str(forms[i]) == cur_form:
			_tactics_form_opt.select(i)

	_render_tactics_editor()


func _render_tactics_editor() -> void:
	var uc: Dictionary = _dashboard_data.get("user_club", {})
	_tactics_pitch.update_data(
		_current_tactics.get("slots", []),
		_squad_players,
		str(uc.get("primary_color", "#1B4D89")),
		str(uc.get("secondary_color", "#FFFFFF"))
	)

	for c in _tactics_slot_list.get_children():
		c.queue_free()

	var slots: Array = _current_tactics.get("slots", [])
	for i in range(slots.size()):
		var slot: Dictionary = slots[i]
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)

		var pos_lbl := Label.new()
		pos_lbl.text = "%-4s" % str(slot["label"])
		pos_lbl.custom_minimum_size = Vector2(44, 0)
		pos_lbl.add_theme_color_override("font_color", ThemeBuilder.ACCENT_CYAN)
		row.add_child(pos_lbl)

		var p_opt := OptionButton.new()
		p_opt.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var cur_pid := str(slot.get("player_id", ""))
		for pi in range(_squad_players.size()):
			var p: Dictionary = _squad_players[pi]
			p_opt.add_item("#%d %s (%s, CA %d)" % [int(p["shirt_number"]), p["name"], p["position"], int(p["current_ability"])])
			p_opt.set_item_metadata(pi, str(p["id"]))
			if str(p["id"]) == cur_pid:
				p_opt.select(pi)
		var slot_idx := i
		p_opt.item_selected.connect(func(sel_i):
			_current_tactics["slots"][slot_idx]["player_id"] = str(p_opt.get_item_metadata(sel_i))
			_tactics_pitch.update_data(_current_tactics["slots"], _squad_players, str(uc.get("primary_color", "#1B4D89")), str(uc.get("secondary_color", "#FFFFFF")))
		)
		row.add_child(p_opt)

		var r_opt := OptionButton.new()
		r_opt.custom_minimum_size = Vector2(155, 0)
		var cur_role := str(slot.get("role", "CentralMidfielder"))
		for ri in range(_available_roles.size()):
			var r: Dictionary = _available_roles[ri]
			r_opt.add_item(str(r["label"]))
			r_opt.set_item_metadata(ri, str(r["id"]))
			if str(r["id"]) == cur_role:
				r_opt.select(ri)
		r_opt.item_selected.connect(func(sel_i):
			_current_tactics["slots"][slot_idx]["role"] = str(r_opt.get_item_metadata(sel_i))
		)
		row.add_child(r_opt)
		_tactics_slot_list.add_child(row)

	var ins: Dictionary = _current_tactics.get("instructions", {})
	for key in ["mentality", "defensive_line", "pressing_intensity", "playing_width", "passing_directness", "tempo"]:
		var opt: OptionButton = _tactics_inst_controls[key]
		var target := str(ins.get(key, ""))
		for idx in range(opt.item_count):
			if opt.get_item_text(idx) == target:
				opt.select(idx)
				break
	for bkey in ["counter_attack", "play_out_from_back", "offside_trap"]:
		var cb: CheckBox = _tactics_inst_controls[bkey]
		cb.button_pressed = bool(ins.get(bkey, false))


func _on_formation_changed(idx: int) -> void:
	var fname := _tactics_form_opt.get_item_text(idx)
	var resp := EngineClient.call_rpc("change_formation", {"formation_name": fname})
	if resp.has("result"):
		_current_tactics = resp["result"]["tactics"]
		_render_tactics_editor()
		_status_toast.text = "Formation switched to " + fname


func _on_auto_pick_lineup() -> void:
	var resp := EngineClient.call_rpc("set_tactics", {"tactics": _current_tactics, "auto_pick": true})
	if resp.has("result"):
		_current_tactics = resp["result"]["tactics"]
		_render_tactics_editor()
		_status_toast.text = "Best XI auto-selected!"


func _save_tactics_to_engine() -> void:
	var ins: Dictionary = _current_tactics.get("instructions", {})
	for key in ["mentality", "defensive_line", "pressing_intensity", "playing_width", "passing_directness", "tempo"]:
		var opt: OptionButton = _tactics_inst_controls[key]
		ins[key] = opt.get_item_text(opt.selected)
	for bkey in ["counter_attack", "play_out_from_back", "offside_trap"]:
		var cb: CheckBox = _tactics_inst_controls[bkey]
		ins[bkey] = cb.button_pressed
	_current_tactics["instructions"] = ins

	var resp := EngineClient.call_rpc("set_tactics", {"tactics": _current_tactics, "auto_pick": false})
	if resp.has("result"):
		_status_toast.text = "Tactics saved and active for next match!"


# ==============================================================================
# VIEW 5: LEAGUE TABLE
# ==============================================================================
func _build_table_view() -> void:
	var vbox := VBoxContainer.new()
	vbox.set_anchors_preset(Control.PRESET_FULL_RECT)
	vbox.add_theme_constant_override("separation", 8)
	_content_container.add_child(vbox)

	var hdr := Label.new()
	hdr.text = "Valoria Premier League — Standings  (Green: Continental Spots  |  Red: Relegation Zone)"
	hdr.add_theme_font_size_override("font_size", 17)
	vbox.add_child(hdr)

	_table_tree = Tree.new()
	_table_tree.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_table_tree.columns = 11
	_table_tree.column_titles_visible = true
	_table_tree.hide_root = true
	var cols := ["Pos", "Club", "P", "W", "D", "L", "GF", "GA", "GD", "Pts", "Form"]
	for i in range(cols.size()):
		_table_tree.set_column_title(i, cols[i])
	_table_tree.set_column_custom_minimum_width(1, 240)
	vbox.add_child(_table_tree)
	_views["table"] = vbox


func _refresh_table() -> void:
	var resp := EngineClient.call_rpc("get_league_table", {})
	if not resp.has("result"):
		return
	var rows: Array = resp["result"].get("table", [])
	var uid := str(resp["result"].get("user_club_id", ""))
	_table_tree.clear()
	var root := _table_tree.create_item()
	for r in rows:
		var it := _table_tree.create_item(root)
		it.set_text(0, str(int(r["position"])))
		it.set_text(1, str(r["club_name"]))
		it.set_text(2, str(int(r["played"])))
		it.set_text(3, str(int(r["won"])))
		it.set_text(4, str(int(r["drawn"])))
		it.set_text(5, str(int(r["lost"])))
		it.set_text(6, str(int(r["goals_for"])))
		it.set_text(7, str(int(r["goals_against"])))
		it.set_text(8, "%+d" % int(r["goal_difference"]))
		it.set_text(9, str(int(r["points"])))
		var form_arr: Array = r.get("recent_form", [])
		var form_str := ""
		for ch in form_arr:
			form_str += str(ch) + " "
		it.set_text(10, form_str.strip_edges())

		var zone := str(r.get("zone", "Safe"))
		if zone == "Champion":
			it.set_custom_color(0, Color("#FACC15"))
		elif zone == "Continental":
			it.set_custom_color(0, ThemeBuilder.ACCENT_GREEN)
		elif zone == "Relegation":
			it.set_custom_color(0, ThemeBuilder.ACCENT_RED)
		if str(r["club_id"]) == uid:
			it.set_custom_color(1, ThemeBuilder.ACCENT_CYAN)
			it.set_custom_color(9, ThemeBuilder.ACCENT_CYAN)


# ==============================================================================
# VIEW 6: FIXTURES & RESULTS
# ==============================================================================
func _build_fixtures_view() -> void:
	var vbox := VBoxContainer.new()
	vbox.set_anchors_preset(Control.PRESET_FULL_RECT)
	vbox.add_theme_constant_override("separation", 8)
	_content_container.add_child(vbox)

	var top := HBoxContainer.new()
	vbox.add_child(top)
	var hdr := Label.new()
	hdr.text = "Season Fixtures & Results"
	hdr.add_theme_font_size_override("font_size", 17)
	hdr.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(hdr)

	_fixtures_only_user_chk = CheckBox.new()
	_fixtures_only_user_chk.text = "Show Only My Club"
	_fixtures_only_user_chk.button_pressed = true
	_fixtures_only_user_chk.toggled.connect(func(_v): _refresh_fixtures())
	top.add_child(_fixtures_only_user_chk)

	_fixtures_tree = Tree.new()
	_fixtures_tree.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_fixtures_tree.columns = 6
	_fixtures_tree.column_titles_visible = true
	_fixtures_tree.hide_root = true
	var cols := ["MD", "Date", "Home", "Score", "Away", "xG"]
	for i in range(cols.size()):
		_fixtures_tree.set_column_title(i, cols[i])
	_fixtures_tree.set_column_custom_minimum_width(2, 220)
	_fixtures_tree.set_column_custom_minimum_width(4, 220)
	vbox.add_child(_fixtures_tree)
	_views["fixtures"] = vbox


func _refresh_fixtures() -> void:
	var resp := EngineClient.call_rpc("get_fixtures", {"only_user": _fixtures_only_user_chk.button_pressed})
	if not resp.has("result"):
		return
	_fixtures_tree.clear()
	var root := _fixtures_tree.create_item()
	for f in resp["result"].get("fixtures", []):
		var it := _fixtures_tree.create_item(root)
		it.set_text(0, "MD %d" % int(f["matchday"]))
		it.set_text(1, str(f["date"]))
		it.set_text(2, str(f["home_name"]))
		if str(f["status"]) == "Completed":
			it.set_text(3, "%d - %d" % [int(f["home_goals"]), int(f["away_goals"])])
			it.set_text(5, "%.2f - %.2f" % [float(f["home_xg"]), float(f["away_xg"])])
		else:
			it.set_text(3, "vs")
			it.set_text(5, "-")
		it.set_text(4, str(f["away_name"]))
		if bool(f.get("is_user_match", false)):
			it.set_custom_color(3, ThemeBuilder.ACCENT_CYAN)


# ==============================================================================
# VIEW 7: TRANSFER MARKET & NEGOTIATIONS
# ==============================================================================
func _build_transfers_view() -> void:
	var vbox := VBoxContainer.new()
	vbox.set_anchors_preset(Control.PRESET_FULL_RECT)
	vbox.add_theme_constant_override("separation", 10)
	_content_container.add_child(vbox)

	var top := HBoxContainer.new()
	top.add_theme_constant_override("separation", 10)
	vbox.add_child(top)

	_transfers_budget_lbl = Label.new()
	_transfers_budget_lbl.add_theme_font_size_override("font_size", 15)
	_transfers_budget_lbl.add_theme_color_override("font_color", ThemeBuilder.ACCENT_GREEN)
	_transfers_budget_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(_transfers_budget_lbl)

	_transfers_search = LineEdit.new()
	_transfers_search.placeholder_text = "Search player..."
	_transfers_search.custom_minimum_size = Vector2(180, 0)
	_transfers_search.text_submitted.connect(func(_t): _refresh_transfers())
	top.add_child(_transfers_search)

	_transfers_pos_opt = OptionButton.new()
	for p in ["ALL", "GK", "LB", "CB", "RB", "DM", "CM", "AM", "LW", "RW", "ST"]:
		_transfers_pos_opt.add_item(p)
	_transfers_pos_opt.item_selected.connect(func(_i): _refresh_transfers())
	top.add_child(_transfers_pos_opt)

	_transfers_free_chk = CheckBox.new()
	_transfers_free_chk.text = "Free Agents Only"
	_transfers_free_chk.toggled.connect(func(_v): _refresh_transfers())
	top.add_child(_transfers_free_chk)

	var search_btn := Button.new()
	search_btn.text = "Filter"
	search_btn.pressed.connect(_refresh_transfers)
	top.add_child(search_btn)

	var split := HBoxContainer.new()
	split.size_flags_vertical = Control.SIZE_EXPAND_FILL
	split.add_theme_constant_override("separation", 12)
	vbox.add_child(split)

	_transfers_tree = Tree.new()
	_transfers_tree.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_transfers_tree.size_flags_stretch_ratio = 2.0
	_transfers_tree.columns = 8
	_transfers_tree.column_titles_visible = true
	_transfers_tree.hide_root = true
	var cols := ["Player", "Pos", "Age", "Club", "Scouted CA", "Scouted PA", "Value", "Wage"]
	for i in range(cols.size()):
		_transfers_tree.set_column_title(i, cols[i])
	_transfers_tree.set_column_custom_minimum_width(0, 180)
	_transfers_tree.set_column_custom_minimum_width(3, 160)
	_transfers_tree.item_selected.connect(_on_transfer_target_selected)
	split.add_child(_transfers_tree)

	var offer_card := _make_card("Transfer / Loan Negotiation")
	offer_card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	offer_card.size_flags_stretch_ratio = 1.0
	split.add_child(offer_card)
	_transfers_offer_box = offer_card.get_meta("body")

	_views["transfers"] = vbox


func _refresh_transfers() -> void:
	var resp := EngineClient.call_rpc("get_transfer_market", {
		"query": _transfers_search.text,
		"position": _transfers_pos_opt.get_item_text(_transfers_pos_opt.selected),
		"free_agents_only": _transfers_free_chk.button_pressed,
	})
	if not resp.has("result"):
		return
	var res: Dictionary = resp["result"]
	_transfers_budget_lbl.text = "Transfer Budget: %s   |   Wage Room: %s/wk" % [
		ThemeBuilder.format_money(int(res["transfer_budget"])),
		ThemeBuilder.format_money(int(res["wage_budget_weekly"]) - int(res["current_wage_bill"]))
	]

	_transfers_tree.clear()
	var root := _transfers_tree.create_item()
	for p in res.get("players", []):
		var it := _transfers_tree.create_item(root)
		it.set_metadata(0, p)
		var est: Dictionary = p["scout_estimate"]
		it.set_text(0, str(p["name"]))
		it.set_text(1, str(p["position"]))
		it.set_text(2, str(int(p["age"])))
		it.set_text(3, str(p["club_name"]))
		it.set_text(4, "%d-%d" % [int(est["ability_low"]), int(est["ability_high"])])
		it.set_text(5, "%d-%d" % [int(est["potential_low"]), int(est["potential_high"])])
		it.set_text(6, "FREE" if bool(p["is_free_agent"]) else ThemeBuilder.format_money(int(p["market_value"])))
		it.set_text(7, ThemeBuilder.format_money(int(p["weekly_wage"])))

	_render_offer_panel()


func _on_transfer_target_selected() -> void:
	var sel := _transfers_tree.get_selected()
	if sel == null:
		return
	_transfers_selected_player = sel.get_metadata(0)
	_render_offer_panel()


func _render_offer_panel() -> void:
	for c in _transfers_offer_box.get_children():
		c.queue_free()

	if _transfers_selected_player.is_empty():
		var hint := Label.new()
		hint.text = "Select a player from the transfer market to submit a permanent bid, loan offer, or free-agent contract."
		hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		hint.add_theme_color_override("font_color", ThemeBuilder.TEXT_SECONDARY)
		_transfers_offer_box.add_child(hint)
		return

	var p := _transfers_selected_player
	var hdr := Label.new()
	hdr.text = "%s (%s, Age %d)\nClub: %s  |  Est. Value: %s" % [
		str(p["name"]), str(p["position"]), int(p["age"]), str(p["club_name"]),
		"Free Agent" if bool(p["is_free_agent"]) else ThemeBuilder.format_money(int(p["market_value"]))
	]
	_transfers_offer_box.add_child(hdr)

	var fee_lbl := Label.new()
	fee_lbl.text = "Transfer / Loan Fee ($):"
	_transfers_offer_box.add_child(fee_lbl)
	var fee_in := LineEdit.new()
	var default_fee := 0 if bool(p["is_free_agent"]) else int(float(p["market_value"]) * 1.1)
	fee_in.text = str(default_fee)
	_transfers_offer_box.add_child(fee_in)

	var wage_lbl := Label.new()
	wage_lbl.text = "Proposed Weekly Wage ($):"
	_transfers_offer_box.add_child(wage_lbl)
	var wage_in := LineEdit.new()
	wage_in.text = str(max(12000, int(p["weekly_wage"]) + 4000))
	_transfers_offer_box.add_child(wage_in)

	var loan_chk := CheckBox.new()
	loan_chk.text = "Propose Season Loan Instead"
	loan_chk.disabled = bool(p["is_free_agent"])
	_transfers_offer_box.add_child(loan_chk)

	var resp_lbl := Label.new()
	resp_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART

	var submit_btn := Button.new()
	submit_btn.text = "Submit Official Offer"
	ThemeBuilder.style_primary_button(submit_btn)
	submit_btn.pressed.connect(func():
		var r := EngineClient.call_rpc("make_transfer_offer", {
			"player_id": str(p["id"]),
			"fee": int(fee_in.text) if fee_in.text.is_valid_int() else 0,
			"weekly_wage": int(wage_in.text) if wage_in.text.is_valid_int() else 15000,
			"contract_years": 3,
			"is_loan": loan_chk.button_pressed,
		})
		if r.has("result"):
			var ok := bool(r["result"]["accepted"])
			resp_lbl.text = str(r["result"]["message"])
			resp_lbl.add_theme_color_override("font_color", ThemeBuilder.ACCENT_GREEN if ok else ThemeBuilder.ACCENT_RED)
			if ok:
				var dash := EngineClient.call_rpc("get_dashboard", {})
				if dash.has("result"):
					_update_header(dash["result"])
				_transfers_selected_player = {}
				_refresh_transfers()
	)
	_transfers_offer_box.add_child(submit_btn)
	_transfers_offer_box.add_child(resp_lbl)

	var prof_btn := Button.new()
	prof_btn.text = "View Full Scout Report"
	prof_btn.pressed.connect(func(): _open_player_profile(str(p["id"])))
	_transfers_offer_box.add_child(prof_btn)


# ==============================================================================
# VIEW 8: CLUB INFORMATION
# ==============================================================================
func _build_club_info_view() -> void:
	var scroll := ScrollContainer.new()
	scroll.set_anchors_preset(Control.PRESET_FULL_RECT)
	_content_container.add_child(scroll)
	_club_info_vbox = VBoxContainer.new()
	_club_info_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_club_info_vbox.add_theme_constant_override("separation", 12)
	scroll.add_child(_club_info_vbox)
	_views["club_info"] = scroll


func _refresh_club_info() -> void:
	var resp := EngineClient.call_rpc("get_club_info", {})
	if not resp.has("result"):
		return
	for c in _club_info_vbox.get_children():
		c.queue_free()

	var res: Dictionary = resp["result"]
	var club: Dictionary = res["club"]
	var fin: Dictionary = club["finances"]
	var staff: Dictionary = club["staff"]
	var rec: Dictionary = club["recruitment"]

	var id_card := _make_card("Club Identity & Infrastructure")
	_club_info_vbox.add_child(id_card)
	var iv: VBoxContainer = id_card.get_meta("body")
	for l in [
		"Club: %s (%s) — %s" % [club["name"], club["short_name"], club["country"]],
		"Stadium: %s  (Capacity: %d  |  Supporter Base: %d)" % [club["stadium_name"], int(club["stadium_capacity"]), int(club["supporter_base"])],
		"Reputation: %d / 10000  |  Board Objective: %s" % [int(club["reputation"]), res["board_expectation_label"]],
		"Training Facilities: %d / 20   |   Youth Academy: %d / 20" % [int(club["training_facilities"]), int(club["youth_facilities"])],
		"Squad Size: %d Players" % int(res["squad_size"]),
	]:
		var lbl := Label.new()
		lbl.text = l
		iv.add_child(lbl)

	var staff_card := _make_card("Coaching Staff & Recruitment Philosophy")
	_club_info_vbox.add_child(staff_card)
	var sv: VBoxContainer = staff_card.get_meta("body")
	for l in [
		"Head Coach: %d/20 | Attacking: %d/20 | Defensive: %d/20 | Fitness: %d/20 | GK: %d/20" % [
			int(staff["head_coach_rating"]), int(staff["attacking_coach"]), int(staff["defensive_coach"]),
			int(staff["fitness_coach"]), int(staff["goalkeeping_coach"])
		],
		"Chief Scout: %d/20  |  Head of Youth Development: %d/20" % [int(staff["chief_scout"]), int(staff["head_of_youth"])],
		"Recruitment Targets: Age %d–%d  |  Youth Focus: %.0f%%  |  Domestic Preference: %s" % [
			int(rec["target_age_min"]), int(rec["target_age_max"]), float(rec["youth_focus"]) * 100.0,
			"Yes" if bool(rec["prefer_domestic"]) else "International"
		],
	]:
		var lbl := Label.new()
		lbl.text = l
		sv.add_child(lbl)

	var fin_card := _make_card("Financial Overview")
	_club_info_vbox.add_child(fin_card)
	var fv: VBoxContainer = fin_card.get_meta("body")
	for l in [
		"Overall Club Balance: %s" % ThemeBuilder.format_money(int(fin["balance"])),
		"Transfer Budget Available: %s" % ThemeBuilder.format_money(int(fin["transfer_budget"])),
		"Weekly Wage Bill: %s  /  Budget: %s" % [ThemeBuilder.format_money(int(res["weekly_wage_bill"])), ThemeBuilder.format_money(int(fin["wage_budget_weekly"]))],
		"Season Revenue — Broadcast: %s | Commercial: %s | Season Tickets: %s" % [
			ThemeBuilder.format_money(int(fin["broadcast_revenue"])),
			ThemeBuilder.format_money(int(fin["commercial_revenue"])),
			ThemeBuilder.format_money(int(fin["season_ticket_revenue"]))
		],
		"Transfer Ledger — Spent: %s | Received: %s" % [
			ThemeBuilder.format_money(int(fin["total_transfer_spent"])),
			ThemeBuilder.format_money(int(fin["total_transfer_received"]))
		],
	]:
		var lbl := Label.new()
		lbl.text = l
		fv.add_child(lbl)


# ==============================================================================
# HELPER
# ==============================================================================
func _make_card(title: String) -> PanelContainer:
	var panel := PanelContainer.new()
	panel.add_theme_stylebox_override("panel", ThemeBuilder.make_box(ThemeBuilder.BG_CARD, ThemeBuilder.BORDER_SUBTLE, 8, 1))
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 14)
	pad.add_theme_constant_override("margin_right", 14)
	pad.add_theme_constant_override("margin_top", 12)
	pad.add_theme_constant_override("margin_bottom", 12)
	panel.add_child(pad)

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 6)
	pad.add_child(vbox)

	var hdr := Label.new()
	hdr.text = title
	hdr.add_theme_font_size_override("font_size", 15)
	hdr.add_theme_color_override("font_color", ThemeBuilder.ACCENT_CYAN)
	vbox.add_child(hdr)

	var div := HSeparator.new()
	vbox.add_child(div)

	var body := VBoxContainer.new()
	body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_theme_constant_override("separation", 5)
	vbox.add_child(body)

	panel.set_meta("body", body)
	return panel
