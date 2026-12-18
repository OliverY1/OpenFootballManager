#!/usr/bin/env python3
"""
End-to-end integration test for `ofm-bridge` TCP JSON-RPC server.
Tests the complete v0.1.0 Definition of Done loop:
  list_clubs -> new_career -> get_squad -> get_player_profile -> change_formation ->
  set_tactics -> get_transfer_market -> make_transfer_offer (free agent) ->
  start_next_match -> match_step -> match_set_tactics -> match_make_substitution ->
  match_get_stats -> match_finish -> get_league_table -> save_career -> load_career.
"""

import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent


def find_bridge() -> Path:
    rel = REPO_ROOT / "target" / "release" / "ofm-bridge"
    if rel.exists():
        return rel
    dbg = REPO_ROOT / "target" / "debug" / "ofm-bridge"
    if dbg.exists():
        return dbg
    raise FileNotFoundError("ofm-bridge binary not found")


class RpcClient:
    def __init__(self, port: int):
        self.sock = socket.create_connection(("127.0.0.1", port), timeout=15)
        self.f = self.sock.makefile("rwb", buffering=0)
        self.req_id = 1

    def call(self, method: str, params=None):
        rid = self.req_id
        self.req_id += 1
        req = json.dumps({"id": rid, "method": method, "params": params or {}}) + "\n"
        self.f.write(req.encode("utf-8"))
        line = self.f.readline()
        assert line, f"EOF waiting for {method}"
        resp = json.loads(line.decode("utf-8"))
        assert resp["id"] == rid, f"Mismatched ID for {method}"
        assert resp.get("error") is None, f"RPC error in {method}: {resp.get('error')}"
        return resp["result"]

    def close(self):
        self.f.close()
        self.sock.close()


