#!/usr/bin/env python3
"""
Deterministic generator for Open Football Manager's default fictional world data pack.
Generates data/default_world/{world.json, clubs.json, players.json} with realistic
attribute distributions, positional archetypes, contracts, finances, and AI managers.
"""

import json
import math
import os
import random
from pathlib import Path

SEED = 20260801
START_YEAR = 2026

FIRST_NAMES = [
    "Lukas", "Mateo", "Hugo", "Soren", "Emil", "Julian", "Rafael", "Theo",
    "Viktor", "Marco", "Nico", "Tomas", "Henrik", "Oliver", "Daniel", "Adrian",
    "Callum", "Declan", "Kieran", "Liam", "Noah", "Felix", "Jonas", "Mikael",
    "Dario", "Enzo", "Thiago", "Gabriel", "Isak", "Kasper", "Anton", "Oscar",
    "Baptiste", "Clement", "Florian", "Gael", "Ibrahim", "Youssef", "Tariq", "Kofi",
    "Samuel", "Kwame", "Kenji", "Haruto", "Min-Jun", "Seo-Jun", "Bram", "Daan",
    "Piotr", "Jakub", "Luka", "Filip", "Stefan", "Milos", "Elias", "Ruben",
    "Alvaro", "Pablo", "Diego", "Hector", "Lorenzo", "Federico", "Andrea", "Matteo",
    "Tobias", "Moritz", "Lennart", "Bastian", "Gavin", "Finlay", "Ronan", "Ewan",
]

LAST_NAMES = [
    "Lindholm", "Vargas", "Mercier", "Kowalski", "Solberg", "Almeida", "Richter", "Bellini",
    "Ferreira", "Novak", "Castellanos", "Hargreaves", "Sorensen", "Keller", "De Vries", "Morales",
    "Okafor", "Mensah", "Diallo", "Ndiaye", "Bauer", "Vestergaard", "Gallagher", "McAllister",
    "Conti", "Esposito", "Moreau", "Lefevre", "Delgado", "Navarro", "Petrovic", "Jankovic",
    "Takahashi", "Sato", "Kim", "Park", "Jansen", "Bakker", "Zielinski", "Wisniewski",
    "Nystrom", "Ekstrom", "Bergman", "Holm", "Carvalho", "Teixeira", "Silva", "Mendes",
    "Bianchi", "Romano", "Fontaine", "Chevalier", "Vogel", "Schuster", "Krause", "Hofmann",
    "Whitaker", "Bramwell", "Aldridge", "Thornton", "Cavanagh", "Doyle", "Fraser", "Sinclair",
    "Benali", "Haddad", "Ziani", "Traore", "Kone", "Cisse", "Sanches", "Dominguez",
]

NATIONALITIES = [
    ("Valoria", 0.42),
    ("Nordland", 0.10),
    ("Iberia", 0.09),
    ("Gallia", 0.08),
    ("Albion", 0.08),
    ("Aurelia", 0.06),
    ("Rhenania", 0.06),
    ("Balkania", 0.04),
    ("Solis", 0.04),
    ("Aethel", 0.03),
]

