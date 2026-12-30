//! Comparar textos por lo que dicen y no por cómo están escritos.

/// Para comparar dos textos sin que cuenten mayúsculas, tildes ni puntuación.
#[must_use]
pub fn normalizar(texto: &str) -> String {
    sin_tildes(&texto.to_lowercase())
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// El texto en minúscula sin tildes. Lo que no la lleva se queda como está.
#[must_use]
pub fn sin_tildes(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            otro => otro,
        })
        .collect()
}
