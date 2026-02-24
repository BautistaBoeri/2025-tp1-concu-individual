use parallel_summons::{output_json, processor, queries};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// Crea un archivo CSV de prueba con datos controlados
fn create_test_csv(dir: &Path, filename: &str, records: &[&str]) -> String {
    let file_path = dir.join(filename);

    // Header del CSV (las 40 columnas esperadas)
    let header = "Summons Number,Plate ID,Registration State,Plate Type,Issue Date,Violation Code,Vehicle Body Type,Vehicle Make,Issuing Agency,Street Code1,Street Code2,Street Code3,Vehicle Expiration Date,Violation Location,Violation Precinct,Issuer Precinct,Issuer Code,Issuer Command,Issuer Squad,Violation Time,Time First Observed,Violation County,Violation In Front Of Or Opposite,House Number,Street Name,Intersecting Street,Date First Observed,Law Section,Sub Division,Violation Legal Code,Days Parking In Effect,From Hours In Effect,To Hours In Effect,Vehicle Color,Unregistered Vehicle?,Vehicle Year,Meter Number,Feet From Curb,Violation Post Code,Violation Description";

    let mut content = String::new();
    content.push_str(header);
    content.push('\n');

    for record in records {
        content.push_str(record);
        content.push('\n');
    }

    fs::write(&file_path, content).unwrap();
    file_path.to_string_lossy().to_string()
}

#[test]
fn test_vehicle_make_counts() {
    let temp_dir = TempDir::new().unwrap();

    // Datos de prueba controlados
    let test_records = [
        "1,ABC123,NY,PAS,01/15/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,123,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2020,,0,,NO STANDING",
        "2,DEF456,NY,PAS,02/15/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,124,MAIN ST,BROADWAY,02/15/2024,408,A,1,SMTWTFS,0800A,0600P,BLACK,0,2021,,0,,NO STANDING",
        "3,GHI789,NY,PAS,01/15/2024,46,SUV,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,K,F,125,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,RED,0,2019,,0,,NO STANDING",
        "4,JKL012,NY,PAS,03/15/2024,46,SDN,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,Q,F,126,MAIN ST,BROADWAY,03/15/2024,408,A,1,SMTWTFS,0800A,0600P,BLUE,0,2020,,0,,NO STANDING",
        "5,MNO345,NY,COM,01/15/2024,46,TRK,HONDA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,127,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,GREEN,0,2022,,0,,NO STANDING",
    ];

    let csv_path = create_test_csv(temp_dir.path(), "test.csv", &test_records);

    // Procesar el archivo
    let stats = processor::process_file(&csv_path);

    // Verificar conteos de marcas
    assert_eq!(stats.make_count.get("TOYOTA"), Some(&2)); // 2 TOYOTAs
    assert_eq!(stats.make_count.get("FORD"), Some(&2)); // 2 FORDs
    assert_eq!(stats.make_count.get("HONDA"), Some(&1)); // 1 HONDA
    assert_eq!(stats.make_count.len(), 3); // Solo 3 marcas diferentes

    println!("✅ test_vehicle_make_counts passed");
}

#[test]
fn test_city_make_combinations() {
    let temp_dir = TempDir::new().unwrap();

    let test_records = [
        "1,ABC123,NY,PAS,01/15/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,123,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2020,,0,,NO STANDING",
        "2,DEF456,NY,PAS,02/15/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,124,MAIN ST,BROADWAY,02/15/2024,408,A,1,SMTWTFS,0800A,0600P,BLACK,0,2021,,0,,NO STANDING",
        "3,GHI789,NY,PAS,01/15/2024,46,SUV,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,K,F,125,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,RED,0,2019,,0,,NO STANDING",
        "4,JKL012,NY,PAS,03/15/2024,46,SDN,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,K,F,126,MAIN ST,BROADWAY,03/15/2024,408,A,1,SMTWTFS,0800A,0600P,BLUE,0,2020,,0,,NO STANDING",
    ];

    let csv_path = create_test_csv(temp_dir.path(), "test.csv", &test_records);
    let stats = processor::process_file(&csv_path);

    // Verificar combinaciones ciudad-marca
    assert_eq!(
        stats
            .city_make_count
            .get(&("NY".to_string(), "TOYOTA".to_string())),
        Some(&2)
    ); // NY + TOYOTA = 2
    assert_eq!(
        stats
            .city_make_count
            .get(&("K".to_string(), "FORD".to_string())),
        Some(&2)
    ); // K + FORD = 2
    assert_eq!(stats.city_make_count.len(), 2); // Solo 2 combinaciones

    println!("✅ test_city_make_combinations passed");
}