CLUB_DEFS_TIER1 = [
    # (id, name, short, primary, secondary, stadium, cap, rep, tier_ca, budget_m, wage_k, expectation, formation, ment, press, direct, manager_name)
    ("club_nordhaven", "FC Nordhaven", "NOR", "#1B4D89", "#E8F1FA", "Nordhaven Arena", 56000, 8800, 146, 48, 1550, "WinTitle", "4-3-3", 1, 2, -1, "Henrik Lindstrom"),
    ("club_solara", "Atletico Solara", "SOL", "#C82333", "#FFD166", "Estadio del Sol", 52000, 8600, 144, 42, 1450, "WinTitle", "4-2-3-1", 1, 1, 0, "Diego Mendoza"),
    ("club_valberg", "Royal Valberg", "VAL", "#3D1E6D", "#F4D35E", "Valberg Park", 49500, 8400, 142, 38, 1380, "WinTitle", "4-3-3", 0, 1, -1, "Laurent Deschamps"),
    ("club_veridia", "Sporting Veridia", "VER", "#146C43", "#FFFFFF", "Veridia Ground", 43000, 7900, 136, 26, 1080, "QualifyContinental", "3-4-3", 1, 2, 0, "Tiago Oliveira"),
    ("club_aurelia", "Port Aurelia FC", "AUR", "#0E7490", "#F8FAFC", "Harbor Dome", 40500, 7700, 134, 24, 1020, "QualifyContinental", "4-2-3-1", 0, 0, 0, "Matteo Ferraro"),
    ("club_ironworks", "Ironworks United", "IRN", "#7F1D1D", "#94A3B8", "The Foundry", 42000, 7500, 131, 20, 940, "QualifyContinental", "3-5-2", 0, 1, 1, "Graham Calder"),
    ("club_valkyrie", "Valkyrie SC", "VLK", "#D97706", "#111827", "Valkyrie Stadion", 36000, 7200, 128, 17, 850, "TopHalf", "4-3-3", 1, 1, 0, "Astrid Solheim"),
    ("club_rivage", "Olympique Rivage", "RIV", "#2563EB", "#E0F2FE", "Stade du Rivage", 34500, 7050, 126, 15, 790, "TopHalf", "4-2-3-1", 0, 0, -1, "Sebastien Moreau"),
    ("club_cinderford", "Cinderford Athletic", "CIN", "#9A3412", "#FEF3C7", "Cinderford Bowl", 31000, 6800, 123, 12, 710, "TopHalf", "4-4-2", 0, 0, 1, "Martin O'Sullivan"),
    ("club_borealis", "Borealis City", "BOR", "#0F766E", "#CCFBF1", "Aurora Field", 29500, 6650, 121, 11, 670, "MidTable", "4-1-4-1", -1, 0, 0, "Mikkel Rasmussen"),
    ("club_sthelena", "St. Helena Rovers", "STH", "#4F46E5", "#FFFFFF", "Helena Terrace", 27500, 6450, 119, 9, 620, "MidTable", "4-4-2", 0, -1, 1, "Callum Reid"),
    ("club_meridian", "Meridian Albion", "MER", "#BE123C", "#1E293B", "Meridian Lane", 26000, 6300, 117, 8, 590, "MidTable", "3-5-2", -1, 0, 0, "Tomasz Zielinski"),
    ("club_redbridge", "Redbridge Wanderers", "RED", "#B91C1C", "#F8FAFC", "Redbridge Meadow", 23000, 6000, 114, 6, 530, "AvoidRelegation", "4-1-4-1", -1, -1, 1, "Neil Bradshaw"),
    ("club_westmoor", "Westmoor Town", "WST", "#15803D", "#FEF08A", "Moorland Park", 21000, 5800, 112, 5, 490, "AvoidRelegation", "5-3-2", -1, -1, 1, "Ewan MacLeod"),
    ("club_harborview", "Harborview FC", "HBV", "#1D4ED8", "#FACC15", "Pierhead Stadium", 19500, 5600, 110, 4, 460, "AvoidRelegation", "4-4-2", -1, -1, 1, "Carlos Ibanez"),
    ("club_kestrel", "Kestrel Thistle", "KES", "#581C87", "#F3E8FF", "Kestrel Ground", 18000, 5400, 108, 3.5, 430, "AvoidRelegation", "5-3-2", -2, -2, 1, "Piotr Nowak"),
]

