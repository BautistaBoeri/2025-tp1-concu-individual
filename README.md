
[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/VT9bB7CI)

# TP1 - Procesamiento Concurrente de Infracciones de Tránsito

Bautista Boeri - 110898

## 1. Introducción

Este proyecto procesa grandes volúmenes de datos de infracciones de tránsito en formato CSV, generando estadísticas y resultados en formato JSON. Se utiliza procesamiento concurrente para mejorar la performance siguiendo el modelo fork-join con la librería Rayon.

---

## 2. Descarga de los Datasets

Los archivos originales de infracciones de tránsito de Nueva York se pueden descargar desde [Kaggle](https://www.kaggle.com/datasets/new-york-city/nyc-parking-tickets?select=Parking_Violations_Issued_-_Fiscal_Year_2014__August_2013___June_2014_.csv).

**Instrucciones:**
- Descargá los archivos CSV desde el link anterior.
- Guardalos en la carpeta `data/` del proyecto antes de ejecutar el splitter o el procesamiento principal.

---

## 3. Uso del Splitter de CSV

El script `split_csv_files.py` divide automáticamente todos los archivos CSV de la carpeta `data/` en partes iguales y guarda los resultados en `data_split/`.

### Ejecución del splitter

```bash
python3 split_csv_files.py <num_splits>
```
**Parámetro:**
- `<num_splits>`: En cuántas partes dividir cada archivo CSV (por ejemplo, `2`)

**Ejemplo:**
```bash
python3 split_csv_files.py 2
```
Esto dividirá cada archivo de `data/` en 2 partes y guardará los resultados en `data_split/`.

El dataset original contiene 4 archivos CSV, por lo que tras ejecutar el splitter con `2`, se generarán 8 archivos en total en `data_split/`. Se recomienda splitear la cantidad de veces que sea necesaria para igualar o acercarse a la mayor cantidad de tus cpus disponibles (por ejemplo, si tenés 8 núcleos, splitear en 2). De esta forma, podemos elegir que el programa use mas hilos y sea mas eficiente.

---

## 4. Ejecución del Programa Principal

### Compilación y ejecución
Se recomienda ejecutar en modo release para mejor performance:

```bash
cargo build --release
```

### Ejemplo de ejecución

```bash
cargo run --release <directorio_csvs> <cantidad_threads> <archivo_salida.json>
```

**Parámetros:**
- `<directorio_csvs>`: Carpeta con archivos CSV a procesar (por ejemplo, `data_split`)
- `<cantidad_threads>`: Número de hilos a utilizar (por ejemplo, `4` o `8`)
- `<archivo_salida.json>`: Nombre del archivo de salida con los resultados en JSON

**Ejemplo real:**
```bash
cargo run --release data_split 8 results.json
```

Para ejecutar los tests unitarios:

```bash
cargo test
```

Para ver la documentación generada:

```bash
cargo doc --open
```

---

## 5. Funcionamiento de la Concurrencia

El procesamiento paralelo se realiza usando la librería Rayon y el modelo fork-joint utilizando map-reduce:

- **Procesamiento de archivos:** Se utiliza `par_iter()` para recorrer en paralelo todos los archivos CSV presentes en la carpeta de entrada. Cada archivo es procesado por un hilo distinto del pool configurado con `ThreadPoolBuilder`.
- **Procesamiento de registros:** Dentro de cada archivo, se usa `par_bridge()` para convertir el iterador de registros del CSV en un iterador paralelo. Así, cada registro se procesa en paralelo, aplicando un `map` que transforma el registro en un resultado parcial (`Stats`).
- **Reducción (reduce):** Los resultados parciales de cada registro se combinan usando una operación de `reduce`, que fusiona los distintos `Stats` en uno solo por archivo. Finalmente, los resultados de todos los archivos se combinan nuevamente con un `reduce` global.
- Este enfoque permite aprovechar todos los núcleos del procesador y escalar el procesamiento tanto a nivel de archivos como de registros, logrando una reducción significativa del tiempo total de cómputo.

En resumen, el flujo es: **archivos en paralelo (`par_iter`) → registros en paralelo (`par_bridge` + `map`) → reducción (`reduce`)**.

---

## 6. Comparación de Performance según Cantidad de Threads

Se realizaron pruebas ejecutando el procesamiento principal con diferentes cantidades de threads para observar el impacto en el tiempo de ejecución.

### Ejecuciones realizadas

Se ejecutó el siguiente comando cambiando la cantidad de threads:

```bash
cargo run --release data_split <threads> results.json
```

#### Resultados obtenidos

| Threads | Tiempo de ejecución | Memoria usada |
|---------|---------------------|---------------|
|   1     |      52.19s         |      17.22 MB   |
|   2     |      25.92s         |      17.20 MB   |
|   4     |      20.92s         |     23.21 MB   |
|   8     |      16.89s         |     26.07 MB   |

### Reflexión

Se observa que al aumentar la cantidad de threads, el tiempo de procesamiento disminuye considerablemente, especialmente al pasar de 1 a 2. Esto demuestra que el procesamiento paralelo escala bien y aprovecha los recursos del sistema. Sin embargo, a partir de cierto punto, agregar más threads puede tener retornos no tan grandes debido a la sobrecarga de sincronización y a la cantidad de núcleos físicos disponibles en el equipo.

En resumen, el uso de concurrencia permite procesar grandes volúmenes de datos de manera mucho más eficiente, pero siempre es recomendable medir y ajustar la cantidad de threads según el hardware disponible.

## 7. Estructura del Proyecto

```
├── src/
│   ├── main.rs           # Punto de entrada, parseo de argumentos y orquestación
│   ├── processor.rs      # Lógica de procesamiento concurrente de CSV
│   ├── output_json.rs    # Serialización y escritura de resultados en JSON
│   ├── stats.rs          # Definición de estructuras y funciones de estadísticas
│   ├── queries.rs        # Consultas específicas sobre los datos
│   ├── constants.rs      # Constantes de columnas
│   └── args.rs           # Manejo de argumentos de línea de comandos
├── tests/               # Tests unitarios e integrados
│   └── query_verification_tests.rs  # Tests unitarios de las consultas concurrentes
├── split_csv_files.py    # Script para dividir archivos CSV
├── data/                 # Archivos CSV originales
├── data_split/           # Archivos CSV divididos
├── Cargo.toml            # Configuración de dependencias de Rust
├── README.md             # Documentación del proyecto
```

---

## 8. Consultas Implementadas

El programa calcula y reporta las siguientes estadísticas:

- **Top 5 de infracciones por marcas de vehículos**
- **Top 5 de infracciones por marcas y ciudad**
- **Top 5 de infracciones por tipo de placa y color**
- **Top 5 de infracciones por mes y tipo de carrocería**
- **Top 5 de infracciones por mes**

Estas consultas se pueden adaptar fácilmente agregando lógica en `processor.rs` y `queries.rs`. Se obtienen resultados en formato JSON para fácil análisis posterior. Este archivo va a ser el que se especifique en la línea de comandos al ejecutar el programa principal. Este va a contener los resultados de todas las consultas en un solo archivo.

Se obtendra un archivo json con el siguiente formato:

```json
{
  "top_5_vehicle_makes": [
    { "rank": 1, "name": "FORD", "count": 53 },
    { "rank": 2, "name": "TOYOT", "count": 44 },
    .
    .
  ],
  "top_5_city_make_combinations": [
    { "rank": 1, "key1": "NY", "key2": "FORD", "count": 25 },
    { "rank": 2, "key1": "NY", "key2": "CHEVR", "count": 12 }
    .
    .
  ],
  "top_5_plate_color_combinations": [
    { "rank": 1, "key1": "PAS", "key2": "GY", "count": 56 },
    { "rank": 2, "key1": "PAS", "key2": "BK", "count": 41 }
    .
    .
  ],
  "top_5_month_body_type_combinations": [
    { "rank": 1, "key1": "10", "key2": "SUBN", "count": 12 },
    { "rank": 2, "key1": "01", "key2": "SUBN", "count": 12 }
    .
    .
  ],
  "monthly_infractions": [
    { "rank": 1, "name": "10", "count": 39 },
    { "rank": 2, "name": "03", "count": 38 }
    .
    .
  ]
}
```

---

## 9. Posibles Mejoras Futuras

 Implementar tests que evaluen la concurrencia y la performance. Actualmente solo se cuenta con tests unitarios para las consultas.

Se podria balancear mejor la carga de trabajo entre threads, por ejemplo dividiendo los archivos CSV en partes iguales. Asi como spliteamos los archivos, tal vez se podria haber juntado todos y splitear en partes iguales.

