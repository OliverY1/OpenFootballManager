class_name ThemeBuilder
extends RefCounted

# Football Manager inspired dark tactical color palette
const BG_DARK := Color("#0D131F")
const BG_PANEL := Color("#141E30")
const BG_CARD := Color("#1B2840")
const BG_ELEVATED := Color("#233352")
const BORDER_SUBTLE := Color("#2A3B5C")
const BORDER_ACCENT := Color("#3B82F6")
const TEXT_PRIMARY := Color("#F1F5F9")
const TEXT_SECONDARY := Color("#94A3B8")
const TEXT_MUTED := Color("#64748B")
const ACCENT_GREEN := Color("#22C55E")
const ACCENT_CYAN := Color("#38BDF8")
const ACCENT_AMBER := Color("#F59E0B")
const ACCENT_RED := Color("#EF4444")


static func build_theme() -> Theme:
	var t := Theme.new()
	t.default_font_size = 14

	var panel_sb := make_box(BG_PANEL, BORDER_SUBTLE, 6, 1)
	t.set_stylebox("panel", "Panel", panel_sb)
	t.set_stylebox("panel", "PanelContainer", panel_sb)

	var btn_norm := make_box(BG_ELEVATED, BORDER_SUBTLE, 5, 1)
	btn_norm.content_margin_left = 12
	btn_norm.content_margin_right = 12
	btn_norm.content_margin_top = 7
	btn_norm.content_margin_bottom = 7

	var btn_hover := make_box(Color("#2D4268"), BORDER_ACCENT, 5, 1)
	btn_hover.content_margin_left = 12
	btn_hover.content_margin_right = 12
	btn_hover.content_margin_top = 7
	btn_hover.content_margin_bottom = 7

	var btn_press := make_box(Color("#1A2942"), ACCENT_CYAN, 5, 1)
	btn_press.content_margin_left = 12
	btn_press.content_margin_right = 12
	btn_press.content_margin_top = 7
	btn_press.content_margin_bottom = 7

	var btn_dis := make_box(Color("#121A2B"), Color("#1E293B"), 5, 1)
	btn_dis.content_margin_left = 12
	btn_dis.content_margin_right = 12
	btn_dis.content_margin_top = 7
	btn_dis.content_margin_bottom = 7

	t.set_stylebox("normal", "Button", btn_norm)
	t.set_stylebox("hover", "Button", btn_hover)
	t.set_stylebox("pressed", "Button", btn_press)
	t.set_stylebox("disabled", "Button", btn_dis)
	t.set_stylebox("focus", "Button", btn_hover)

	t.set_color("font_color", "Button", TEXT_PRIMARY)
	t.set_color("font_hover_color", "Button", Color.WHITE)
	t.set_color("font_pressed_color", "Button", ACCENT_CYAN)
	t.set_color("font_disabled_color", "Button", TEXT_MUTED)

	t.set_color("font_color", "Label", TEXT_PRIMARY)
	t.set_color("default_color", "RichTextLabel", TEXT_PRIMARY)

	var input_sb := make_box(Color("#0F172A"), BORDER_SUBTLE, 4, 1)
	input_sb.content_margin_left = 8
	input_sb.content_margin_right = 8
	input_sb.content_margin_top = 5
	input_sb.content_margin_bottom = 5
	t.set_stylebox("normal", "LineEdit", input_sb)
	t.set_stylebox("focus", "LineEdit", make_box(Color("#0F172A"), ACCENT_CYAN, 4, 1))
	t.set_color("font_color", "LineEdit", TEXT_PRIMARY)

	t.set_stylebox("normal", "OptionButton", btn_norm)
	t.set_stylebox("hover", "OptionButton", btn_hover)
	t.set_stylebox("pressed", "OptionButton", btn_press)

	var tab_panel := make_box(BG_CARD, BORDER_SUBTLE, 6, 1)
	t.set_stylebox("panel", "TabContainer", tab_panel)

	var tree_bg := make_box(BG_CARD, BORDER_SUBTLE, 6, 1)
	t.set_stylebox("panel", "Tree", tree_bg)
	t.set_color("font_color", "Tree", TEXT_PRIMARY)
	t.set_color("title_button_color", "Tree", TEXT_SECONDARY)

	return t


static func make_box(bg: Color, border: Color, radius: int = 6, border_w: int = 1) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = bg
	sb.border_color = border
	sb.set_border_width_all(border_w)
	sb.set_corner_radius_all(radius)
	return sb


static func style_primary_button(btn: Button, bg: Color = Color("#16A34A")) -> void:
	var norm := make_box(bg, bg.lightened(0.2), 6, 1)
	norm.content_margin_left = 16
	norm.content_margin_right = 16
	norm.content_margin_top = 9
	norm.content_margin_bottom = 9
	var hov := make_box(bg.lightened(0.12), Color.WHITE, 6, 1)
	hov.content_margin_left = 16
	hov.content_margin_right = 16
	hov.content_margin_top = 9
	hov.content_margin_bottom = 9
	btn.add_theme_stylebox_override("normal", norm)
	btn.add_theme_stylebox_override("hover", hov)
	btn.add_theme_stylebox_override("pressed", norm)
	btn.add_theme_color_override("font_color", Color.WHITE)


static func attr_color(val: int) -> Color:
	if val >= 17:
		return Color("#22D3EE") # Elite cyan
	elif val >= 14:
		return Color("#4ADE80") # Strong green
	elif val >= 10:
		return Color("#FBBF24") # Solid amber
	else:
		return Color("#94A3B8") # Low grey


static func format_money(amount: int) -> String:
	var sign := "-" if amount < 0 else ""
	var abs_val: float = abs(float(amount))
	if abs_val >= 1_000_000.0:
		return "%s$%.2fM" % [sign, abs_val / 1_000_000.0]
	elif abs_val >= 1_000.0:
		return "%s$%.1fK" % [sign, abs_val / 1_000.0]
	return "%s$%d" % [sign, int(abs_val)]