CLUB_DEFS_TIER2 = [
    ("club_blackwood", "Blackwood FC", "BLW", "#1F2937", "#F59E0B", "Timber Park", 22000, 5300, 108, 4.2, 390, "WinTitle", "4-3-3", 1, 1, 0, "Jonas Lind"),
    ("club_silvercrest", "Silvercrest United", "SLV", "#475569", "#38BDF8", "Crest Arena", 20500, 5150, 106, 3.8, 360, "WinTitle", "4-2-3-1", 1, 0, 0, "Marco Bellini"),
    ("club_oakridge", "Oakridge Athletic", "OAK", "#166534", "#FDE047", "Oakridge Ground", 19000, 5000, 105, 3.4, 340, "QualifyContinental", "4-4-2", 0, 1, 1, "Gavin Thornton"),
    ("club_sunspire", "CD Sunspire", "SUN", "#EA580C", "#FFFFFF", "Estadio Solis", 18500, 4900, 104, 3.1, 320, "QualifyContinental", "3-4-3", 1, 1, -1, "Alvaro Delgado"),
    ("club_glencairn", "Glencairn Rangers", "GLN", "#1D4ED8", "#E2E8F0", "Cairn Park", 17500, 4750, 102, 2.8, 300, "TopHalf", "4-2-3-1", 0, 0, 0, "Ronan Fraser"),
    ("club_ashford", "Ashford City", "ASH", "#991B1B", "#F8FAFC", "Ashford Road", 16800, 4650, 101, 2.5, 285, "TopHalf", "4-4-2", 0, 0, 1, "Declan Doyle"),
    ("club_montclair", "SC Montclair", "MTC", "#6D28D9", "#EDE9FE", "Stade Clair", 16000, 4550, 100, 2.3, 270, "TopHalf", "4-3-3", 0, 1, -1, "Baptiste Chevalier"),
    ("club_eastgate", "Eastgate Rovers", "EST", "#0F766E", "#FFFFFF", "Eastgate Lane", 15200, 4400, 98, 2.0, 250, "MidTable", "4-1-4-1", -1, 0, 0, "Bram Bakker"),
    ("club_stonehaven", "Stonehaven Town", "STO", "#334155", "#FACC15", "Quarry Field", 14500, 4300, 97, 1.8, 240, "MidTable", "3-5-2", 0, -1, 1, "Kieran Cavanagh"),
    ("club_millbrook", "Millbrook FC", "MLB", "#0369A1", "#E0F2FE", "Millbrook Meadow", 13800, 4200, 96, 1.6, 225, "MidTable", "4-4-2", 0, 0, 0, "Oliver Whitaker"),
    ("club_ravenhill", "Ravenhill Albion", "RAV", "#111827", "#EF4444", "Raven Nest", 13200, 4100, 95, 1.5, 215, "MidTable", "5-3-2", -1, -1, 1, "Stefan Petrovic"),
    ("club_lakeside", "Lakeside Dynamo", "LAK", "#0284C7", "#FEF08A", "Lakeside Park", 12500, 3950, 93, 1.3, 200, "AvoidRelegation", "4-1-4-1", -1, 0, 1, "Jakub Kowalski"),
    ("club_copperfield", "Copperfield SC", "COP", "#B45309", "#FFFBEB", "Copper Works", 11800, 3850, 92, 1.2, 190, "AvoidRelegation", "4-4-2", -1, -1, 1, "Moritz Krause"),
    ("club_highmoor", "Highmoor Wanderers", "HGM", "#065F46", "#D1FAE5", "Highmoor Terrace", 11200, 3750, 91, 1.0, 180, "AvoidRelegation", "5-3-2", -1, -1, 1, "Finlay Sinclair"),
    ("club_driftwood", "Port Driftwood", "DRF", "#3730A3", "#E0E7FF", "Driftwood Quay", 10400, 3650, 89, 0.9, 170, "AvoidRelegation", "4-1-4-1", -2, -1, 1, "Hugo Fontaine"),
    ("club_brambleton", "Brambleton Town", "BRM", "#7C2D12", "#FED7AA", "Bramble Park", 9800, 3550, 88, 0.8, 160, "AvoidRelegation", "5-3-2", -2, -2, 1, "Liam Aldridge"),
]

SQUAD_TEMPLATE = [
    ("GK", 1, True), ("GK", 13, False), ("GK", 23, False),
    ("LB", 3, True), ("LB", 12, False),
    ("CB", 4, True), ("CB", 5, True), ("CB", 15, False), ("CB", 24, False),
    ("RB", 2, True), ("RB", 22, False),
    ("DM", 6, True), ("DM", 16, False),
    ("CM", 8, True), ("CM", 14, True), ("CM", 18, False), ("CM", 25, False),
    ("AM", 10, True),
    ("LW", 11, True), ("LW", 17, False),
    ("RW", 7, True), ("RW", 20, False),
    ("ST", 9, True), ("ST", 19, False), ("ST", 21, False),
]

SECONDARY_POS = {
    "GK": [],
    "LB": ["LWB", "LM"],
    "CB": ["DM", "RB"],
    "RB": ["RWB", "RM"],
    "DM": ["CM", "CB"],
    "CM": ["DM", "AM"],
    "AM": ["CM", "LW", "RW"],
    "LW": ["LM", "RW", "ST"],
    "RW": ["RM", "LW", "ST"],
    "ST": ["LW", "RW", "AM"],
}

