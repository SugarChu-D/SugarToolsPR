use crate::SearchError;
use crate::good_dates::build_good_dates;
use rng_core::lcg::OffsetType;
use rng_core::lcg::cloud_impl::find_cloud_exists_advances;
use rng_core::lcg::cloud_impl::find_cloud_poke_advances;
use rng_core::lcg::nature::Nature;
use rng_core::models::KeyPresses;
use rng_core::result_base::ResultBase;
use rng_gpu::context::GpuContext;
use rng_gpu::helpers::{GpuInputParams, run_result_base_seedhigh_by_dates};
use rng_gpu::workgroup_size::WorkgroupSize;

#[derive(Debug, Clone)]
pub struct DrilburSearchResult {
    pub seed0: u64,
    pub seed1: u64,
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub key_presses: KeyPresses,
    pub ivs: [u8; 6],
    pub cloud_advances: Vec<u32>,
    pub wild_advances: Vec<u32>,
}

const BATCH_DATES: usize = 256;

pub async fn drilbur_search(
    ds_config: rng_core::models::DSConfig,
    workgroup_size: WorkgroupSize,
) -> Result<Vec<DrilburSearchResult>, SearchError> {
    let batch_size = BATCH_DATES;
    let ctx = GpuContext::new_with_workgroup_size(workgroup_size.as_u32()).await?;
    let mut results = Vec::new();
    let mut seen_seed0: std::collections::HashSet<u64> = std::collections::HashSet::new();

    let iv_min: [u32; 6] = [31, 31, 31, 7, 31, 31];
    let iv_max: [u32; 6] = [31, 31, 31, 31, 31, 31];

    let params = GpuInputParams::new(ds_config, [0, 23], [0, 59], [5, 6], 2, iv_min, iv_max);

    let dates = build_good_dates()?;
    for date_batch in dates.chunks(batch_size) {
        collect_gpu_results(
            &ctx,
            ds_config,
            &params,
            date_batch,
            &mut results,
            &mut seen_seed0,
            batch_size,
        )
        .await?;
    }

    Ok(results)
}

async fn collect_gpu_results(
    ctx: &GpuContext,
    ds_config: rng_core::models::DSConfig,
    params: &GpuInputParams,
    dates: &[rng_core::models::game_date::GameDate],
    results: &mut Vec<DrilburSearchResult>,
    seen_seed0: &mut std::collections::HashSet<u64>,
    batch_size: usize,
) -> Result<(), SearchError> {
    let base_results =
        run_result_base_seedhigh_by_dates(ctx, ds_config, params, dates, batch_size).await?;

    for base in base_results.into_iter() {
        let ResultBase {
            seed0,
            seed1,
            game_time,
            key_presses,
            ivs,
            ..
        } = base;
        if !seen_seed0.insert(seed0) {
            continue; // Skip if seed0 has already been seen
        }

        let cloud_advances = find_cloud_exists_advances(seed0, 24, 40, OffsetType::BW2Continue);

        if cloud_advances.is_empty() {
            continue; // Skip if no valid cloud advances found
        }

        let wild_advances = find_cloud_poke_advances(
            seed0,
            cloud_advances[0] + 4,
            cloud_advances[cloud_advances.len() - 1] + 60,
            &is_target_drilbur,
            OffsetType::BW2Continue,
        );

        if wild_advances.is_empty() {
            continue; // Skip if no valid wild advances found
        }

        results.push(DrilburSearchResult {
            seed0,
            seed1,
            year: game_time.year() as u16,
            month: game_time.month(),
            day: game_time.day(),
            hour: game_time.hour(),
            minute: game_time.minute(),
            second: game_time.second(),
            key_presses,
            ivs,
            cloud_advances,
            wild_advances,
        });
    }
    Ok(())
}

fn is_target_drilbur(poke: &rng_core::lcg::wild_poke::WildPoke) -> bool {
    let slot_ok = poke.slot.is_some_and(|s| s >= 80);
    let nature_ok = poke.nature.as_ref() == Some(&Nature::new(3));
    let ability_ok = poke.ability().is_some_and(|v| v == 1);
    let gender_ok = poke.gender().is_some_and(|g| g < 127);

    slot_ok && nature_ok && ability_ok && gender_ok
}

#[cfg(test)]
mod tests {
    use rng_core::models::{DSConfig, GameVersion};
    use rng_gpu::workgroup_size::WorkgroupSize::W256;
    use std::time::Instant;

    use super::*;

    #[test]
    #[ignore]
    fn test_drilbur_search() {
        let ds_config = DSConfig {
            version: GameVersion::White2,
            region: rng_core::models::Region::JPN,
            timer0: 0x10FA,
            is_dslite: false,
            mac_address: 0x9bf6d93ce,
        };

        let start = Instant::now();
        let results = pollster::block_on(async { drilbur_search(ds_config, W256).await })
            .expect("search failed");
        let elapsed = start.elapsed();
        println!("Elapsed: {:?}", elapsed);
        println!("Total results: {}", results.len());
        println!(
            "seed0, seed1, year, month, day, hour, minute, second, key_presses, h, a, b, c, d, s, clouds, advances"
        );
        for r in results.iter() {
            println!(
                "{:016X}, {:016X}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}",
                r.seed0,
                r.seed1,
                r.year,
                r.month,
                r.day,
                r.hour,
                r.minute,
                r.second,
                r.key_presses.pressed_keys_string(),
                r.ivs[0],
                r.ivs[1],
                r.ivs[2],
                r.ivs[3],
                r.ivs[4],
                r.ivs[5],
                r.cloud_advances
                    .iter()
                    .map(|a| a.to_string())
                    .collect::<Vec<_>>()
                    .join("|"),
                r.wild_advances
                    .iter()
                    .map(|a| a.to_string())
                    .collect::<Vec<_>>()
                    .join("|"),
            );
        }
    }
}
