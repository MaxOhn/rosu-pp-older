use rosu_pp::any::HitResultGenerator;
use rosu_pp::any::hitresult_generator::{Closest, Fast};
use crate::fruits_2025_october::Catch;
use crate::fruits_2025_october::CatchHitResults;
use crate::fruits_2025_october::performance::inspect::InspectCatchPerformance;

impl HitResultGenerator<Catch> for Closest {
    fn generate_hitresults(inspect: InspectCatchPerformance) -> CatchHitResults {
        <Fast as HitResultGenerator<Catch>>::generate_hitresults(inspect)
    }
}

