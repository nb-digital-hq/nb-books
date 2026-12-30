//! Qué locutores hay, con qué bytes exactos y bajo qué licencia.
//!
//! Son las mismas voces de los locutores de NB Sound: modelos VITS en el formato de
//! Piper, entrenados sobre datos de dominio público, CC0, Unlicense, Apache 2.0 o CC BY
//! con su atribución (`docs/legal/model-reviews.md`). Se descartan las de licencias no
//! comerciales, «todos los derechos reservados» o «compartir igual», aunque suenen mejor.
//!
//! En la interfaz cada una lleva un nombre de pila inventado y su acento («Lucía ·
//! España»), nunca el nombre de quien la grabó.

use super::fonemas::Dialecto;
use crate::ai::catalogo::{Archivo, Origen, ANFITRION};
use crate::ai::instalacion::Instalable;

/// Quien publica las voces.
pub const AUTOR: &str = "rhasspy";
/// El repositorio y la revisión que se revisaron. Nunca `main`.
const REPOSITORIO: &str = "rhasspy/piper-voices";
pub const REVISION: &str = "97f2183611472245675bc257b5849a85ad0e853e";

/// Los nombres de los archivos dentro de la carpeta de cada voz.
pub const MODELO: &str = "voz.onnx";
pub const TABLA: &str = "voz.onnx.json";
pub const DICCIONARIO: &str = "cmudict.dict";

/// El diccionario de pronunciación inglesa (CMU, BSD-2-Clause) no está en ese
/// repositorio: se baja del de su autor, con su revisión fijada.
const URL_DEL_DICCIONARIO: &str = "https://raw.githubusercontent.com/cmusphinx/cmudict/74790861f652b15e4ac49015a90074ad62a27690/cmudict.dict";

/// Si la voz suena de mujer o de hombre, según su ficha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Genero {
    Mujer,
    Hombre,
}

/// Un locutor del catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Locutor {
    /// Identificador estable: es su carpeta y lo que se guarda como voz elegida. Es el
    /// mismo que usa NB Sound.
    pub id: &'static str,
    pub nombre: &'static str,
    pub genero: Genero,
    pub dialecto: Dialecto,
    /// El hablante dentro del modelo, si tiene varios.
    pub hablante: Option<i64>,
    /// La licencia de los datos con los que se entrenó.
    pub licencia: &'static str,
    /// A quién hay que nombrar, o de dónde salen los datos. Vacío si no hace falta.
    pub atribucion: &'static str,
    archivos: &'static [Archivo],
}

impl Locutor {
    /// Etiqueta BCP-47 de lo que sabe decir.
    #[must_use]
    pub const fn idioma(&self) -> &'static str {
        match self.dialecto {
            Dialecto::EsEspana => "es-ES",
            Dialecto::EsAmerica => "es-MX",
            Dialecto::EnEeuu | Dialecto::EnGenerico => "en-US",
            Dialecto::EnReinoUnido => "en-GB",
            Dialecto::PtBrasil => "pt-BR",
            Dialecto::PtPortugal => "pt-PT",
        }
    }
}

impl Instalable for Locutor {
    fn id(&self) -> &'static str {
        self.id
    }
    fn archivos(&self) -> &'static [Archivo] {
        self.archivos
    }
    fn direccion(&self, archivo: &Archivo) -> String {
        match archivo.origen {
            Some(o) => format!(
                "https://{ANFITRION}/{}/resolve/{}/{}",
                o.repositorio, o.revision, o.ruta
            ),
            None => URL_DEL_DICCIONARIO.to_owned(),
        }
    }
}

/// Un locutor, por su identificador.
#[must_use]
pub fn locutor(id: &str) -> Option<&'static Locutor> {
    LOCUTORES.iter().find(|l| l.id == id)
}

const fn de_piper(ruta: &'static str) -> Option<Origen> {
    Some(Origen {
        repositorio: REPOSITORIO,
        revision: REVISION,
        ruta,
    })
}

const CMUDICT: Archivo = Archivo {
    nombre: DICCIONARIO,
    bytes: 3_618_488,
    sha256: "81917843c7f44ce2b094ac63873c2c7a4cf802040792c455ba3ca406891c3d22",
    origen: None,
};

