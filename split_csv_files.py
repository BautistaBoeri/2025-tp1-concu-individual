#!/usr/bin/env python3
"""
Script para dividir archivos CSV en múltiples partes más pequeñas de la carpeta data/
y guardar los archivos resultantes en data_split/.
Uso: python split_csv_files.py <num_splits>
Ejemplo: python split_csv_files.py 8
"""

import os
import sys
import csv
import math
from pathlib import Path

def count_records(file_path):
    """Cuenta el número de registros en un archivo CSV (excluyendo header)"""
    with open(file_path, 'r', encoding='utf-8') as f:
        reader = csv.reader(f)
        next(reader)  # Skip header
        return sum(1 for _ in reader)

def split_csv_file(input_file, output_dir, num_splits):
    """Divide un archivo CSV en num_splits partes"""
    print(f"📄 Procesando: {input_file}")
    
    # Contar registros totales
    total_records = count_records(input_file)
    records_per_split = math.ceil(total_records / num_splits)
    
    print(f"   Total registros: {total_records:,}")
    print(f"   Registros por split: {records_per_split:,}")
    
    # Leer header
    with open(input_file, 'r', encoding='utf-8') as f:
        reader = csv.reader(f)
        header = next(reader)
    
    # Crear archivos divididos
    base_name = Path(input_file).stem
    
    with open(input_file, 'r', encoding='utf-8') as f:
        reader = csv.reader(f)
        next(reader)  # Skip header
        
        for split_num in range(num_splits):
            output_file = output_dir / f"{base_name}_part_{split_num + 1:02d}.csv"
            
            with open(output_file, 'w', newline='', encoding='utf-8') as out_f:
                writer = csv.writer(out_f)
                writer.writerow(header)  # Escribir header
                
                records_written = 0
                for record in reader:
                    writer.writerow(record)
                    records_written += 1
                    
                    if records_written >= records_per_split:
                        break
                
                print(f"   ✅ Creado: {output_file} ({records_written:,} registros)")
            
            # Si ya no hay más registros, parar
            if records_written < records_per_split:
                break

def main():
    if len(sys.argv) != 2:
        print("Uso: python split_csv_files.py <num_splits>")
        print("Ejemplo: python split_csv_files.py 8")
        sys.exit(1)
    
    try:
        num_splits = int(sys.argv[1])
        if num_splits <= 0:
            raise ValueError("El número de splits debe ser positivo")
    except ValueError as e:
        print(f"Error: {e}")
        sys.exit(1)
    
    # Directorios
    data_dir = Path("data")
    output_dir = Path("data_split")
    
    if not data_dir.exists():
        print(f"Error: No se encuentra el directorio {data_dir}")
        sys.exit(1)
    
    # Crear directorio de salida
    output_dir.mkdir(exist_ok=True)
    print(f"📁 Directorio de salida: {output_dir}")
    
    # Buscar archivos CSV en data/
    csv_files = list(data_dir.glob("*.csv"))
    
    if not csv_files:
        print(f"No se encontraron archivos CSV en {data_dir}")
        sys.exit(1)
    
    print(f"🔍 Encontrados {len(csv_files)} archivos CSV:")
    for f in csv_files:
        print(f"   - {f.name}")
    
    print(f"\n🔪 Dividiendo cada archivo en {num_splits} partes...")
    print(f"📊 Total archivos resultantes: {len(csv_files)} × {num_splits} = {len(csv_files) * num_splits}")
    
    # Procesar cada archivo
    total_output_files = 0
    for csv_file in csv_files:
        try:
            split_csv_file(csv_file, output_dir, num_splits)
            total_output_files += num_splits
            print()
        except Exception as e:
            print(f"❌ Error procesando {csv_file}: {e}")
    
    print(f"✅ Proceso completado!")
    print(f"📈 Archivos creados: {total_output_files}")
    print(f"📂 Ubicación: {output_dir.absolute()}")

if __name__ == "__main__":
    main()