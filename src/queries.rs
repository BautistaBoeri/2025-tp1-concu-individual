use std::collections::HashMap;
/// Devuelve el top N de una columna a partir de un `HashMap<String, usize>`.
///
/// Ordena por valor descendente y retorna los N primeros pares (clave, conteo).
pub fn top_n_column(map: &HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut v: Vec<_> = map.iter().map(|(k, &c)| (k.clone(), c)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.into_iter().take(n).collect()
}

/// Devuelve el top N de combinaciones de dos claves a partir de un `HashMap<(String, String), usize>`.
///
/// Ordena por valor descendente y retorna los N primeros pares ((clave1, clave2), conteo).
pub fn top_n_per_group(
    map: &HashMap<(String, String), usize>,
    top_n: usize,
) -> Vec<((String, String), usize)> {
    let mut entries: Vec<_> = map.iter().collect();

    // Orden descendente por conteo
    entries.sort_by(|a, b| b.1.cmp(a.1));

    // Tomamos los top_n y clonamos a (String, String)
    entries
        .into_iter()
        .take(top_n)
        .map(|(k, v)| ((k.0.clone(), k.1.clone()), *v))
        .collect()
}
