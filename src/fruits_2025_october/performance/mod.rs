use self::calculator::CatchPerformanceCalculator;

use crate::any::difficulty::DifficultyExt;
use crate::fruits_2025_october::{
    attributes::CatchDifficultyAttributes, performance::inspect::InspectCatchPerformance,
    CatchHitResults,
};
use crate::util::map_or_attrs::MapOrAttrs;
use rosu_pp::any::{
    hitresult_generator::Fast, CalculateError, Difficulty, HitResultGenerator,
    InspectablePerformance,
};
use rosu_pp::model::mode::ConvertError;
use rosu_pp::{Beatmap, GameMods};

use super::{attributes::CatchPerformanceAttributes, score_state::CatchScoreState, Catch};

mod calculator;
pub mod gradual;
mod hitresult_generator;
mod inspect;

/// Performance calculator on osu!catch maps.
#[derive(Clone, Debug)]
#[must_use]
pub struct CatchPerformance<'map> {
    map_or_attrs: MapOrAttrs<'map, CatchDifficultyAttributes>,
    difficulty: Difficulty,
    acc: Option<f64>,
    combo: Option<u32>,
    fruits: Option<u32>,
    droplets: Option<u32>,
    tiny_droplets: Option<u32>,
    tiny_droplet_misses: Option<u32>,
    misses: Option<u32>,
    hitresult_generator: Option<fn(InspectCatchPerformance<'_>) -> CatchHitResults>,
}

// Manual implementation because of the `hitresult_generator` function pointer
impl PartialEq for CatchPerformance<'_> {
    fn eq(&self, other: &Self) -> bool {
        let Self {
            map_or_attrs,
            difficulty,
            acc,
            combo,
            fruits,
            droplets,
            tiny_droplets,
            tiny_droplet_misses,
            misses,
            hitresult_generator: _,
        } = self;

        map_or_attrs == &other.map_or_attrs
            && difficulty == &other.difficulty
            && acc == &other.acc
            && combo == &other.combo
            && fruits == &other.fruits
            && droplets == &other.droplets
            && tiny_droplets == &other.tiny_droplets
            && tiny_droplet_misses == &other.tiny_droplet_misses
            && misses == &other.misses
    }
}

impl<'map> CatchPerformance<'map> {
    /// Create a new performance calculator for osu!catch maps.
    ///
    /// The argument `map_or_attrs` must be either
    /// - previously calculated attributes ([`CatchDifficultyAttributes`]
    ///   or [`CatchPerformanceAttributes`])
    /// - a [`Beatmap`] (by reference or value)
    ///
    /// If a map is given, difficulty attributes will need to be calculated
    /// internally which is a costly operation. Hence, passing attributes
    /// should be prefered.
    ///
    /// However, when passing previously calculated attributes, make sure they
    /// have been calculated for the same map and [`Difficulty`] settings.
    /// Otherwise, the final attributes will be incorrect.
    ///
    /// [`Beatmap`]: crate::model::beatmap::Beatmap
    /// [`CatchDifficultyAttributes`]: crate::fruits_2025_october::CatchDifficultyAttributes
    pub fn new(map: &'map Beatmap) -> Self {
        Self {
            map_or_attrs: map.into(),
            difficulty: Difficulty::new(),
            acc: None,
            combo: None,
            fruits: None,
            droplets: None,
            tiny_droplets: None,
            tiny_droplet_misses: None,
            misses: None,
            hitresult_generator: None,
        }
    }

    pub fn attributes(mut self, attrs: CatchDifficultyAttributes) -> Self {
        self.map_or_attrs = MapOrAttrs::Attrs(attrs);

        self
    }

    /// Specify mods.
    ///
    /// Accepted types are
    /// - `u32`
    /// - [`rosu_mods::GameModsLegacy`]
    /// - [`rosu_mods::GameMods`]
    /// - [`rosu_mods::GameModsIntermode`]
    /// - [`&rosu_mods::GameModsIntermode`](rosu_mods::GameModsIntermode)
    ///
    /// See <https://github.com/ppy/osu-api/wiki#mods>
    pub fn mods(mut self, mods: impl Into<GameMods>) -> Self {
        self.difficulty = self.difficulty.mods(mods);

        self
    }

    /// Specify the max combo of the play.
    pub const fn combo(mut self, combo: u32) -> Self {
        self.combo = Some(combo);

        self
    }

    /// Specify the amount of fruits of a play i.e. n300.
    pub const fn fruits(mut self, n_fruits: u32) -> Self {
        self.fruits = Some(n_fruits);

        self
    }

    /// Specify the amount of droplets of a play i.e. n100.
    pub const fn droplets(mut self, n_droplets: u32) -> Self {
        self.droplets = Some(n_droplets);

        self
    }

    /// Specify the amount of tiny droplets of a play i.e. n50.
    pub const fn tiny_droplets(mut self, n_tiny_droplets: u32) -> Self {
        self.tiny_droplets = Some(n_tiny_droplets);

        self
    }

