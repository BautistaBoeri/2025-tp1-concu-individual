use chrono::NaiveDate;
use csv::StringRecord;
use memory_stats::memory_stats;
use rayon::prelude::*;
use rayon::ThreadPoolBuilder;
use std::fs::File;
use std::io::{self, BufReader};
use std::time::Instant;

/// Procesa un archivo CSV y devuelve una estructura `Stats` con los conteos agregados de ese archivo.
///
/// Lee el archivo en paralelo y computa los resultados usando map-reduce.
pub fn process_file(file_path: &str) -> crate::stats::Stats {
    let file = File::open(file_path).expect("No se pudo abrir el archivo");
    let reader = BufReader::new(file);
    let mut csv_reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_reader(reader);

    let records = csv_reader.records().par_bridge().filter_map(|r| r.ok());

    records
        .map(|rec: StringRecord| {
            let mut stats = crate::stats::Stats::default();
            // Vehicle Make
            if let Some(make) = rec.get(crate::constants::COL_VEHICLE_MAKE) {
                let make = make.trim();
                if !make.is_empty() {
                    *stats.make_count.entry(make.to_string()).or_insert(0) += 1;
                }
            }
            // Top marcas por ciudad
            if let (Some(city), Some(make)) = (
                rec.get(crate::constants::COL_VIOLATION_COUNTY),
                rec.get(crate::constants::COL_VEHICLE_MAKE),
            ) {
                let city = city.trim();
                let make = make.trim();
                if !city.is_empty() && !make.is_empty() {
                    *stats
                        .city_make_count
                        .entry((city.to_string(), make.to_string()))
                        .or_insert(0) += 1;
                }
            }
            // Placa x Color
            if let (Some(plate), Some(color)) = (
                rec.get(crate::constants::COL_PLATE_TYPE),
                rec.get(crate::constants::COL_VEHICLE_COLOR),
            ) {
                let plate = plate.trim();
                let color = color.trim();
                if !plate.is_empty() && !color.is_empty() {
                    *stats
                        .plate_color_count
                        .entry((plate.to_string(), color.to_string()))
                        .or_insert(0) += 1;
                }
            }
            // Mes x Tipo de carrocería
            if let (Some(issue_date), Some(body_type)) = (
                rec.get(crate::constants::COL_ISSUE_DATE),
                rec.get(crate::constants::COL_VEHICLE_BODY_TYPE),
            ) {
                let body_type = body_type.trim();
                let month = NaiveDate::parse_from_str(issue_date.trim(), "%m/%d/%Y")
                    .map(|d| d.format("%m").to_string())
                    .unwrap_or_default();
                if !month.is_empty() && !body_type.is_empty() {
                    *stats
                        .month_body_type_count
                        .entry((month.clone(), body_type.to_string()))
                        .or_insert(0) += 1;
                }
                if !month.is_empty() {
                    *stats.month_count.entry(month).or_insert(0) += 1;
                }
            }
            stats
        })
        .reduce(
            crate::stats::Stats::default,
            crate::stats::process_file_merge,
        )
}

/// Procesa todos los archivos CSV de un directorio en paralelo, usando la cantidad de hilos indicada.
///
/// Devuelve la suma global de estadísticas de todos los archivos.
pub fn process_files(path: &str, num_threads: usize) -> io::Result<crate::stats::Stats> {
    let pool = ThreadPoolBuilder::new()
        .num_threads(num_threads)
        .build()
        .expect("No se pudo crear threadpool");

    let files = std::fs::read_dir(path)?
        .filter_map(|entry| {
            entry.ok().and_then(|e| {
                let path = e.path();
                if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("csv") {
                    Some(path.to_str().unwrap().to_string())
                } else {
                    None
                }
            })
        })
        .collect::<Vec<String>>();

    let stats = pool.install(|| {
        let start = Instant::now();

        let results: Vec<crate::stats::Stats> = files
            .par_iter()
            .map(|file| {
                println!("Procesando archivo: {file}");
                process_file(file)
            })
            .collect();

        // Reducir todos los Stats
        let global = results
            .into_par_iter()
            .reduce(crate::stats::Stats::default, |a, b| {
                crate::stats::process_file_merge(a, b)
            });
        println!("\nTiempo total de procesamiento: {:.2?}", start.elapsed());

        // Mostrar memoria máxima utilizada por el proceso (resident set size)
        if let Some(mem) = memory_stats() {
            let mem_mb = mem.physical_mem as f64 / 1024.0 / 1024.0;
            println!("Memoria física máxima utilizada: {:.2} MB", mem_mb);
        } else {
            println!("No se pudo obtener el uso de memoria.");
        }

        global // Return the stats
    });

    Ok(stats)
}
