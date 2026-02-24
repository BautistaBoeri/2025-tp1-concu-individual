use crate::{queries, stats};
use serde::Serialize;

/// Estructura principal del reporte JSON generado a partir de las estadísticas.
#[derive(Serialize)]
pub struct JsonReport {
    pub top_5_vehicle_makes: Vec<RankingEntry>,
    pub top_5_city_make_combinations: Vec<CombinationEntry>,
    pub top_5_plate_color_combinations: Vec<CombinationEntry>,
    pub top_5_month_body_type_combinations: Vec<CombinationEntry>,
    pub monthly_infractions: Vec<RankingEntry>,
}

/// Entrada de ranking simple (por ejemplo, top de marcas o meses).
#[derive(Serialize)]
pub struct RankingEntry {
    pub rank: usize,
    pub name: String,
    pub count: usize,
}

/// Entrada de ranking para combinaciones de dos claves (por ejemplo, ciudad-marca).
#[derive(Serialize)]
pub struct CombinationEntry {
    pub rank: usize,
    pub key1: String,
    pub key2: String,
    pub count: usize,
}

/// Genera el reporte JSON a partir de una estructura `Stats`.
///
/// Devuelve un `JsonReport` listo para serializar.
pub fn generate_json_report(stats: &stats::Stats) -> JsonReport {
    // Top 5 marcas de vehículos
    let top_makes = queries::top_n_column(&stats.make_count, 5);
    let top_5_vehicle_makes: Vec<RankingEntry> = top_makes
        .iter()
        .enumerate()
        .map(|(idx, (make, count))| RankingEntry {
            rank: idx + 1,
            name: make.clone(),
            count: *count,
        })
        .collect();

    // Top 5 combinaciones ciudad-marca
    let top_city_makes = queries::top_n_per_group(&stats.city_make_count, 5);
    let top_5_city_make_combinations: Vec<CombinationEntry> = top_city_makes
        .iter()
        .enumerate()
        .map(|(idx, ((city, make), count))| CombinationEntry {
            rank: idx + 1,
            key1: city.clone(),
            key2: make.clone(),
            count: *count,
        })
        .collect();

    // Top 5 combinaciones placa-color
    let top_plate_colors = queries::top_n_per_group(&stats.plate_color_count, 5);
    let top_5_plate_color_combinations: Vec<CombinationEntry> = top_plate_colors
        .iter()
        .enumerate()
        .map(|(idx, ((plate, color), count))| CombinationEntry {
            rank: idx + 1,
            key1: plate.clone(),
            key2: color.clone(),
            count: *count,
        })
        .collect();

    // Top 5 combinaciones mes-tipo de vehículo
    let top_month_body = queries::top_n_per_group(&stats.month_body_type_count, 5);
    let top_5_month_body_type_combinations: Vec<CombinationEntry> = top_month_body
        .iter()
        .enumerate()
        .map(|(idx, ((month, body_type), count))| CombinationEntry {
            rank: idx + 1,
            key1: month.clone(),
            key2: body_type.clone(),
            count: *count,
        })
        .collect();

    // Infracciones por mes (top 12)
    let top_months = queries::top_n_column(&stats.month_count, 12);
    let monthly_infractions: Vec<RankingEntry> = top_months
        .iter()
        .enumerate()
        .map(|(idx, (month, count))| RankingEntry {
            rank: idx + 1,
            name: month.clone(),
            count: *count,
        })
        .collect();

    JsonReport {
        top_5_vehicle_makes,
        top_5_city_make_combinations,
        top_5_plate_color_combinations,
        top_5_month_body_type_combinations,
        monthly_infractions,
    }
}