    /// Specify the amount of tiny droplet misses of a play i.e. `n_katu`.
    pub const fn tiny_droplet_misses(mut self, n_tiny_droplet_misses: u32) -> Self {
        self.tiny_droplet_misses = Some(n_tiny_droplet_misses);

        self
    }

    /// Specify the amount of fruit / droplet misses of the play.
    pub const fn misses(mut self, n_misses: u32) -> Self {
        self.misses = Some(n_misses);

        self
    }

    /// Use the specified settings of the given [`Difficulty`].
    pub fn difficulty(mut self, difficulty: Difficulty) -> Self {
        self.difficulty = difficulty;

        self
    }

    /// Amount of passed objects for partial plays, e.g. a fail.
    ///
    /// If you want to calculate the performance after every few objects,
    /// instead of using [`CatchPerformance`] multiple times with different
    /// `passed_objects`, you should use [`CatchGradualPerformance`].
    ///
    /// [`CatchGradualPerformance`]: crate::fruits_2025_october::CatchGradualPerformance
    pub fn passed_objects(mut self, passed_objects: u32) -> Self {
        self.difficulty = self.difficulty.passed_objects(passed_objects);

        self
    }

    /// Adjust the clock rate used in the calculation.
    ///
    /// If none is specified, it will take the clock rate based on the mods
    /// i.e. 1.5 for DT, 0.75 for HT and 1.0 otherwise.
    ///
    /// | Minimum | Maximum |
    /// | :-----: | :-----: |
    /// | 0.01    | 100     |
    pub fn clock_rate(mut self, clock_rate: f64) -> Self {
        self.difficulty = self.difficulty.clock_rate(clock_rate);

        self
    }

    /// Override a beatmap's set AR.
    ///
    /// `fixed` determines if the given value should be used before
    /// or after accounting for mods, e.g. on `true` the value will be
    /// used as is and on `false` it will be modified based on the mods.
    ///
    /// | Minimum | Maximum |
    /// | :-----: | :-----: |
    /// | -20     | 20      |
    pub fn ar(mut self, ar: f32, fixed: bool) -> Self {
        self.difficulty = self.difficulty.ar(ar, fixed);

        self
    }

    /// Override a beatmap's set CS.
    ///
    /// `fixed` determines if the given value should be used before
    /// or after accounting for mods, e.g. on `true` the value will be
    /// used as is and on `false` it will be modified based on the mods.
    ///
    /// | Minimum | Maximum |
    /// | :-----: | :-----: |
    /// | -20     | 20      |
    pub fn cs(mut self, cs: f32, fixed: bool) -> Self {
        self.difficulty = self.difficulty.cs(cs, fixed);

        self
    }

    /// Override a beatmap's set HP.
    ///
    /// `fixed` determines if the given value should be used before
    /// or after accounting for mods, e.g. on `true` the value will be
    /// used as is and on `false` it will be modified based on the mods.
    ///
    /// | Minimum | Maximum |
    /// | :-----: | :-----: |
    /// | -20     | 20      |
    pub fn hp(mut self, hp: f32, fixed: bool) -> Self {
        self.difficulty = self.difficulty.hp(hp, fixed);

        self
    }

    /// Override a beatmap's set OD.
    ///
    /// `fixed` determines if the given value should be used before
    /// or after accounting for mods, e.g. on `true` the value will be
    /// used as is and on `false` it will be modified based on the mods.
    ///
    /// | Minimum | Maximum |
    /// | :-----: | :-----: |
    /// | -20     | 20      |
    pub fn od(mut self, od: f32, fixed: bool) -> Self {
        self.difficulty = self.difficulty.od(od, fixed);

        self
    }

    /// Adjust patterns as if the HR mod is enabled.
    pub fn hardrock_offsets(mut self, hardrock_offsets: bool) -> Self {
        self.difficulty = self.difficulty.hardrock_offsets(hardrock_offsets);

        self
    }

