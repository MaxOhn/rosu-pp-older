use std::cmp;

use crate::osu_2025_october::{InspectOsuPerformance, Osu, OsuHitResults};
use rosu_pp::any::{
    hitresult_generator::{Closest, IgnoreAccuracy},
    HitResultGenerator,
};

impl HitResultGenerator<Osu> for Closest {
    #[expect(clippy::too_many_lines, reason = "it's pretty clean though")]
    fn generate_hitresults(inspect: InspectOsuPerformance) -> OsuHitResults {
        let Some(acc) = inspect.acc else {
            return <IgnoreAccuracy as HitResultGenerator<Osu>>::generate_hitresults(inspect);
        };

        let (slider_end_hits, large_tick_hits, small_tick_hits) = inspect.tick_hits();

        let total_hits = inspect.total_hits();
        let misses = inspect.misses();
        let remain = total_hits - misses;
        let origin = inspect.origin();

        let (tick_score, tick_max) =
            origin.tick_scores(large_tick_hits, small_tick_hits, slider_end_hits);

        let target_total = acc * f64::from(300 * total_hits + tick_max);

        let compute_n100_n50 = |n300| {
            //     target_total = 300*n300 + 100*n100 + 50*n50 + tick_score
            // <=> target_total - 300*n300 - 50*n50 - tick_score = 100*n100
            // <=> target_total - 300*n300 - 50*n100 - 50*n50 - tick_score = 50*n100
            // <=> target_total - 250*n300 - 50*remain - tick_score) / 50 = n100

            let n300 = cmp::min(n300, remain);

            let raw100 = (target_total - f64::from(50 * remain + 250 * n300 + tick_score)) / 50.0;

            let remain = remain - n300;
            let min100 = cmp::min(remain, f64::floor(raw100) as u32);
            let max100 = cmp::min(remain, f64::ceil(raw100) as u32);

            let mut best_dist = f64::MAX;
            let mut n100 = 0;
            let mut n50 = remain;

            for new100 in min100..=max100 {
                let new50 = remain - new100;

                let state = OsuHitResults {
                    large_tick_hits,
                    small_tick_hits,
                    slider_end_hits,
                    n300,
                    n100: new100,
                    n50: new50,
                    misses,
                };

                let dist = f64::abs(acc - state.accuracy(origin));

                if dist < best_dist {
                    best_dist = dist;
                    n100 = new100;
                    n50 = new50;
                }
            }

            (n300, n100, n50)
        };

        let compute_n300_n50 = |n100| {
            //     target_total = 300*n300 + 100*n100 + 50*n50 + tick_score
            // <=> target_total - 100*n100 - 50*n50 - tick_score = 300*n300
            // <=> target_total - 50n300 - 100*n100 - 50*n50 - tick_score = 250*n300
            // <=> (target_total - 50*remain - 50*n100 - tick_score) / 250 = n300

            let n100 = cmp::min(n100, remain);

            let raw300 = (target_total - f64::from(50 * remain + 50 * n100 + tick_score)) / 250.0;

            let remain = remain - n100;
            let min300 = cmp::min(remain, f64::floor(raw300) as u32);
            let max300 = cmp::min(remain, f64::ceil(raw300) as u32);

            let mut best_dist = f64::MAX;
            let mut n300 = 0;
            let mut n50 = remain;

            for new300 in min300..=max300 {
                let new50 = remain - new300;

                let state = OsuHitResults {
                    large_tick_hits,
                    small_tick_hits,
                    slider_end_hits,
                    n300: new300,
                    n100,
                    n50: new50,
                    misses,
                };

                let dist = f64::abs(acc - state.accuracy(origin));

                if dist < best_dist {
                    best_dist = dist;
                    n300 = new300;
                    n50 = new50;
                }
            }

            (n300, n100, n50)
        };

        let compute_n300_n100 = |n50| {
            //     target_total = 300*n300 + 100*n100 + 50*n50 + tick_score
            // <=> target_total - 100*n100 - 50*n50 - tick_score = 300*n300
            // <=> target_total - 100n300 - 100*n100 - 50*n50 - tick_score = 200*n300
            // <=> (target_total - 100*remain + 50*n50 - tick_score) / 200 = n300

            let n50 = cmp::min(n50, remain);

            let raw300 =
                (target_total + f64::from(50 * n50) - f64::from(100 * remain + tick_score)) / 200.0;

            let remain = remain - n50;
            let min300 = cmp::min(remain, f64::floor(raw300) as u32);
            let max300 = cmp::min(remain, f64::ceil(raw300) as u32);

            let mut best_dist = f64::MAX;
            let mut n300 = 0;
            let mut n100 = remain;

            for new300 in min300..=max300 {
                let new100 = remain - new300;

                let state = OsuHitResults {
                    large_tick_hits,
                    small_tick_hits,
                    slider_end_hits,
                    n300: new300,
                    n100: new100,
                    n50,
                    misses,
                };

                let dist = f64::abs(acc - state.accuracy(origin));

                if dist < best_dist {
                    best_dist = dist;
                    n300 = new300;
                    n100 = new100;
                }
            }

            (n300, n100, n50)
        };

        let (n300, n100, n50) = match (inspect.n300, inspect.n100, inspect.n50) {
            // None missing
            (Some(n300), Some(n100), Some(n50)) => {
                let n300 = cmp::min(n300, remain);
                let n100 = cmp::min(n100, remain - n300);
                let n50 = cmp::min(n50, remain - n300 - n100);

                (n300, n100, n50)
            }

            // Only one missing
            (Some(n300), Some(n100), None) => {
                let n300 = cmp::min(n300, remain);
                let n100 = cmp::min(n100, remain - n300);
                let n50 = remain - n300 - n100;

                (n300, n100, n50)
            }
            (Some(n300), None, Some(n50)) => {
                let n300 = cmp::min(n300, remain);
                let n50 = cmp::min(n50, remain - n300);
                let n100 = remain - n300 - n50;

                (n300, n100, n50)
            }
            (None, Some(n100), Some(n50)) => {
                let n100 = cmp::min(n100, remain);
                let n50 = cmp::min(n50, remain - n100);
                let n300 = remain - n100 - n50;

                (n300, n100, n50)
            }

            // Two missing
            (Some(n300), None, None) => compute_n100_n50(n300),
            (None, Some(n100), None) => compute_n300_n50(n100),
            (None, None, Some(n50)) => compute_n300_n100(n50),

            // All three missing
            (None, None, None) => {
                // Deriving bounds on n300:
                // - Lower bound: minimize n300 by maximizing n50 (n100 = 0)
                //       target_total = 300*n300 + 100*n100 + 50*n50 + tick_score
                //   <=> target_total = 300*n300 + 50*(remaing - n300) + tick_score
                //   <=> target_total - 50*remain - tick_score = 250*n300
                //   <=> (target_total - 50*remain - tick_score) / 250 = n300
                let raw_min300 = (target_total - f64::from(50 * remain + tick_score)) / 250.0;

                // - Upper bound: maximize n300 by minimizing n100 and n50 (both = 0)
                //       target_total = 300*n300 + 100*n100 + 50*n50 + tick_score
                //   <=> (target_total - tick_score) / 300 = n300
                let raw_max300 = (target_total - f64::from(tick_score)) / 300.0;

                let min300 = f64::floor(raw_min300).max(0.0) as u32;
                // 1+ to account for potential floating point inaccuracies
                let max300 = cmp::min(remain, 1 + f64::ceil(raw_max300) as u32);

                let mut best_dist = f64::MAX;
                let mut n300 = 0;
                let mut n100 = 0;
                let mut n50 = remain;

                for new300 in min300..=max300 {
                    let (new300, new100, new50) = compute_n100_n50(new300);

                    let hitresults = OsuHitResults {
                        large_tick_hits,
                        small_tick_hits,
                        slider_end_hits,
                        n300: new300,
                        n100: new100,
                        n50: new50,
                        misses,
                    };

                    let dist = f64::abs(acc - hitresults.accuracy(origin));

                    if dist < best_dist {
                        best_dist = dist;
                        n300 = new300;
                        n100 = new100;
                        n50 = new50;
                    }
                }

                (n300, n100, n50)
            }
        };

        OsuHitResults {
            large_tick_hits,
            small_tick_hits,
            slider_end_hits,
            n300,
            n100,
            n50,
            misses,
        }
    }
}
