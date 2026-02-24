mod args;
mod constants;
mod output_json;
mod processor;
mod queries;
mod stats;

use args::Args;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let args = Args::from_args();
    let stats = processor::process_files(&args.input, args.thread_quantity)
        .expect("Error procesando archivos");

    // Generar salida JSON
    if let Some(json_path) = &args.json_output {
        let json_report = output_json::generate_json_report(&stats);
        let json_output =
            serde_json::to_string_pretty(&json_report).expect("Error serializando a JSON");
        fs::write(json_path, json_output)?;
        println!("Salida JSON guardada en: {}", json_path);
    } else {
        eprintln!("Error: se requiere archivo de salida JSON");
        std::process::exit(1);
    }

    Ok(())
}