macro_rules! archivos {
    ($ruta:literal, $bytes:literal, $huella:literal, $bytes_tabla:literal, $huella_tabla:literal $(, $mas:expr)?) => {
        &[
            Archivo {
                nombre: MODELO,
                bytes: $bytes,
                sha256: $huella,
                origen: de_piper(concat!($ruta, ".onnx")),
            },
            Archivo {
                nombre: TABLA,
                bytes: $bytes_tabla,
                sha256: $huella_tabla,
                origen: de_piper(concat!($ruta, ".onnx.json")),
            },
            $($mas,)?
        ]
    };
}

/// Los locutores que se ofrecen, por idioma.
pub const LOCUTORES: &[Locutor] = &[
    Locutor {
        id: "voz-es-es-1",
        nombre: "Martín",
        genero: Genero::Hombre,
        dialecto: Dialecto::EsEspana,
        hablante: None,
        licencia: "CC0-1.0",
        atribucion: "",
        archivos: archivos!(
            "es/es_ES/davefx/medium/es_ES-davefx-medium",
            63_221_984,
            "d2c9224e122321aac3c33343957fff4d0f465226cb74c66b0f520ca3f8c0dd07",
            6_175,
            "7d82d069eccca0f87963bd23c33166fe1ef6d24a6b231543931bfe692397f256"
        ),
    },
    Locutor {
        id: "voz-es-es-2",
        nombre: "Andrés",
        genero: Genero::Hombre,
        dialecto: Dialecto::EsEspana,
        hablante: None,
        licencia: "Dominio público",
        atribucion: "",
        archivos: archivos!(
            "es/es_ES/carlfm/medium/es_ES-carlfm-medium",
            63_221_984,
            "3daa45b7a637b68b2e36b4b195febd35ae5abc44388331a0af9bc4c377bb9c66",
            6_246,
            "34db96ea78ea8e9fa087e399bb5900a716bfaa43c7ec084fe6bf85368ea7bcbc"
        ),
    },
    Locutor {
        id: "voz-es-es-3",
        nombre: "Lucía",
        genero: Genero::Mujer,
        dialecto: Dialecto::EsEspana,
        hablante: Some(1),
        licencia: "CC BY 3.0",
        atribucion: "Corpus Sharvard, Universidad de Edimburgo",
        archivos: archivos!(
            "es/es_ES/sharvard/medium/es_ES-sharvard-medium",
            76_753_841,
            "234dc4cf0fdb53ccb76b9b2c4d7ef1330364762674c1b78c1b62d8608c528a54",
            6_160,
            "c3d92a576c2fb5ac5120c9feeb6dd09e6577a564e20c75b91981ee1ceb441a90"
        ),
    },
    Locutor {
        id: "voz-es-mx-1",
        nombre: "Diego",
        genero: Genero::Hombre,
        dialecto: Dialecto::EsAmerica,
        hablante: None,
        licencia: "Unlicense",
        atribucion: "",
        archivos: archivos!(
            "es/es_MX/ald/medium/es_MX-ald-medium",
            63_221_984,
            "6ca4b9bc22b3fa19792c212822186fa0f34cb73c1bdced6be83e4038aa946e10",
            6_173,
            "94bd0137c7736b2b13ec5c04943e4a0a121b2793ad4bf20c64d625365839edc9"
        ),
    },
    Locutor {
        id: "voz-es-mx-2",
        nombre: "Valeria",
        genero: Genero::Mujer,
        dialecto: Dialecto::EsAmerica,
        hablante: None,
        licencia: "Apache-2.0",
        atribucion: "Voz «claude» del proyecto Piper-TTS-Spanish",
        archivos: archivos!(
            "es/es_MX/claude/high/es_MX-claude-high",
            63_122_309,
            "3ef40a71ea63852cd8ab7e6fa7d2ecdcfa67a0b47c9c48e3f10e02ee02083ea0",
            4_963,
            "1afc81f703c0e4cb3b4d7c0dca096b8b54a98806807f0170cf5eb5557723c12d"
        ),
    },
    Locutor {
        id: "voz-en-us-1",
        nombre: "Emma",
        genero: Genero::Mujer,
        dialecto: Dialecto::EnGenerico,
        hablante: None,
        licencia: "Dominio público",
        atribucion: "LibriVox",
        archivos: archivos!(
            "en/en_US/kristin/medium/en_US-kristin-medium",
            63_531_379,
            "5849957f929cbf720c258f8458692d6103fff2f0e3d3b19c8259474bb06a18d4",
            4_968,
            "5681426d4aead22195de70531eeeeddb46493cfaffc5764b2ea3db73428b651c",
            CMUDICT
        ),
    },
    Locutor {
        id: "voz-en-us-2",
        nombre: "Henry",
        genero: Genero::Hombre,
        dialecto: Dialecto::EnGenerico,
        hablante: None,
        licencia: "Dominio público",
        atribucion: "LibriVox",
        archivos: archivos!(
            "en/en_US/norman/medium/en_US-norman-medium",
            63_531_379,
            "b9739443232a80a59c7d18810dd856899bf16a7964725f5ab81ea49b1351cb71",
            4_968,
            "6c2db7f558a4a8deb9fe822583c1c5105f6c4e834dd0f9de8ad17a888ee9fe1d",
            CMUDICT
        ),
    },
    Locutor {
        id: "voz-en-us-3",
        nombre: "Grace",
        genero: Genero::Mujer,
        dialecto: Dialecto::EnGenerico,
        hablante: None,
        licencia: "Dominio público",
        atribucion: "LJ Speech",
        archivos: archivos!(
            "en/en_US/ljspeech/medium/en_US-ljspeech-medium",
            63_531_379,
            "6f52a751e2349abe7a76735eb09dc1875298c77ea2342ffd2fef79ff81b87f22",
            4_972,
            "141d612cc0a95ed7efc1ca936b845c2364967f2e9217c5dbfcf69fc4d6c65860",
            CMUDICT
        ),
    },
    Locutor {
        id: "voz-en-us-4",
        nombre: "Jack",
        genero: Genero::Hombre,
        dialecto: Dialecto::EnEeuu,
        hablante: None,
        licencia: "CC0-1.0",
        atribucion: "",
        archivos: archivos!(
            "en/en_US/joe/medium/en_US-joe-medium",
            63_221_984,
            "abf4b998e34045cbd00eaf050de2de620f81ded6eb8b85a24b022a1c2b3f08d2",
            6_284,
            "9b91a652090ffa8a49e36569afa9acc8ead2b3a22a950e8e6ca11914f3e85d56",
            CMUDICT
        ),
    },
    Locutor {
        id: "voz-en-us-5",
        nombre: "Samuel",
        genero: Genero::Hombre,
        dialecto: Dialecto::EnGenerico,
        hablante: None,
        licencia: "Dominio público",
        atribucion: "LibriVox",
        archivos: archivos!(
            "en/en_US/john/medium/en_US-john-medium",
            63_531_379,
            "789c6c875726e627ddee93d51d8727859abe9c091c3d141591f4b83c2072e988",
            4_965,
            "af60f177b6b550f3d7a302720c0fb89e7f94a82b5dca464775ef63b1c69ba09a",
            CMUDICT
        ),
    },
    Locutor {
        id: "voz-en-gb-1",
        nombre: "Olivia",
        genero: Genero::Mujer,
        dialecto: Dialecto::EnReinoUnido,
        hablante: None,
        licencia: "CC BY 4.0",
        atribucion: "Hi-Fi Multi-Speaker English TTS Dataset",
        archivos: archivos!(
            "en/en_GB/cori/medium/en_GB-cori-medium",
            63_221_984,
            "2e0a55e140de672aa19b182602b407607bd2e6c35fc6020c0b1516053c02e995",
            6_354,
            "7204f5ead17759278419129290e51ebb414f09f7ac6cd0e567532592956bbbac",
            CMUDICT
        ),
    },
    Locutor {
        id: "voz-en-gb-2",
        nombre: "Isla",
        genero: Genero::Mujer,
        dialecto: Dialecto::EnReinoUnido,
        hablante: None,
        licencia: "CC BY 4.0",
        atribucion: "Corpus Alba, Universidad de Edimburgo; Hi-Fi TTS",
        archivos: archivos!(
            "en/en_GB/alba/medium/en_GB-alba-medium",
            63_221_984,
            "1f9da809b6da1ef4190bb5dd6cce4f4af803274539e9cf9e0693085150bac3d7",
            6_295,
            "ed4b1f015a8aae5eb26d4bdeed7b712c660f5698a0dd954aa6df9c8be60b900b",
            CMUDICT
        ),
    },
    Locutor {
        id: "voz-en-gb-3",
        nombre: "Oliver",
        genero: Genero::Hombre,
        dialecto: Dialecto::EnReinoUnido,
        hablante: Some(9),
        licencia: "CC BY 4.0",
        atribucion: "CSTR VCTK Corpus, Universidad de Edimburgo; Hi-Fi TTS",
        archivos: archivos!(
            "en/en_GB/vctk/medium/en_GB-vctk-medium",
            76_972_979,
            "fc3d92d266b1a6c03af2a38215e0eee430ca7fb360f641d7c3dcb17c7670c0f3",
            8_061,
            "8cc5a7678bf893c35cb6fde5d0812fb7e2b63e1eef54db250afd525277471f2d",
            CMUDICT
        ),
    },
    Locutor {
        id: "voz-pt-br-1",
        nombre: "Rafael",
        genero: Genero::Hombre,
        dialecto: Dialecto::PtBrasil,
        hablante: None,
        licencia: "CC0-1.0",
        atribucion: "",
        archivos: archivos!(
            "pt/pt_BR/cadu/medium/pt_BR-cadu-medium",
            63_221_984,
            "d5a662e3f606d5a49dd29ba9ce90c304ae45dd9543f8b0c773bcb0de282499de",
            6_256,
            "28c27ae86debf5e304176c5be533bbb3a483e456f42272eeb7dbfede48dae741"
        ),
    },
    Locutor {
        id: "voz-pt-br-2",
        nombre: "Thiago",
        genero: Genero::Hombre,
        dialecto: Dialecto::PtBrasil,
        hablante: None,
        licencia: "CC0-1.0",
        atribucion: "",
        archivos: archivos!(
            "pt/pt_BR/jeff/medium/pt_BR-jeff-medium",
            63_221_984,
            "82ddcdb01a0342f078bd89ce2815eda27185818d15e15f06fb9a72ac3bce94e1",
            6_256,
            "8dc6e33760a02bc217ae83f8a8ede973c08b0e46c240f48f7f9fb9f0dbe45e0b"
        ),
    },
    Locutor {
        id: "voz-pt-br-3",
        nombre: "Bruno",
        genero: Genero::Hombre,
        dialecto: Dialecto::PtBrasil,
        hablante: None,
        licencia: "CC0-1.0",
        atribucion: "Hi-Fi TTS (CC BY 4.0)",
        archivos: archivos!(
            "pt/pt_BR/faber/medium/pt_BR-faber-medium",
            63_221_984,
            "75e913eb463db0b6ac7ddf68d3e4c9ac19ace36dc3b710a81039b448352b8ffc",
            6_257,
            "6b6801319e5a70aa4d75c63343515f55d1cd671ecd1ac511586bc16216812261"
        ),
    },
    Locutor {
        id: "voz-pt-pt-1",
        nombre: "Duarte",
        genero: Genero::Hombre,
        dialecto: Dialecto::PtPortugal,
        hablante: None,
        licencia: "CC0-1.0",
        atribucion: "",
        archivos: archivos!(
            "pt/pt_PT/tug%C3%A3o/medium/pt_PT-tug%C3%A3o-medium",
            63_221_984,
            "f90d87efaa88ba0d24018f7e74a0ea3feeddeb407bf46332322a3824e9451219",
            6_280,
            "511b014b3baeeb7dabc0c96b35ebdc1a039e9436f6912ec94cd85e6a7a6a533e"
        ),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_locutor_tiene_identificador_y_nombre_propios() {
        for campo in [
            LOCUTORES.iter().map(|l| l.id).collect::<Vec<_>>(),
            LOCUTORES.iter().map(|l| l.nombre).collect(),
        ] {
            let mut unicos = campo.clone();
            unicos.sort_unstable();
            unicos.dedup();
            assert_eq!(unicos.len(), LOCUTORES.len());
        }
        assert!(locutor("voz-es-es-1").is_some());
        assert!(locutor("ef_dora").is_none());
    }

    #[test]
    fn hay_locutores_en_los_tres_idiomas_de_la_interfaz() {
        for idioma in ["es-", "en-", "pt-"] {
            assert!(
                LOCUTORES
                    .iter()
                    .filter(|l| l.idioma().starts_with(idioma))
                    .count()
                    >= 4
            );
        }
    }

    #[test]
    fn toda_descarga_apunta_a_una_revision_fija_y_con_su_huella() {
        for l in LOCUTORES {
            for archivo in l.archivos() {
                let url = l.direccion(archivo);
                assert!(url.starts_with("https://"));
                assert!(
                    !url.contains("/main/") && !url.contains("/master/"),
                    "{url}"
                );
                assert_eq!(archivo.sha256.len(), 64);
                assert!(archivo.bytes > 0);
            }
            let ingles = l.idioma().starts_with("en");
            assert_eq!(l.archivos().iter().any(|a| a.nombre == DICCIONARIO), ingles);
        }
    }
}