#[test]
fn test_plate_color_combinations() {
    let temp_dir = TempDir::new().unwrap();

    let test_records = [
        "1,ABC123,NY,PAS,01/15/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,123,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2020,,0,,NO STANDING",
        "2,DEF456,NY,PAS,02/15/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,124,MAIN ST,BROADWAY,02/15/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2021,,0,,NO STANDING",
        "3,GHI789,NY,COM,01/15/2024,46,SUV,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,K,F,125,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,RED,0,2019,,0,,NO STANDING",
    ];

    let csv_path = create_test_csv(temp_dir.path(), "test.csv", &test_records);
    let stats = processor::process_file(&csv_path);

    // Verificar combinaciones placa-color
    assert_eq!(
        stats
            .plate_color_count
            .get(&("PAS".to_string(), "WHITE".to_string())),
        Some(&2)
    ); // PAS + WHITE = 2
    assert_eq!(
        stats
            .plate_color_count
            .get(&("COM".to_string(), "RED".to_string())),
        Some(&1)
    ); // COM + RED = 1
    assert_eq!(stats.plate_color_count.len(), 2);

    println!("✅ test_plate_color_combinations passed");
}

#[test]
fn test_month_body_type_combinations() {
    let temp_dir = TempDir::new().unwrap();

    let test_records = [
        "1,ABC123,NY,PAS,01/15/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,123,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2020,,0,,NO STANDING",
        "2,DEF456,NY,PAS,01/20/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,124,MAIN ST,BROADWAY,01/20/2024,408,A,1,SMTWTFS,0800A,0600P,BLACK,0,2021,,0,,NO STANDING",
        "3,GHI789,NY,PAS,02/15/2024,46,SUV,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,K,F,125,MAIN ST,BROADWAY,02/15/2024,408,A,1,SMTWTFS,0800A,0600P,RED,0,2019,,0,,NO STANDING",
    ];

    let csv_path = create_test_csv(temp_dir.path(), "test.csv", &test_records);
    let stats = processor::process_file(&csv_path);

    // Verificar combinaciones mes-tipo de vehículo
    assert_eq!(
        stats
            .month_body_type_count
            .get(&("01".to_string(), "SDN".to_string())),
        Some(&2)
    ); // 01 + SDN = 2
    assert_eq!(
        stats
            .month_body_type_count
            .get(&("02".to_string(), "SUV".to_string())),
        Some(&1)
    ); // 02 + SUV = 1
    assert_eq!(stats.month_body_type_count.len(), 2);

    println!("✅ test_month_body_type_combinations passed");
}

#[test]
fn test_monthly_infractions() {
    let temp_dir = TempDir::new().unwrap();

    let test_records = [
        "1,ABC123,NY,PAS,01/15/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,123,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2020,,0,,NO STANDING",
        "2,DEF456,NY,PAS,01/20/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,124,MAIN ST,BROADWAY,01/20/2024,408,A,1,SMTWTFS,0800A,0600P,BLACK,0,2021,,0,,NO STANDING",
        "3,GHI789,NY,PAS,02/15/2024,46,SUV,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,K,F,125,MAIN ST,BROADWAY,02/15/2024,408,A,1,SMTWTFS,0800A,0600P,RED,0,2019,,0,,NO STANDING",
        "4,JKL012,NY,PAS,03/15/2024,46,TRK,HONDA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,Q,F,126,MAIN ST,BROADWAY,03/15/2024,408,A,1,SMTWTFS,0800A,0600P,BLUE,0,2020,,0,,NO STANDING",
    ];

    let csv_path = create_test_csv(temp_dir.path(), "test.csv", &test_records);
    let stats = processor::process_file(&csv_path);

    // Verificar conteos mensuales
    assert_eq!(stats.month_count.get("01"), Some(&2)); // Enero = 2 infracciones
    assert_eq!(stats.month_count.get("02"), Some(&1)); // Febrero = 1 infracción
    assert_eq!(stats.month_count.get("03"), Some(&1)); // Marzo = 1 infracción
    assert_eq!(stats.month_count.len(), 3);

    println!("✅ test_monthly_infractions passed");
}

