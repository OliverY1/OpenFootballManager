use ofm_core::{DeterministicRng, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeatherKind {
    Clear,
    Cloudy,
    LightRain,
    HeavyRain,
    Windy,
    Snow,
}

impl WeatherKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Clear => "Clear Skies",
            Self::Cloudy => "Overcast",
            Self::LightRain => "Light Rain",
            Self::HeavyRain => "Heavy Rain",
            Self::Windy => "Gusty Wind",
            Self::Snow => "Light Snow",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchConditions {
    pub weather: WeatherKind,
    pub weather_label: String,
    pub temperature_c: i8,
    /// 0.0 = dry turf, 1.0 = waterlogged/slick surface
    pub pitch_wetness: f32,
    /// Wind vector in m/s affecting lofted passes, crosses, and shots
    pub wind_x: f32,
    pub wind_y: f32,
    /// Stamina drain multiplier from weather exertion
    pub stamina_mult: f32,
}

impl MatchConditions {
    pub fn generate(rng: &mut DeterministicRng) -> Self {
        let roll = rng.next_f32();
        let (weather, temp, wetness, wind_mag, stam) = if roll < 0.34 {
            (WeatherKind::Clear, rng.range_u32(14, 24) as i8, 0.08, rng.range_f32(0.0, 2.5), 1.00)
        } else if roll < 0.60 {
            (WeatherKind::Cloudy, rng.range_u32(10, 19) as i8, 0.18, rng.range_f32(1.0, 4.0), 1.00)
        } else if roll < 0.80 {
            (WeatherKind::LightRain, rng.range_u32(7, 15) as i8, 0.58, rng.range_f32(2.0, 5.5), 1.04)
        } else if roll < 0.88 {
            (WeatherKind::HeavyRain, rng.range_u32(5, 12) as i8, 0.92, rng.range_f32(4.0, 8.0), 1.09)
        } else if roll < 0.96 {
            (WeatherKind::Windy, rng.range_u32(8, 16) as i8, 0.20, rng.range_f32(7.5, 13.0), 1.03)
        } else {
            (WeatherKind::Snow, rng.range_u32(0, 3) as i8, 0.72, rng.range_f32(2.5, 6.0), 1.11)
        };

        let wind_angle = rng.range_f32(0.0, std::f32::consts::TAU);
        Self {
            weather,
            weather_label: weather.label().to_string(),
            temperature_c: temp,
            pitch_wetness: wetness,
            wind_x: wind_angle.cos() * wind_mag,
            wind_y: wind_angle.sin() * wind_mag,
            stamina_mult: stam,
        }
    }

    /// Physical grass rolling deceleration (m/s^2): wet grass skids faster!
    #[inline]
    pub fn ground_decel(&self) -> f32 {
        (2.68 - self.pitch_wetness * 0.62).clamp(1.95, 2.75)
    }

    #[inline]
    pub fn wind_vec(&self) -> Vec2 {
        Vec2::new(self.wind_x, self.wind_y)
    }

    #[inline]
    pub fn first_touch_wet_penalty(&self) -> f32 {
        self.pitch_wetness * 0.065
    }
}

const REFEREE_NAMES: &[&str] = &[
    "Martin Lindqvist",
    "Carlos Velasco",
    "Anthony Whitaker",
    "Marco Rossi",
    "Stefan Keller",
    "Jean-Luc Bernard",
    "Tomasz Kowalczyk",
    "Henrik Olsen",
    "David McAllister",
    "Pablo Herrera",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefereeProfile {
    pub name: String,
    /// >1.0 whistles more fouls; <1.0 lets physical play flow
    pub strictness: f32,
    /// >1.0 books more readily; <1.0 more lenient with cards
    pub card_strictness: f32,
}

impl RefereeProfile {
    pub fn generate(rng: &mut DeterministicRng) -> Self {
        let name = REFEREE_NAMES[rng.range_usize(0, REFEREE_NAMES.len())].to_string();
        Self {
            name,
            strictness: rng.range_f32(0.82, 1.20),
            card_strictness: rng.range_f32(0.82, 1.22),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TeamTalkKind {
    Encourage,
    DemandMore,
    Focus,
    CalmDown,
    Praise,
    FireUp,
}

/// Active decaying psychological effect from a Pre-Match Talk, Half-Time Talk, or Touchline Shout.
/// Designed to be realistic and fair (subtle ±0.03..0.07 composure/press modifiers, never overpowered).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TeamTalkEffect {
    pub composure_delta: f32,
    pub press_intensity_delta: f32,
    pub timer_secs: f32,
    pub last_talk_minute: Option<u32>,
}

impl TeamTalkEffect {
    pub fn step(&mut self, dt: f32) {
        if self.timer_secs > 0.0 {
            self.timer_secs = (self.timer_secs - dt).max(0.0);
            if self.timer_secs <= 0.0 {
                self.composure_delta = 0.0;
                self.press_intensity_delta = 0.0;
            }
        }
    }

    pub fn apply(
        &mut self,
        kind: TeamTalkKind,
        minute: u32,
        score_diff: i32,
    ) -> Result<String, String> {
        // Prevent spam: enforce 10-minute cooldown during live play (allows 1 pre-match and 1 half-time talk)
        if let Some(last) = self.last_talk_minute {
            if minute == 0 && last == 0 {
                return Err("You have already delivered a Pre-Match Team Talk.".to_string());
            }
            if minute == 45 && last == 45 {
                return Err("You have already delivered a Half-Time Team Talk.".to_string());
            }
            let elapsed = minute.saturating_sub(last);
            if minute > 0 && minute != 45 && elapsed < 10 {
                return Err(format!(
                    "Players are still responding to your last shout (wait {} more min).",
                    10 - elapsed
                ));
            }
        }

        let (comp, press, dur, response) = match kind {
            TeamTalkKind::Encourage => {
                if score_diff <= 0 {
                    (0.045, 0.04, 480.0, "The squad looks lifted by your encouragement.")
                } else {
                    (0.025, 0.02, 360.0, "Players nod positively and maintain rhythm.")
                }
            }
            TeamTalkKind::DemandMore => {
                if score_diff <= 0 {
                    (0.020, 0.09, 480.0, "Intensity rises sharply — players press with renewed urgency!")
                } else if score_diff >= 2 {
                    (-0.025, 0.02, 360.0, "Some players look frustrated by the harsh tone while comfortably ahead.")
                } else {
                    (0.015, 0.05, 420.0, "The team sharpens its work rate.")
                }
            }
            TeamTalkKind::Focus => {
                (0.055, 0.02, 540.0, "Defenders and midfielders lock in their defensive concentration.")
            }
            TeamTalkKind::CalmDown => {
                (0.060, -0.04, 480.0, "The squad slows its breathing and plays with greater composure.")
            }
            TeamTalkKind::Praise => {
                if score_diff > 0 {
                    (0.055, 0.03, 540.0, "Confidence surges through the team after your praise!")
                } else {
                    (-0.020, -0.03, 300.0, "A few players seem confused by praise while not leading.")
                }
            }
            TeamTalkKind::FireUp => {
                if score_diff < 0 || minute == 0 || minute == 45 {
                    (0.030, 0.11, 540.0, "The dressing room erupts — players look fired up for every duel!")
                } else {
                    (-0.015, 0.06, 360.0, "Players charge harder, though risking a touch of over-eagerness.")
                }
            }
        };

        self.composure_delta = comp;
        self.press_intensity_delta = press;
        self.timer_secs = dur;
        self.last_talk_minute = Some(minute);
        Ok(response.to_string())
    }
}