# Positional attribute bias tables (offsets from player baseline on 1-20 scale)
POS_BIASES = {
    "GK": {
        "finishing": -7, "passing": -2, "first_touch": -2, "dribbling": -6, "crossing": -7,
        "tackling": -5, "heading": -3, "long_shots": -7, "technique": -3,
        "gk_reflexes": 5, "gk_handling": 5, "gk_positioning": 5,
        "acceleration": -2, "pace": -3, "stamina": -2, "strength": 1, "agility": 2, "balance": 0, "jumping": 3,
        "decisions": 1, "anticipation": 2, "vision": -2, "composure": 1, "positioning": 3,
        "concentration": 3, "teamwork": 0, "work_rate": -2, "off_the_ball": -6,
    },
    "CB": {
        "finishing": -5, "passing": -1, "first_touch": -1, "dribbling": -3, "crossing": -4,
        "tackling": 4, "heading": 4, "long_shots": -4, "technique": -1,
        "gk_reflexes": -8, "gk_handling": -8, "gk_positioning": -8,
        "acceleration": -1, "pace": -1, "stamina": 0, "strength": 4, "agility": -1, "balance": 1, "jumping": 4,
        "decisions": 1, "anticipation": 3, "vision": -2, "composure": 1, "positioning": 4,
        "concentration": 3, "teamwork": 1, "work_rate": 0, "off_the_ball": -4,
    },
    "LB": {
        "finishing": -4, "passing": 1, "first_touch": 1, "dribbling": 1, "crossing": 3,
        "tackling": 2, "heading": -1, "long_shots": -2, "technique": 1,
        "gk_reflexes": -8, "gk_handling": -8, "gk_positioning": -8,
        "acceleration": 3, "pace": 3, "stamina": 3, "strength": -1, "agility": 2, "balance": 1, "jumping": -1,
        "decisions": 0, "anticipation": 1, "vision": 0, "composure": 0, "positioning": 2,
        "concentration": 1, "teamwork": 2, "work_rate": 3, "off_the_ball": 1,
    },
    "RB": {
        "finishing": -4, "passing": 1, "first_touch": 1, "dribbling": 1, "crossing": 3,
        "tackling": 2, "heading": -1, "long_shots": -2, "technique": 1,
        "gk_reflexes": -8, "gk_handling": -8, "gk_positioning": -8,
        "acceleration": 3, "pace": 3, "stamina": 3, "strength": -1, "agility": 2, "balance": 1, "jumping": -1,
        "decisions": 0, "anticipation": 1, "vision": 0, "composure": 0, "positioning": 2,
        "concentration": 1, "teamwork": 2, "work_rate": 3, "off_the_ball": 1,
    },
    "DM": {
        "finishing": -3, "passing": 3, "first_touch": 2, "dribbling": 0, "crossing": -2,
        "tackling": 3, "heading": 1, "long_shots": 0, "technique": 1,
        "gk_reflexes": -8, "gk_handling": -8, "gk_positioning": -8,
        "acceleration": -1, "pace": -1, "stamina": 3, "strength": 2, "agility": 0, "balance": 1, "jumping": 0,
        "decisions": 3, "anticipation": 3, "vision": 2, "composure": 2, "positioning": 3,
        "concentration": 2, "teamwork": 3, "work_rate": 3, "off_the_ball": 0,
    },
    "CM": {
        "finishing": -1, "passing": 3, "first_touch": 3, "dribbling": 1, "crossing": 0,
        "tackling": 1, "heading": -1, "long_shots": 1, "technique": 2,
        "gk_reflexes": -8, "gk_handling": -8, "gk_positioning": -8,
        "acceleration": 0, "pace": 0, "stamina": 3, "strength": 0, "agility": 1, "balance": 1, "jumping": -1,
        "decisions": 3, "anticipation": 2, "vision": 3, "composure": 2, "positioning": 1,
        "concentration": 1, "teamwork": 3, "work_rate": 3, "off_the_ball": 2,
    },
    "AM": {
        "finishing": 1, "passing": 4, "first_touch": 4, "dribbling": 3, "crossing": 1,
        "tackling": -4, "heading": -3, "long_shots": 2, "technique": 4,
        "gk_reflexes": -8, "gk_handling": -8, "gk_positioning": -8,
        "acceleration": 1, "pace": 0, "stamina": 0, "strength": -2, "agility": 3, "balance": 2, "jumping": -3,
        "decisions": 3, "anticipation": 2, "vision": 4, "composure": 2, "positioning": -3,
        "concentration": 0, "teamwork": 2, "work_rate": 0, "off_the_ball": 3,
    },
    "LW": {
        "finishing": 1, "passing": 1, "first_touch": 2, "dribbling": 4, "crossing": 3,
        "tackling": -4, "heading": -3, "long_shots": 1, "technique": 3,
        "gk_reflexes": -8, "gk_handling": -8, "gk_positioning": -8,
        "acceleration": 4, "pace": 4, "stamina": 1, "strength": -2, "agility": 4, "balance": 2, "jumping": -2,
        "decisions": 0, "anticipation": 1, "vision": 1, "composure": 1, "positioning": -3,
        "concentration": -1, "teamwork": 0, "work_rate": 1, "off_the_ball": 3,
    },
    "RW": {
        "finishing": 1, "passing": 1, "first_touch": 2, "dribbling": 4, "crossing": 3,
        "tackling": -4, "heading": -3, "long_shots": 1, "technique": 3,
        "gk_reflexes": -8, "gk_handling": -8, "gk_positioning": -8,
        "acceleration": 4, "pace": 4, "stamina": 1, "strength": -2, "agility": 4, "balance": 2, "jumping": -2,
        "decisions": 0, "anticipation": 1, "vision": 1, "composure": 1, "positioning": -3,
        "concentration": -1, "teamwork": 0, "work_rate": 1, "off_the_ball": 3,
    },
    "ST": {
        "finishing": 5, "passing": -1, "first_touch": 2, "dribbling": 2, "crossing": -3,
        "tackling": -5, "heading": 2, "long_shots": 1, "technique": 2,
        "gk_reflexes": -8, "gk_handling": -8, "gk_positioning": -8,
        "acceleration": 2, "pace": 2, "stamina": 0, "strength": 1, "agility": 1, "balance": 1, "jumping": 1,
        "decisions": 1, "anticipation": 3, "vision": -1, "composure": 3, "positioning": -4,
        "concentration": 0, "teamwork": 0, "work_rate": 1, "off_the_ball": 4,
    },
}


