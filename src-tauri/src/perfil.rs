//! Foto de identidad local: imagen normalizada, acotada y sin metadatos del archivo original.

use std::io::{Cursor, Read};
use std::path::Path;

use crate::error::{NbError, NbResult};
use crate::paths::{write_atomic, AppPaths};
use crate::security::resolve_within;

const MAXIMO_ORIGEN: u64 = 8 * 1024 * 1024;
const MAXIMO_FOTO: usize = 64 * 1024;
const LADO: u32 = 256;

fn normalizar(bytes: &[u8]) -> NbResult<Vec<u8>> {
    if bytes.len() as u64 > MAXIMO_ORIGEN {
        return Err(NbError::DocumentCorrupted);
    }
    let mut lector = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| NbError::FormatUnsupported)?;
    if !matches!(
        lector.format(),
        Some(image::ImageFormat::Jpeg | image::ImageFormat::Png)
    ) {
        return Err(NbError::FormatUnsupported);
    }
    let mut limites = image::Limits::default();
    limites.max_image_width = Some(4096);
    limites.max_image_height = Some(4096);
    limites.max_alloc = Some(64 * 1024 * 1024);
    lector.limits(limites);
    let imagen = lector.decode().map_err(|_| NbError::DocumentCorrupted)?;
    let reducida = imagen
        .resize_to_fill(LADO, LADO, image::imageops::FilterType::Triangle)
        .to_rgb8();
    let mut salida = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut salida, 85)
        .encode_image(&reducida)
        .map_err(|_| NbError::DocumentCorrupted)?;
    if salida.len() > MAXIMO_FOTO {
        return Err(NbError::DocumentCorrupted);
    }
    Ok(salida)
}

/// Lee exclusivamente la foto guardada por Books, con una cota independiente de la biblioteca.
pub fn foto(paths: &AppPaths) -> NbResult<Option<Vec<u8>>> {
    let archivo = paths.data.join("perfil/foto.jpg");
    if !archivo.exists() {
        return Ok(None);
    }
    let archivo = resolve_within(&paths.data, &archivo)?;
    if !std::fs::metadata(&archivo)
        .map_err(|_| NbError::StorageFailure)?
        .is_file()
    {
        return Err(NbError::PathNotAllowed);
    }
    let mut bytes = Vec::new();
    std::fs::File::open(archivo)
        .map_err(|_| NbError::StorageFailure)?
        .take(MAXIMO_FOTO as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| NbError::StorageFailure)?;
    if bytes.len() > MAXIMO_FOTO {
        return Err(NbError::DocumentCorrupted);
    }
    Ok(Some(bytes))
}

/// Guarda una foto elegida en el diálogo nativo; nunca modifica el archivo de origen.
pub fn guardar(paths: &AppPaths, path: &Path) -> NbResult<()> {
    if !path.is_absolute() {
        return Err(NbError::PathNotAllowed);
    }
    let origen = resolve_within(path.parent().ok_or(NbError::PathNotAllowed)?, path)?;
    if !std::fs::metadata(&origen)
        .map_err(|_| NbError::FileNotFound)?
        .is_file()
    {
        return Err(NbError::PathNotAllowed);
    }
    let archivo = std::fs::File::open(origen).map_err(|_| NbError::FileNotFound)?;
    let mut bytes = Vec::new();
    archivo
        .take(MAXIMO_ORIGEN + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| NbError::StorageFailure)?;
    let foto = normalizar(&bytes)?;
    let carpeta = paths.data.join("perfil");
    std::fs::create_dir_all(&carpeta).map_err(|_| NbError::StorageFailure)?;
    let carpeta = resolve_within(&paths.data, &carpeta)?;
    write_atomic(&carpeta.join("foto.jpg"), |temporal| {
        std::fs::write(temporal, &foto).map_err(|_| NbError::StorageFailure)
    })
}

/// Quita solo la copia de identidad administrada por Books.
pub fn quitar(paths: &AppPaths) -> NbResult<()> {
    let carpeta = paths.data.join("perfil");
    if !carpeta.exists() {
        return Ok(());
    }
    let carpeta = resolve_within(&paths.data, &carpeta)?;
    match std::fs::remove_file(carpeta.join("foto.jpg")) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(NbError::StorageFailure),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn la_foto_se_reduce_y_se_guarda_sin_el_formato_original() {
        let imagen = image::RgbImage::from_pixel(900, 600, image::Rgb([40, 90, 130]));
        let mut origen = Cursor::new(Vec::new());
        imagen
            .write_to(&mut origen, image::ImageFormat::Png)
            .expect("PNG sintético");
        let foto = normalizar(origen.get_ref()).expect("foto válida");
        assert_eq!(
            image::guess_format(&foto).expect("formato"),
            image::ImageFormat::Jpeg
        );
        let imagen = image::load_from_memory(&foto).expect("imagen");
        assert_eq!((imagen.width(), imagen.height()), (LADO, LADO));
        assert!(foto.len() <= MAXIMO_FOTO);
    }
    #[test]
    fn la_foto_persiste_y_quitarla_conserva_el_original() {
        let temporal = crate::paths::temporal_de_pruebas().join("perfil-foto");
        std::fs::create_dir_all(&temporal).expect("directorio temporal");
        let paths = AppPaths {
            data: temporal.join("data"),
            config: temporal.join("config"),
            cache: temporal.join("cache"),
            logs: temporal.join("logs"),
        };
        let origen = temporal.join("original.png");
        image::RgbImage::from_pixel(20, 30, image::Rgb([40, 90, 130]))
            .save(&origen)
            .expect("PNG sintético");
        let original = std::fs::read(&origen).expect("leer original");
        assert!(foto(&paths).expect("perfil sin foto").is_none());
        guardar(&paths, &origen).expect("guardar la copia");
        assert!(foto(&paths).expect("leer la copia").is_some());
        quitar(&paths).expect("quitar la copia");
        quitar(&paths).expect("quitar una copia ausente");
        assert!(foto(&paths).expect("perfil sin foto").is_none());
        assert_eq!(
            std::fs::read(origen).expect("original conservado"),
            original
        );
    }

    #[test]
    fn texto_svg_y_archivos_excesivos_no_se_aceptan_como_foto() {
        assert!(normalizar(b"<svg></svg>").is_err());
        assert!(normalizar(b"texto").is_err());
        assert!(normalizar(&vec![0; MAXIMO_ORIGEN as usize + 1]).is_err());
    }
}