#[test]
fn test_queries_top_n_functions() {
    let temp_dir = TempDir::new().unwrap();

    let test_records = [
        "1,ABC123,NY,PAS,01/15/2024,46,SDN,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,123,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2020,,0,,NO STANDING",
        "2,DEF456,NY,PAS,01/20/2024,46,SDN,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,124,MAIN ST,BROADWAY,01/20/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2021,,0,,NO STANDING",
        "3,GHI789,NY,PAS,02/15/2024,46,SUV,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,K,F,125,MAIN ST,BROADWAY,02/15/2024,408,A,1,SMTWTFS,0800A,0600P,RED,0,2019,,0,,NO STANDING",
        "4,JKL012,NY,PAS,03/15/2024,46,TRK,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,Q,F,126,MAIN ST,BROADWAY,03/15/2024,408,A,1,SMTWTFS,0800A,0600P,BLUE,0,2020,,0,,NO STANDING",
    ];

    let csv_path = create_test_csv(temp_dir.path(), "test.csv", &test_records);
    let stats = processor::process_file(&csv_path);

    // Test top_n_column para marcas de vehículos
    let top_makes = queries::top_n_column(&stats.make_count, 2);
    assert_eq!(top_makes.len(), 2);
    assert_eq!(top_makes[0], ("FORD".to_string(), 3)); // FORD debe ser primero con 3
    assert_eq!(top_makes[1], ("TOYOTA".to_string(), 1)); // TOYOTA segundo con 1

    // Test top_n_per_group para combinaciones ciudad-marca
    let top_city_makes = queries::top_n_per_group(&stats.city_make_count, 3);
    assert!(top_city_makes.len() <= 3);
    // NY-FORD debería estar en los resultados
    let ny_ford_found = top_city_makes
        .iter()
        .any(|((city, make), _)| city == "NY" && make == "FORD");
    assert!(ny_ford_found);

    println!("✅ test_queries_top_n_functions passed");
}

#[test]
fn test_process_files_multiple_csvs() {
    let temp_dir = TempDir::new().unwrap();

    // Crear múltiples archivos CSV
    let records1 = [
        "1,ABC123,NY,PAS,01/15/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,123,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2020,,0,,NO STANDING",
        "2,DEF456,NY,PAS,01/20/2024,46,SDN,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,124,MAIN ST,BROADWAY,01/20/2024,408,A,1,SMTWTFS,0800A,0600P,BLACK,0,2021,,0,,NO STANDING",
    ];

    let records2 = [
        "3,GHI789,NY,PAS,02/15/2024,46,SUV,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,K,F,125,MAIN ST,BROADWAY,02/15/2024,408,A,1,SMTWTFS,0800A,0600P,RED,0,2019,,0,,NO STANDING",
        "4,JKL012,NY,PAS,03/15/2024,46,TRK,HONDA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,Q,F,126,MAIN ST,BROADWAY,03/15/2024,408,A,1,SMTWTFS,0800A,0600P,BLUE,0,2020,,0,,NO STANDING",
    ];

    create_test_csv(temp_dir.path(), "file1.csv", &records1);
    create_test_csv(temp_dir.path(), "file2.csv", &records2);

    // Procesar múltiples archivos
    let combined_stats = processor::process_files(temp_dir.path().to_str().unwrap(), 2).unwrap();

    // Verificar que los datos se combinaron correctamente
    assert_eq!(combined_stats.make_count.get("TOYOTA"), Some(&2)); // 2 TOYOTAs del primer archivo
    assert_eq!(combined_stats.make_count.get("FORD"), Some(&1)); // 1 FORD del segundo archivo
    assert_eq!(combined_stats.make_count.get("HONDA"), Some(&1)); // 1 HONDA del segundo archivo

    // Verificar infracciones mensuales combinadas
    assert_eq!(combined_stats.month_count.get("01"), Some(&2)); // 2 de enero del primer archivo
    assert_eq!(combined_stats.month_count.get("02"), Some(&1)); // 1 de febrero del segundo archivo
    assert_eq!(combined_stats.month_count.get("03"), Some(&1)); // 1 de marzo del segundo archivo

    println!("✅ test_process_files_multiple_csvs passed");
}