def pick_weighted(rng, items):
    r = rng.random()
    acc = 0.0
    for val, w in items:
        acc += w
        if r <= acc:
            return val
    return items[-1][0]


def clamp_attr(val: float) -> int:
    return max(1, min(20, int(round(val))))


def generate_player(rng, pid, club_id, club_name, pos, shirt_num, is_starter, club_ca, used_names):
    for _ in range(50):
        name = f"{rng.choice(FIRST_NAMES)} {rng.choice(LAST_NAMES)}"
        if name not in used_names:
            used_names.add(name)
            break

    nat = pick_weighted(rng, NATIONALITIES)

    # Realistic age distribution: starters cluster 22-30, backups include youth (18-22) and veterans (30-34)
    if is_starter:
        age = max(19, min(35, int(round(rng.gauss(25.8, 3.2)))))
    else:
        if rng.random() < 0.52:
            age = rng.randint(18, 22)
        else:
            age = rng.randint(23, 33)

    birth_year = START_YEAR - age
    birth_month = rng.randint(1, 12)
    birth_day = rng.randint(1, 28)
    dob = f"{birth_year:04d}-{birth_month:02d}-{birth_day:02d}"

    # Target current ability around club tier
    starter_offset = rng.gauss(3.5, 5.5) if is_starter else rng.gauss(-11.0, 7.5)
    # Younger players start slightly lower CA with higher potential gap
    age_ca_mod = -max(0, 22 - age) * 2.8 - max(0, age - 31) * 2.5
    target_ca = max(72.0, min(182.0, club_ca + starter_offset + age_ca_mod))
    base_20 = target_ca / 10.0

    # Archetype variation (e.g., speedy striker vs target man, creative vs ball-winner)
    archetype = rng.choice(["balanced", "physical", "technical", "mental"])
    arch_phys = 1.6 if archetype == "physical" else (-0.8 if archetype == "technical" else 0.0)
    arch_tech = 1.6 if archetype == "technical" else (-0.7 if archetype == "physical" else 0.0)
    arch_ment = 1.5 if archetype == "mental" else 0.0

    biases = POS_BIASES[pos]

    def attr(key, group_mod):
        # Age shifts physical down past 30 and mental up with experience
        age_shift = 0.0
        if key in ("pace", "acceleration", "agility", "stamina"):
            if age > 30:
                age_shift = -(age - 30) * 0.75
            elif age < 22:
                age_shift = 0.6
        elif key in ("decisions", "composure", "positioning", "anticipation", "concentration"):
            if age > 27:
                age_shift = min(2.0, (age - 27) * 0.35)
            elif age < 21:
                age_shift = -1.2
        raw = base_20 + biases[key] * 0.65 + group_mod + age_shift + rng.gauss(0.0, 1.45)
        return clamp_attr(raw)

    technical = {
        "finishing": attr("finishing", arch_tech),
        "passing": attr("passing", arch_tech),
        "first_touch": attr("first_touch", arch_tech),
        "dribbling": attr("dribbling", arch_tech),
        "crossing": attr("crossing", arch_tech),
        "tackling": attr("tackling", arch_tech * 0.5),
        "heading": attr("heading", arch_phys * 0.5),
        "long_shots": attr("long_shots", arch_tech),
        "technique": attr("technique", arch_tech),
        "gk_reflexes": attr("gk_reflexes", arch_phys * 0.4) if pos == "GK" else rng.randint(1, 4),
        "gk_handling": attr("gk_handling", arch_tech * 0.4) if pos == "GK" else rng.randint(1, 4),
        "gk_positioning": attr("gk_positioning", arch_ment * 0.4) if pos == "GK" else rng.randint(1, 4),
    }

    physical = {
        "acceleration": attr("acceleration", arch_phys),
        "pace": attr("pace", arch_phys),
        "stamina": attr("stamina", arch_phys),
        "strength": attr("strength", arch_phys),
        "agility": attr("agility", arch_phys),
        "balance": attr("balance", arch_phys * 0.5),
        "jumping": attr("jumping", arch_phys),
    }

    mental = {
        "decisions": attr("decisions", arch_ment),
        "anticipation": attr("anticipation", arch_ment),
        "vision": attr("vision", arch_ment),
        "composure": attr("composure", arch_ment),
        "positioning": attr("positioning", arch_ment),
        "concentration": attr("concentration", arch_ment),
        "teamwork": attr("teamwork", arch_ment),
        "work_rate": attr("work_rate", arch_phys * 0.4 + arch_ment * 0.4),
        "off_the_ball": attr("off_the_ball", arch_ment),
    }

    personality = {
        "professionalism": clamp_attr(rng.gauss(12.5, 3.0)),
        "ambition": clamp_attr(rng.gauss(12.0, 3.2)),
        "determination": clamp_attr(rng.gauss(12.5, 3.0)),
        "consistency": clamp_attr(rng.gauss(12.0, 2.8)),
        "temperament": clamp_attr(rng.gauss(12.5, 3.2)),
    }

    # Physical anthropometrics correlated with position
    if pos == "GK":
        height_cm = int(round(rng.gauss(191, 4)))
        weight_kg = int(round(height_cm - 104 + rng.gauss(0, 3)))
    elif pos == "CB":
        height_cm = int(round(rng.gauss(188, 4.5)))
        weight_kg = int(round(height_cm - 105 + rng.gauss(0, 3)))
    elif pos == "ST":
        height_cm = int(round(rng.gauss(183, 6)))
        weight_kg = int(round(height_cm - 105 + rng.gauss(0, 3.5)))
    elif pos in ("LW", "RW", "AM"):
        height_cm = int(round(rng.gauss(176, 5)))
        weight_kg = int(round(height_cm - 105 + rng.gauss(0, 3)))
    else:
        height_cm = int(round(rng.gauss(180, 5)))
        weight_kg = int(round(height_cm - 105 + rng.gauss(0, 3)))

    if pos == "LB":
        foot = "Left" if rng.random() < 0.82 else "Right"
    elif pos == "RB":
        foot = "Right" if rng.random() < 0.88 else "Left"
    else:
        r = rng.random()
        foot = "Right" if r < 0.72 else ("Left" if r < 0.94 else "Either")

    # Hidden potential ceiling
    if age <= 21:
        pot_gap = max(6, int(round(rng.gauss(22, 11))))
    elif age <= 25:
        pot_gap = max(2, int(round(rng.gauss(9, 6))))
    else:
        pot_gap = rng.randint(0, 4)
    true_pot = max(int(round(target_ca)), min(195, int(round(target_ca + pot_gap))))

    # Wage proportional to ability squared
    weekly_wage = int(round(((target_ca / 100.0) ** 3.2) * 18_500 / 500) * 500)
    weekly_wage = max(2_500, weekly_wage)
    expiry_year = START_YEAR + rng.randint(1, 5)

    sec = [p for p in SECONDARY_POS[pos] if rng.random() < 0.55][:2]

    # Plausible prior season career entry
    career_history = []
    if age >= 19 and club_name:
        prior_apps = rng.randint(20, 34) if is_starter else rng.randint(5, 22)
        prior_goals = (
            rng.randint(7, 21) if pos == "ST"
            else rng.randint(3, 12) if pos in ("LW", "RW", "AM")
            else rng.randint(0, 5) if pos in ("CM", "DM")
            else rng.randint(0, 2) if pos != "GK"
            else 0
        )
        prior_assists = (
            rng.randint(3, 11) if pos in ("AM", "LW", "RW", "CM")
            else rng.randint(1, 6) if pos in ("LB", "RB", "ST")
            else rng.randint(0, 2)
        )
        career_history.append({
            "season": START_YEAR - 1,
            "club_name": club_name,
            "appearances": prior_apps,
            "goals": prior_goals,
            "assists": prior_assists,
            "average_rating": round(max(6.2, min(7.9, 6.4 + (target_ca - 110) / 55.0 + rng.gauss(0, 0.2))), 2),
        })

    return {
        "id": pid,
        "name": name,
        "date_of_birth": dob,
        "nationality": nat,
        "club_id": club_id,
        "shirt_number": shirt_num,
        "position": pos,
        "secondary_positions": sec,
        "preferred_foot": foot,
        "height_cm": max(165, min(203, height_cm)),
        "weight_kg": max(60, min(99, weight_kg)),
        "technical": technical,
        "physical": physical,
        "mental": mental,
        "personality": personality,
        "contract": {
            "weekly_wage": weekly_wage,
            "expiry_year": expiry_year,
            "release_clause": None,
            "is_loan": False,
            "loan_from_club_id": None,
        },
        "development": {
            "true_potential_ceiling": true_pot,
            "peak_age": rng.randint(26, 30) if pos != "GK" else rng.randint(29, 33),
            "development_rate": round(rng.uniform(0.75, 1.35), 2),
            "growth_accumulator": 0.0,
            "scout_confidence": round(rng.uniform(0.65, 0.90) if club_id else rng.uniform(0.35, 0.65), 2),
            "scout_noise_seed": rng.randint(1, 2**50),
        },
        "condition": round(rng.uniform(0.92, 1.0), 2),
        "sharpness": round(rng.uniform(0.80, 0.95), 2),
        "morale": round(rng.uniform(0.60, 0.80), 2),
        "injury_days_remaining": 0,
        "active_injury": None,
        "injury_history": [],
        "season_stats": {
            "appearances": 0, "starts": 0, "minutes_played": 0, "goals": 0, "assists": 0,
            "xg": 0.0, "xa": 0.0, "shots": 0, "shots_on_target": 0,
            "passes_attempted": 0, "passes_completed": 0, "key_passes": 0, "progressive_passes": 0,
            "tackles_won": 0, "interceptions": 0, "saves": 0,
            "yellow_cards": 0, "red_cards": 0, "rating_sum": 0.0, "rating_count": 0,
        },
        "career_history": career_history,
    }