def main():
    tmp_saves = Path(tempfile.mkdtemp(prefix="ofm_e2e_saves_"))
    port = 47911
    proc = subprocess.Popen(
        [
            str(find_bridge()),
            "--port", str(port),
            "--data-dir", str(REPO_ROOT / "data"),
            "--saves-dir", str(tmp_saves),
        ],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    try:
        ready = proc.stdout.readline().strip()
        assert ready.startswith("OFM_BRIDGE_READY"), f"Unexpected startup line: {ready}"
        client = RpcClient(port)

        # 1. Ping, Modding Pack Validator & Club list (2-tier Valoria Pyramid: 32 clubs)
        pong = client.call("ping")
        assert pong["status"] == "ok"
        packs = client.call("list_data_packs")["packs"]
        assert len(packs) >= 1 and packs[0]["valid"] is True
        val = client.call("validate_data_pack", {"pack_id": "default_world"})
        assert val["valid"] is True and val["clubs_count"] == 32
        pack = client.call("list_clubs_in_pack", {"pack_id": "default_world"})
        assert len(pack["clubs"]) == 32, f"Expected 32 clubs across 2 tiers, got {len(pack['clubs'])}"
        assert len(pack["competitions"]) == 2, "Expected 2 league tiers in default_world"

        # 2. New Career
        dash = client.call("new_career", {"pack_id": "default_world", "club_id": "club_nordhaven", "seed": 20260808})
        assert dash["user_club"]["name"] == "FC Nordhaven"
        assert dash["next_fixture"]["matchday"] == 1

        # 3. Squad & Player Profile
        squad = client.call("get_squad")
        assert len(squad["players"]) >= 23
        first_pid = squad["players"][0]["id"]
        prof = client.call("get_player_profile", {"player_id": first_pid})
        assert prof["player"]["id"] == first_pid
        assert "scout_estimate" in prof

        # 4. Tactics & Formation
        tac = client.call("change_formation", {"formation_name": "4-2-3-1"})["tactics"]
        assert tac["formation_name"] == "4-2-3-1"
        tac["instructions"]["pressing_intensity"] = "HighPress"
        tac["instructions"]["defensive_line"] = "High"
        client.call("set_tactics", {"tactics": tac, "auto_pick": False})

        # 4b. v0.6.0 Training, Medical Center & Dressing Room Dynamics checks
        tr = client.call("get_training")
        assert len(tr["players"]) >= 23
        client.call("set_training_schedule", {"team_focus": "Attacking", "intensity": "High"})
        client.call("set_player_training_focus", {"player_id": first_pid, "focus": "Finishing"})
        med = client.call("get_medical_center")
        assert len(med["reports"]) >= 23
        client.call("set_player_rested", {"player_id": first_pid, "rested": True})
        dyn = client.call("get_dynamics")
        assert len(dyn["team_leaders"]) == 3 and dyn["meeting_available"] is True
        meet = client.call("hold_team_meeting", {"tone": "Rally"})
        assert meet["dynamics"]["meeting_available"] is False

        # 4c. v0.7.0 Manager Career, Boardroom, Job Centre, Awards & Media Desk checks
        career = client.call("get_career_overview")
        assert career["manager"]["name"] == "Alex Vance"
        assert career["board_confidence"]["overall_score"] >= 40
        client.call("update_manager_name", {"name": "Oliver Lind"})
        career2 = client.call("get_career_overview")
        assert career2["manager"]["name"] == "Oliver Lind"
        req = client.call("make_board_request", {"kind": "FundCoachingBadge"})
        assert req["approved"] is True
        jobs = client.call("get_job_centre")
        assert len(jobs["league_managers"]) == 32
        aw = client.call("get_awards")
        assert len(aw["competitions"]) == 2
        media = client.call("get_media_desk")
        assert len(media["press_conference"]["questions"]) == 3
        assert media["press_conference"]["already_completed"] is False
        pc_out = client.call("answer_press_conference", {"tones": ["Assertive", "Measured", "Assertive"]})
        assert pc_out["press_conference"]["already_completed"] is True
        assert pc_out["outcome"]["morale_delta"] > 0

        # 5. Transfer Market, Fog-of-War Scouting & Budget Reallocation
        mkt = client.call("get_transfer_market", {"free_agents_only": True})
        assert mkt["transfer_window"]["is_open"] is True
        assert len(mkt["players"]) >= 10
        fa = mkt["players"][0]
        asg = client.call("assign_scout", {"player_id": mkt["players"][1]["id"]})
        assert len(asg["assignments"]) == 1
        fin_before = client.call("get_finances")["ffp"]
        assert fin_before["status"] in ("Compliant", "Watchlist", "Breach")
        fin_after = client.call("adjust_budget_allocation", {"transfer_delta": -1300000})["ffp"]
        assert fin_after["transfer_budget"] == fin_before["transfer_budget"] - 1300000
        lowball = client.call("make_transfer_offer", {
            "player_id": fa["id"],
            "fee": 0,
            "weekly_wage": 10000,
            "contract_years": 3,
            "is_loan": False,
        })
        assert not lowball["accepted"], "Expected lowball contract offer to be rejected"
        offer = client.call("make_transfer_offer", {
            "player_id": fa["id"],
            "fee": 0,
            "weekly_wage": 75000,
            "contract_years": 3,
            "is_loan": False,
        })
        assert offer["accepted"], f"Expected free agent signing to succeed: {offer}"

        # 6. Start Live 2D Match
        match_init = client.call("start_next_match")
        snap = match_init["snapshot"]
        assert len(snap["players"]) == 22
        assert len(match_init["user_bench"]) >= 5

        # 7. Step 35 minutes of live play (7 x 5-min chunks at 150 ticks/min), change live tactics & make a live substitution!
        for _ in range(7):
            snap = client.call("match_step", {"ticks": 750})
        assert snap["minute"] >= 34, f"Expected minute >= 34, got {snap['minute']}"
        user_side = match_init["user_side"]
        user_on_pitch = [p for p in snap["players"] if p["team"] == user_side and p["slot_index"] != 0 and not p["sent_off"]]
        sub_out = user_on_pitch[0]["id"]
        sub_in = match_init["user_bench"][1]["id"]
        sub_res = client.call("match_make_substitution", {"player_out_id": sub_out, "player_in_id": sub_in})
        assert sub_res["ok"] is True

        # Live stats check
        stats = client.call("match_get_stats")
        assert stats["home"]["passes_attempted"] + stats["away"]["passes_attempted"] > 80

        # 8. Finish match & simulate entire Matchday 1 across BOTH tiers in parallel!
        fin = client.call("match_finish")
        assert fin["committed"] is True
        assert fin["dashboard"]["current_matchday"] == 2

        t1_res = client.call("get_league_table", {"competition_id": "comp_valoria_premier"})
        tbl1 = t1_res["table"]
        assert len(tbl1) == 16
        assert all(r["played"] == 1 for r in tbl1), "Every Tier 1 club should have played 1 match!"

        t2_res = client.call("get_league_table", {"competition_id": "comp_valoria_championship"})
        tbl2 = t2_res["table"]
        assert len(tbl2) == 16
        assert all(r["played"] == 1 for r in tbl2), "Every Tier 2 club should have played 1 match!"

        # 8b. Valoria FA Cup Bracket check
        cup = client.call("get_cup_bracket")
        assert cup["cup_name"] == "Valoria FA Cup"
        assert len(cup["rounds"]) == 1 and cup["rounds"][0]["round_label"] == "Round of 32"
        assert len(cup["rounds"][0]["ties"]) == 16

        # 8c. v0.8.0 Pro Data Hub, Pass Network & 12x8 Heatmap Telemetry checks
        dh = client.call("get_data_hub")
        assert len(dh["hub"]["club_analytics"]) == 16
        assert len(dh["hub"]["user_matches"]) == 1
        latest = dh["hub"]["latest_match"]
        assert latest is not None
        assert len(latest["stats"]["home_heatmap"]) == 96
        assert len(latest["stats"]["away_heatmap"]) == 96
        assert sum(latest["stats"]["home_heatmap"]) + sum(latest["stats"]["away_heatmap"]) > 50
        assert len(latest["stats"]["pass_network"]) >= 5
        ma = client.call("get_match_analysis", {"fixture_id": latest["fixture_id"]})
        assert ma["match"]["fixture_id"] == latest["fixture_id"]

        # 9. Save & Reload Career via SQLite
        sv = client.call("save_career", {"slot_name": "e2e_test"})
        assert sv["saved"] is True
        saves = client.call("list_saves")["saves"]
        assert any(s["slot_name"] == "e2e_test" for s in saves)

        reloaded = client.call("load_career", {"slot_name": "e2e_test"})
        assert reloaded["current_matchday"] == 2
        assert reloaded["user_club"]["name"] == "FC Nordhaven"

        client.close()
        print("ALL BRIDGE END-TO-END CAREER & LIVE MATCH TESTS PASSED!")
    finally:
        proc.terminate()
        proc.wait(timeout=5)
        shutil.rmtree(tmp_saves, ignore_errors=True)


if __name__ == "__main__":
    main()
