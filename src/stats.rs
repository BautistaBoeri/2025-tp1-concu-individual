use std::collections::HashMap;

/// Estructura que almacena todas las estadísticas agregadas del procesamiento de los CSV.
#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub make_count: HashMap<String, usize>,
    pub city_make_count: HashMap<(String, String), usize>,
    pub plate_color_count: HashMap<(String, String), usize>,
    pub month_body_type_count: HashMap<(String, String), usize>,
    pub month_count: HashMap<String, usize>,
}

/// Combina (merge) dos estructuras `Stats`, sumando los conteos de cada campo.
///
/// Devuelve una nueva estructura con los resultados combinados.
pub(crate) fn process_file_merge(mut a: Stats, b: Stats) -> Stats {
    for (k, v) in b.make_count {
        *a.make_count.entry(k).or_insert(0) += v;
    }
    for ((city, make), count) in b.city_make_count {
        let entry = a.city_make_count.entry((city, make)).or_default();
        *entry += count;
    }
    for (k, v) in b.plate_color_count {
        *a.plate_color_count.entry(k).or_insert(0) += v;
    }
    for ((month, body_type), count) in b.month_body_type_count {
        let entry = a
            .month_body_type_count
            .entry((month, body_type))
            .or_default();
        *entry += count;
    }
    for (month, count) in b.month_count {
        *a.month_count.entry(month).or_insert(0) += count;
    }

    a
}