def main():
    rng = random.Random(SEED)
    out_dir = Path(__file__).resolve().parent.parent / "data" / "default_world"
    out_dir.mkdir(parents=True, exist_ok=True)

    comp_tier1 = {
        "id": "comp_valoria_premier",
        "name": "Valoria Premier League",
        "country": "Valoria",
        "tier": 1,
        "promotion_spots": 0,
        "continental_spots": 4,
        "relegation_spots": 3,
        "tie_breakers": ["GoalDifference", "GoalsFor", "HeadToHeadPoints", "Alphabetical"],
        "current_season": START_YEAR,
    }
    comp_tier2 = {
        "id": "comp_valoria_championship",
        "name": "Valoria Championship",
        "country": "Valoria",
        "tier": 2,
        "promotion_spots": 3,
        "continental_spots": 0,
        "relegation_spots": 0,
        "tie_breakers": ["GoalDifference", "GoalsFor", "HeadToHeadPoints", "Alphabetical"],
        "current_season": START_YEAR,
    }

    world = {
        "id": "default_world",
        "name": "Valoria Football Pyramid (2 Tiers + FA Cup)",
        "version": "0.4.0",
        "author": "Open Football Manager Contributors",
        "description": "32-club two-tier fictional football pyramid with active promotion/relegation and the 32-club Valoria FA Cup.",
        "start_date": f"{START_YEAR}-08-08",
        "competition": comp_tier1,
        "competitions": [comp_tier1, comp_tier2],
    }

    clubs = []
    players = []
    used_names = set()
    player_counter = 1

    secondary_formations = {
        "4-3-3": "4-2-3-1",
        "4-2-3-1": "4-3-3",
        "4-4-2": "4-1-4-1",
        "3-5-2": "5-3-2",
        "3-4-3": "4-3-3",
        "4-1-4-1": "4-4-2",
        "5-3-2": "3-5-2",
    }

    all_league_clubs = [
        ("comp_valoria_premier", CLUB_DEFS_TIER1),
        ("comp_valoria_championship", CLUB_DEFS_TIER2),
    ]

    for league_id, club_defs in all_league_clubs:
        for idx, c in enumerate(club_defs):
            (
                cid, name, short, primary, secondary, stadium, cap, rep,
                tier_ca, budget_m, wage_k, expectation, form, ment, press, direct, mgr_name,
            ) = c

            facility = max(7, min(19, int(round((rep - 3200) / 310.0 + 4))))
            is_t1 = league_id == "comp_valoria_premier"
            club_obj = {
                "id": cid,
                "name": name,
                "short_name": short,
                "country": "Valoria",
                "league_id": league_id,
                "primary_color": primary,
                "secondary_color": secondary,
                "stadium_name": stadium,
                "stadium_capacity": cap,
                "supporter_base": int(cap * rng.uniform(2.5, 4.5)),
                "reputation": rep,
                "training_facilities": facility,
                "youth_facilities": max(7, min(19, facility + rng.randint(-2, 2))),
                "finances": {
                    "balance": int(budget_m * 1_800_000),
                    "wage_budget_weekly": int(wage_k * 1_000),
                    "transfer_budget": int(budget_m * 1_000_000),
                    "season_ticket_revenue": int(cap * (420 if is_t1 else 260)),
                    "broadcast_revenue": int((28_000_000 if is_t1 else 8_500_000) + max(0, rep - 4000) * (5_500 if is_t1 else 2_200)),
                    "commercial_revenue": int((8_000_000 if is_t1 else 2_800_000) + max(0, rep - 4000) * (4_500 if is_t1 else 1_600)),
                    "total_transfer_spent": 0,
                    "total_transfer_received": 0,
                },
                "board_expectation": expectation,
                "staff": {
                    "head_coach_rating": max(8, min(19, facility + rng.randint(-1, 1))),
                    "attacking_coach": max(7, min(19, facility + rng.randint(-2, 2))),
                    "defensive_coach": max(7, min(19, facility + rng.randint(-2, 2))),
                    "fitness_coach": max(7, min(19, facility + rng.randint(-2, 2))),
                    "goalkeeping_coach": max(7, min(19, facility + rng.randint(-2, 2))),
                    "chief_scout": max(7, min(19, facility + rng.randint(-2, 2))),
                    "head_of_youth": max(7, min(19, facility + rng.randint(-2, 2))),
                },
                "recruitment": {
                    "target_age_min": 18 if idx % 3 == 0 else 20,
                    "target_age_max": 26 if idx % 3 == 0 else 30,
                    "prefer_domestic": idx % 2 == 0,
                    "youth_focus": round(rng.uniform(0.35, 0.85), 2),
                    "buy_low_sell_high": rep < 7500,
                },
                "manager": {
                    "name": mgr_name,
                    "nationality": pick_weighted(rng, NATIONALITIES),
                    "age": rng.randint(36, 61),
                    "preferred_formation": form,
                    "secondary_formation": secondary_formations[form],
                    "mentality_bias": ment,
                    "pressing_bias": press,
                    "directness_bias": direct,
                    "risk_tolerance": round(rng.uniform(0.30, 0.80), 2),
                    "youth_preference": round(rng.uniform(0.30, 0.80), 2),
                    "adaptability": round(rng.uniform(0.40, 0.85), 2),
                    "tactical_knowledge": max(8, min(19, facility + rng.randint(-1, 2))),
                    "man_management": max(8, min(19, facility + rng.randint(-2, 2))),
                },
            }
            clubs.append(club_obj)

            club_players = []
            for pos, shirt_num, is_starter in SQUAD_TEMPLATE:
                pid = f"p_{player_counter:04d}"
                player_counter += 1
                p_obj = generate_player(rng, pid, cid, name, pos, shirt_num, is_starter, tier_ca, used_names)
                club_players.append(p_obj)
                players.append(p_obj)

            # S4 & S7: Set starting wage budget to ~114% of actual squad wage bill
            # and calibrate starting revenue streams so wages are ~64-67% of annual revenue.
            actual_bill = sum(p["contract"]["weekly_wage"] for p in club_players)
            club_obj["finances"]["wage_budget_weekly"] = int(round((actual_bill * 1.14) / 5_000.0) * 5_000)
            est_gate = int(cap * 0.85 * (28 if is_t1 else 16) * 15)
            target_total_rev = int((actual_bill * 52) / (0.64 if is_t1 else 0.67))
            non_gate_rev = max(8_000_000, target_total_rev - est_gate)
            st_rev = min(int(cap * (240 if is_t1 else 150)), int(non_gate_rev * 0.22))
            rem_rev = max(2_000_000, non_gate_rev - st_rev)
            club_obj["finances"]["season_ticket_revenue"] = st_rev
            club_obj["finances"]["broadcast_revenue"] = int(rem_rev * (0.66 if is_t1 else 0.62))
            club_obj["finances"]["commercial_revenue"] = rem_rev - club_obj["finances"]["broadcast_revenue"]

    # Add 24 free agents across positions for transfer market liquidity
    free_positions = ["GK", "GK", "LB", "LB", "CB", "CB", "CB", "RB", "RB",
                      "DM", "DM", "CM", "CM", "CM", "AM", "AM", "LW", "LW",
                      "RW", "RW", "ST", "ST", "ST", "ST"]
    for pos in free_positions:
        pid = f"p_{player_counter:04d}"
        player_counter += 1
        ca = rng.uniform(106.0, 132.0)
        p = generate_player(rng, pid, None, "", pos, 0, False, ca, used_names)
        p["contract"]["weekly_wage"] = 0
        p["contract"]["expiry_year"] = START_YEAR
        players.append(p)

    with open(out_dir / "world.json", "w", encoding="utf-8") as f:
        json.dump(world, f, indent=2)
    with open(out_dir / "clubs.json", "w", encoding="utf-8") as f:
        json.dump(clubs, f, indent=2)
    with open(out_dir / "players.json", "w", encoding="utf-8") as f:
        json.dump(players, f, indent=2)

    print(f"Generated {len(clubs)} clubs and {len(players)} players into {out_dir}")


if __name__ == "__main__":
    main()