    /// Specify how hitresults should be generated.
    pub fn hitresult_generator<H: HitResultGenerator<Catch>>(self) -> CatchPerformance<'map> {
        CatchPerformance {
            map_or_attrs: self.map_or_attrs,
            difficulty: self.difficulty,
            acc: self.acc,
            combo: self.combo,
            fruits: self.fruits,
            droplets: self.droplets,
            tiny_droplets: self.tiny_droplets,
            tiny_droplet_misses: self.tiny_droplet_misses,
            misses: self.misses,
            hitresult_generator: Some(H::generate_hitresults),
        }
    }

    /// Provide parameters through an [`CatchScoreState`].
    #[expect(clippy::needless_pass_by_value, reason = "more sensible")]
    pub const fn state(mut self, state: CatchScoreState) -> Self {
        let CatchScoreState {
            max_combo,
            hitresults,
        } = state;

        self.combo = Some(max_combo);

        self.hitresults(hitresults)
    }

    /// Provide parameters through [`CatchHitResults`].
    pub const fn hitresults(mut self, hitresults: CatchHitResults) -> Self {
        let CatchHitResults {
            fruits: n_fruits,
            droplets: n_droplets,
            tiny_droplets: n_tiny_droplets,
            tiny_droplet_misses: n_tiny_droplet_misses,
            misses,
        } = hitresults;

        self.fruits = Some(n_fruits);
        self.droplets = Some(n_droplets);
        self.tiny_droplets = Some(n_tiny_droplets);
        self.tiny_droplet_misses = Some(n_tiny_droplet_misses);
        self.misses = Some(misses);

        self
    }

    /// Specify the accuracy of a play between `0.0` and `100.0`.
    /// This will be used to generate matching hitresults.
    pub fn accuracy(mut self, acc: f64) -> Self {
        self.acc = Some(acc.clamp(0.0, 100.0) / 100.0);

        self
    }

    /// Create the [`CatchScoreState`] that will be used for performance
    /// calculation.
    ///
    /// If this [`CatchPerformance`] contained a [`Beatmap`], it will be
    /// replaced by [`CatchDifficultyAttributes`].
    ///
    /// [`Beatmap`]: crate::Beatmap
    /// [`CatchDifficultyAttributes`]: crate::fruits_2025_october::CatchDifficultyAttributes
    pub fn generate_state(&mut self) -> Result<CatchScoreState, ConvertError> {
        self.map_or_attrs
            .insert_attrs(|map| super::difficulty::difficulty(&self.difficulty, map))?;

        // SAFETY: We just calculated and inserted the attributes.
        let state = unsafe { generate_state(self) };

        Ok(state)
    }

    /// Same as [`CatchPerformance::generate_state`] but verifies that the map
    /// was not suspicious.
    pub fn checked_generate_state(&mut self) -> Result<CatchScoreState, CalculateError> {
        self.map_or_attrs.checked_insert_attrs(|map| {
            super::difficulty::checked_difficulty(&self.difficulty, map)
        })?;

        // SAFETY: We just calculated and inserted the attributes.
        let state = unsafe { generate_state(self) };

        Ok(state)
    }

    /// Calculate all performance related values, including pp and stars.
    pub fn calculate(mut self) -> Result<CatchPerformanceAttributes, ConvertError> {
        let state = self.generate_state()?;

        // SAFETY: Attributes are calculated in `generate_state`.
        let attrs = unsafe { self.map_or_attrs.into_attrs() };
        let mods = self.difficulty.get_mods();

        Ok(CatchPerformanceCalculator::new(attrs, &mods, state).calculate())
    }

    /// Same as [`CatchPerformance::calculate`] but verifies that the map was
    /// not suspicious.
    pub fn checked_calculate(mut self) -> Result<CatchPerformanceAttributes, CalculateError> {
        let state = self.checked_generate_state()?;

        // SAFETY: Attributes are calculated in `checked_generate_state`.
        let attrs = unsafe { self.map_or_attrs.into_attrs() };
        let mods = self.difficulty.get_mods();

        Ok(CatchPerformanceCalculator::new(attrs, &mods, state).calculate())
    }

    pub(crate) const fn from_map_or_attrs(
        map_or_attrs: MapOrAttrs<'map, CatchDifficultyAttributes>,
    ) -> Self {
        Self {
            map_or_attrs,
            difficulty: Difficulty::new(),
            acc: None,
            combo: None,
            fruits: None,
            droplets: None,
            tiny_droplets: None,
            tiny_droplet_misses: None,
            misses: None,
            hitresult_generator: None,
        }
    }
}

/// # Safety
/// Caller must ensure that the internal [`MapOrAttrs`] contains attributes.
unsafe fn generate_state(perf: &mut CatchPerformance) -> CatchScoreState {
    // SAFETY: Ensured by caller
    let attrs = unsafe { perf.map_or_attrs.get_attrs() };

    let inspect = Catch::inspect_performance(perf, attrs);

    let misses = inspect.misses();
    let max_combo = perf.combo.unwrap_or_else(|| attrs.max_combo() - misses);

    let hitresults = match perf.hitresult_generator {
        Some(generator) => generator(inspect),
        None => <Fast as HitResultGenerator<Catch>>::generate_hitresults(inspect),
    };

    let CatchHitResults {
        fruits,
        droplets,
        tiny_droplets,
        tiny_droplet_misses,
        misses,
    } = hitresults;

    perf.combo = Some(max_combo);
    perf.fruits = Some(fruits);
    perf.droplets = Some(droplets);
    perf.tiny_droplets = Some(tiny_droplets);
    perf.tiny_droplet_misses = Some(tiny_droplet_misses);
    perf.misses = Some(misses);

    CatchScoreState {
        max_combo,
        hitresults,
    }
}
