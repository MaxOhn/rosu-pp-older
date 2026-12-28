use crate::any::difficulty::skills::StrainSkill;
use crate::fruits_2025_october::convert::prepare_map;
use crate::fruits_2025_october::difficulty::DifficultyValues;
use rosu_pp::any::Difficulty;
use rosu_pp::model::mode::ConvertError;
use rosu_pp::Beatmap;

/// The result of calculating the strains on a osu!catch map.
///
/// Suitable to plot the difficulty of a map over time.
#[derive(Clone, Debug, PartialEq)]
pub struct CatchStrains {
    /// Strain peaks of the movement skill.
    pub movement: Vec<f64>,
}

impl CatchStrains {
    /// Time between two strains in ms.
    pub const SECTION_LEN: f64 = 750.0;
}

pub fn strains(difficulty: &Difficulty, map: &Beatmap) -> Result<CatchStrains, ConvertError> {
    let map = prepare_map(difficulty, map)?;
    let DifficultyValues { movement, .. } = DifficultyValues::calculate(difficulty, &map);

    Ok(CatchStrains {
        movement: movement.into_current_strain_peaks().into_vec(),
    })
}
