extends Node

## Autoload JSON-RPC TCP client that spawns and communicates with the Rust `ofm-bridge`
## simulation server. Ensures 100% separation between simulation and rendering.

var _peer: StreamPeerTCP = null
var _bridge_pid: int = -1
var _req_id: int = 1
var _port: int = 47890
var _connected: bool = false
var _rx_buffer: String = ""

var project_root: String = ""


func _ready() -> void:
	# Resolve repository root from res:// (client/ -> parent directory)
	var client_dir := ProjectSettings.globalize_path("res://").trim_suffix("/")
	project_root = client_dir.get_base_dir()
	var env_port := OS.get_environment("OFM_BRIDGE_PORT")
	if env_port != "" and env_port.is_valid_int():
		_port = int(env_port)


func _exit_tree() -> void:
	shutdown()


func shutdown() -> void:
	if _peer != null:
		_peer.disconnect_from_host()
		_peer = null
	_connected = false
	if _bridge_pid > 0:
		OS.kill(_bridge_pid)
		_bridge_pid = -1


func ensure_connected() -> bool:
	if _connected and _peer != null:
		_peer.poll()
		if _peer.get_status() == StreamPeerTCP.STATUS_CONNECTED:
			return true

	# Try connecting to an already-running bridge first
	if _try_connect(_port, 150):
		return true

	# Otherwise locate and spawn compiled Rust `ofm-bridge`
	var bridge_bin := _find_bridge_binary()
	if bridge_bin == "":
		push_error("Could not locate compiled Rust binary `ofm-bridge`. Run `./scripts/build.sh` first.")
		return false

	var data_dir := project_root.path_join("data")
	var saves_dir := project_root.path_join("saves")
	var args := PackedStringArray([
		"--port", str(_port),
		"--data-dir", data_dir,
		"--saves-dir", saves_dir,
	])
	_bridge_pid = OS.create_process(bridge_bin, args, false)
	if _bridge_pid <= 0:
		push_error("Failed to launch ofm-bridge binary at: " + bridge_bin)
		return false

	# Wait up to 4 seconds for TCP listener to accept connections
	return _try_connect(_port, 4000)


func _find_bridge_binary() -> String:
	var ext := ".exe" if OS.get_name() == "Windows" else ""
	var candidates := [
		project_root.path_join("target/release/ofm-bridge" + ext),
		project_root.path_join("target/debug/ofm-bridge" + ext),
	]
	for c in candidates:
		if FileAccess.file_exists(c):
			return c
	return ""


func _try_connect(port: int, timeout_ms: int) -> bool:
	var start := Time.get_ticks_msec()
	while Time.get_ticks_msec() - start < timeout_ms:
		var p := StreamPeerTCP.new()
		var err := p.connect_to_host("127.0.0.1", port)
		if err == OK:
			var wait_start := Time.get_ticks_msec()
			while Time.get_ticks_msec() - wait_start < 250:
				p.poll()
				var st := p.get_status()
				if st == StreamPeerTCP.STATUS_CONNECTED:
					p.set_no_delay(true)
					_peer = p
					_connected = true
					_rx_buffer = ""
					return true
				elif st == StreamPeerTCP.STATUS_ERROR:
					break
				OS.delay_msec(10)
		OS.delay_msec(50)
	return false


## Synchronous JSON-RPC request over loopback TCP (latency < 0.2ms for snapshots).
func call_rpc(method: String, params: Dictionary = {}) -> Dictionary:
	if not ensure_connected():
		return {"error": "Engine bridge not connected. Build the Rust engine with ./scripts/build.sh"}

	var rid := _req_id
	_req_id += 1
	var payload := JSON.stringify({
		"id": rid,
		"method": method,
		"params": params,
	}) + "\n"

	var raw := payload.to_utf8_buffer()
	var send_err := _peer.put_data(raw)
	if send_err != OK:
		_connected = false
		return {"error": "Lost connection to Rust simulation engine."}

	var deadline := Time.get_ticks_msec() + 15000
	while Time.get_ticks_msec() < deadline:
		_peer.poll()
		var avail := _peer.get_available_bytes()
		if avail > 0:
			var chunk := _peer.get_utf8_string(avail)
			_rx_buffer += chunk
			var nl := _rx_buffer.find("\n")
			if nl != -1:
				var line := _rx_buffer.substr(0, nl)
				_rx_buffer = _rx_buffer.substr(nl + 1)
				var parsed = JSON.parse_string(line)
				if typeof(parsed) == TYPE_DICTIONARY:
					return parsed
				return {"error": "Invalid JSON response from engine"}
		else:
			OS.delay_msec(1)

	return {"error": "Timed out waiting for engine response on: " + method}
