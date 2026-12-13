//! Check the Game Bar registry values without guessing.
//!
//! The Windows code reads the values. This file only turns the values into a
//! clear answer. If a value is missing, the answer is "unknown", never "all
//! good".

use serde::{Deserialize, Serialize};

/// Registry values that QuickClip can read. `None` means the value was not
/// found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameBarInputs {
    /// `HKCU\System\GameConfigStore` -> `GameDVR_Enabled`
    pub game_dvr_enabled: Option<u32>,
    /// `HKCU\Software\Microsoft\GameBar` -> `AllowGameDVR`
    pub allow_game_dvr: Option<u32>,
    /// `...\CurrentVersion\GameDVR` -> `AppCaptureEnabled`
    pub app_capture_enabled: Option<u32>,
    /// `...\CurrentVersion\GameDVR` -> `HistoricalCaptureEnabled`
    pub historical_capture_enabled: Option<u32>,
    /// `...\CurrentVersion\GameDVR` -> `HistoricalCaptureDuration` (seconds)
    pub historical_seconds: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum GameBarReport {
    /// Every value that matters is on.
    Ready { seconds: Option<u32> },
    /// At least one value is clearly off.
    NotReady { problems: Vec<String> },
    /// Windows did not give a clear answer.
    Unknown { reason: String },
}

pub fn evaluate(inputs: &GameBarInputs) -> GameBarReport {
    let mut problems = Vec::new();

    if inputs.game_dvr_enabled == Some(0) {
        problems.push(String::from("Game DVR is off in the registry."));
    }
    if inputs.allow_game_dvr == Some(0) {
        problems.push(String::from("Game Bar game recording is blocked."));
    }
    if inputs.app_capture_enabled == Some(0) {
        problems.push(String::from("Game Bar captures are off."));
    }
    if inputs.historical_capture_enabled == Some(0) {
        problems.push(String::from("Background recording is off."));
    }

    if !problems.is_empty() {
        return GameBarReport::NotReady { problems };
    }

    let nothing_known = inputs.game_dvr_enabled.is_none()
        && inputs.allow_game_dvr.is_none()
        && inputs.app_capture_enabled.is_none()
        && inputs.historical_capture_enabled.is_none();

    if nothing_known {
        return GameBarReport::Unknown {
            reason: String::from("Windows did not return the Game Bar values."),
        };
    }

    if inputs.historical_capture_enabled == Some(1) {
        let seconds = inputs.historical_seconds.filter(|value| *value > 0);
        return GameBarReport::Ready { seconds };
    }

    GameBarReport::Unknown {
        reason: String::from("The background recording value is not set."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_off_is_not_ready() {
        let report = evaluate(&GameBarInputs {
            game_dvr_enabled: Some(0),
            allow_game_dvr: Some(0),
            app_capture_enabled: Some(0),
            historical_capture_enabled: Some(0),
            historical_seconds: None,
        });
        match report {
            GameBarReport::NotReady { problems } => assert_eq!(problems.len(), 4),
            other => panic!("unexpected report: {other:?}"),
        }
    }

    #[test]
    fn one_off_is_not_ready() {
        let report = evaluate(&GameBarInputs {
            game_dvr_enabled: Some(1),
            allow_game_dvr: Some(1),
            app_capture_enabled: Some(1),
            historical_capture_enabled: Some(0),
            historical_seconds: Some(30),
        });
        match report {
            GameBarReport::NotReady { problems } => {
                assert_eq!(problems.len(), 1);
                assert!(problems[0].contains("Background"));
            }
            other => panic!("unexpected report: {other:?}"),
        }
    }

    #[test]
    fn no_values_is_unknown() {
        match evaluate(&GameBarInputs::default()) {
            GameBarReport::Unknown { .. } => {}
            other => panic!("unexpected report: {other:?}"),
        }
    }

    #[test]
    fn missing_background_value_is_unknown() {
        let report = evaluate(&GameBarInputs {
            game_dvr_enabled: Some(1),
            allow_game_dvr: Some(1),
            app_capture_enabled: Some(1),
            historical_capture_enabled: None,
            historical_seconds: Some(30),
        });
        match report {
            GameBarReport::Unknown { .. } => {}
            other => panic!("unexpected report: {other:?}"),
        }
    }

    #[test]
    fn background_on_is_ready() {
        let report = evaluate(&GameBarInputs {
            game_dvr_enabled: Some(1),
            allow_game_dvr: Some(1),
            app_capture_enabled: Some(1),
            historical_capture_enabled: Some(1),
            historical_seconds: Some(30),
        });
        assert_eq!(report, GameBarReport::Ready { seconds: Some(30) });
    }

    #[test]
    fn background_on_without_length_is_ready() {
        let report = evaluate(&GameBarInputs {
            historical_capture_enabled: Some(1),
            ..GameBarInputs::default()
        });
        assert_eq!(report, GameBarReport::Ready { seconds: None });
    }

    #[test]
    fn report_uses_camel_case_states() {
        let text =
            serde_json::to_string(&GameBarReport::Ready { seconds: Some(30) }).expect("json");
        assert_eq!(text, "{\"state\":\"ready\",\"seconds\":30}");
        let text = serde_json::to_string(&GameBarReport::NotReady {
            problems: vec![String::from("x")],
        })
        .expect("json");
        assert!(text.contains("\"state\":\"notReady\""));
    }
}
