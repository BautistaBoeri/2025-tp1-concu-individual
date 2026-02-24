use std::env;

pub struct Args {
    /// Ruta al directorio con los CSV.
    pub input: String,
    /// Cantidad de hilos a usar.
    pub thread_quantity: usize,
    /// Ruta del archivo de salida JSON.
    pub json_output: Option<String>,
}

impl Args {
    /// Parsea los argumentos de línea de comandos y construye la estructura `Args`.
    pub fn from_args() -> Self {
        let args: Vec<String> = env::args().collect();
        if args.len() != 4 {
            eprintln!("Error en la cantidad de argumentos: cargo run <input-path> <num-threads> <json-output-file>");
            std::process::exit(1);
        }

        Self {
            input: args[1].clone(),
            thread_quantity: args[2].parse().expect("Número de hilos inválido"),
            json_output: Some(args[3].clone()),
        }
    }
}
