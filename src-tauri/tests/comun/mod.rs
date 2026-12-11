//! Utilidades compartidas de pruebas de lectura y estado IPC.

// Cada binario de integración usa solo las utilidades que necesita.
#![allow(dead_code)]

pub mod estado;

/// Un ZIP con sus entradas sin comprimir y en el orden dado.
///
/// Para las pruebas que necesitan un EPUB con una forma concreta -una
/// superposición, un audio- y no la de `epub_lector.rs`. El lector de contenedores
/// no comprueba el CRC, y sin comprimir no hace falta nada más que la estructura.
pub fn zip_sin_comprimir(entradas: &[(&str, &[u8])]) -> Vec<u8> {
    let mut salida = Vec::new();
    let mut central = Vec::new();
    for (nombre, datos) in entradas {
        let offset = u32::try_from(salida.len()).expect("cabe");
        let largo = u32::try_from(datos.len()).expect("cabe");
        let nombre = nombre.as_bytes();
        let largo_nombre = u16::try_from(nombre.len()).expect("cabe").to_le_bytes();
        salida.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04, 20, 0, 0, 0, 0, 0]);
        salida.extend_from_slice(&[0; 8]);
        salida.extend_from_slice(&largo.to_le_bytes());
        salida.extend_from_slice(&largo.to_le_bytes());
        salida.extend_from_slice(&largo_nombre);
        salida.extend_from_slice(&[0, 0]);
        salida.extend_from_slice(nombre);
        salida.extend_from_slice(datos);

        central.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02, 20, 0, 20, 0, 0, 0, 0, 0]);
        central.extend_from_slice(&[0; 8]);
        central.extend_from_slice(&largo.to_le_bytes());
        central.extend_from_slice(&largo.to_le_bytes());
        central.extend_from_slice(&largo_nombre);
        central.extend_from_slice(&[0; 12]);
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(nombre);
    }
    let cuantas = u16::try_from(entradas.len()).expect("cabe").to_le_bytes();
    let offset_central = u32::try_from(salida.len()).expect("cabe");
    let tamano_central = u32::try_from(central.len()).expect("cabe");
    salida.extend_from_slice(&central);
    salida.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0]);
    salida.extend_from_slice(&cuantas);
    salida.extend_from_slice(&cuantas);
    salida.extend_from_slice(&tamano_central.to_le_bytes());
    salida.extend_from_slice(&offset_central.to_le_bytes());
    salida.extend_from_slice(&[0, 0]);
    salida
}

/// Silencio en WAV, mono a 8 kHz y 16 bits: lo justo para que haya un audio que
/// extraer y que un reproductor acepte.
pub fn silencio_wav(segundos: u32) -> Vec<u8> {
    let muestras = 8000 * segundos;
    let datos = muestras * 2;
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + datos).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&8000_u32.to_le_bytes());
    wav.extend_from_slice(&16000_u32.to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&datos.to_le_bytes());
    wav.resize(wav.len() + datos as usize, 0);
    wav
}