#[test]
fn test_json_output_pipeline() {
    let temp_dir = TempDir::new().unwrap();

    // Crear datos de prueba que generen resultados predecibles
    let test_records = [
        // Más FORDs que TOYOTAs para verificar el ranking
        "1,ABC123,NY,PAS,01/15/2024,46,SDN,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,123,MAIN ST,BROADWAY,01/15/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2020,,0,,NO STANDING",
        "2,DEF456,NY,PAS,01/20/2024,46,SDN,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,124,MAIN ST,BROADWAY,01/20/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2021,,0,,NO STANDING",
        "3,GHI789,NY,PAS,01/25/2024,46,SDN,FORD,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,NY,F,125,MAIN ST,BROADWAY,01/25/2024,408,A,1,SMTWTFS,0800A,0600P,WHITE,0,2019,,0,,NO STANDING",
        "4,JKL012,NY,PAS,02/15/2024,46,SUV,TOYOTA,P,10030,10040,10050,12/31/2024,STREET,75,75,123456,075,A,1200P,1200P,K,F,126,MAIN ST,BROADWAY,02/15/2024,408,A,1,SMTWTFS,0800A,0600P,RED,0,2020,,0,,NO STANDING",
    ];

    let csv_path = create_test_csv(temp_dir.path(), "test.csv", &test_records);
    let stats = processor::process_file(&csv_path);

    // Generar el reporte JSON
    let json_report = output_json::generate_json_report(&stats);

    // Verificar estructura del JSON
    assert_eq!(json_report.top_5_vehicle_makes.len(), 2); // FORD y TOYOTA

    // Verificar que FORD está primero (tiene más conteo)
    assert_eq!(json_report.top_5_vehicle_makes[0].rank, 1);
    assert_eq!(json_report.top_5_vehicle_makes[0].name, "FORD");
    assert_eq!(json_report.top_5_vehicle_makes[0].count, 3);

    // Verificar que TOYOTA está segundo
    assert_eq!(json_report.top_5_vehicle_makes[1].rank, 2);
    assert_eq!(json_report.top_5_vehicle_makes[1].name, "TOYOTA");
    assert_eq!(json_report.top_5_vehicle_makes[1].count, 1);

    // Verificar combinaciones ciudad-marca
    assert!(!json_report.top_5_city_make_combinations.is_empty());
    let ny_ford_combo = json_report
        .top_5_city_make_combinations
        .iter()
        .find(|entry| entry.key1 == "NY" && entry.key2 == "FORD");
    assert!(ny_ford_combo.is_some());
    assert_eq!(ny_ford_combo.unwrap().count, 3);

    // Verificar combinaciones placa-color
    assert!(!json_report.top_5_plate_color_combinations.is_empty());
    let pas_white_combo = json_report
        .top_5_plate_color_combinations
        .iter()
        .find(|entry| entry.key1 == "PAS" && entry.key2 == "WHITE");
    assert!(pas_white_combo.is_some());
    assert_eq!(pas_white_combo.unwrap().count, 3);

    // Verificar infracciones mensuales
    assert!(!json_report.monthly_infractions.is_empty());
    let jan_infractions = json_report
        .monthly_infractions
        .iter()
        .find(|entry| entry.name == "01");
    assert!(jan_infractions.is_some());
    assert_eq!(jan_infractions.unwrap().count, 3); // 3 en enero

    // Verificar que se puede serializar a JSON
    let json_string = serde_json::to_string_pretty(&json_report);
    assert!(json_string.is_ok());

    // Verificar que el JSON contiene las claves esperadas
    let json_value: serde_json::Value = serde_json::from_str(&json_string.unwrap()).unwrap();
    assert!(json_value["top_5_vehicle_makes"].is_array());
    assert!(json_value["top_5_city_make_combinations"].is_array());
    assert!(json_value["top_5_plate_color_combinations"].is_array());
    assert!(json_value["top_5_month_body_type_combinations"].is_array());
    assert!(json_value["monthly_infractions"].is_array());

    println!("✅ test_json_output_pipeline passed - JSON generation works end-to-end");
}
