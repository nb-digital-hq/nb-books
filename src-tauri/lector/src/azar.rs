//! Un azar que se puede repetir: la misma semilla da lo mismo en los dos dispositivos.

/// Un generador pequeño y reproducible. No hace falta más: lo que se elige al
/// azar son obras y preguntas, no una clave.
pub struct Azar(u64);

impl Azar {
    #[must_use]
    pub const fn nuevo(semilla: u64) -> Self {
        Self(semilla)
    }

    pub fn siguiente(&mut self) -> u64 {
        // splitmix64: cada semilla da una secuencia distinta y bien repartida.
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Un punto de partida en el espacio de identificadores, que son hexadecimales
    /// aleatorios de 32 caracteres. Leer desde ahí en orden **es** una muestra al
    /// azar, y cuesta una búsqueda en un índice en lugar de ordenar la biblioteca
    /// entera por `random()`, que es lo que habría hecho falta sin esto.
    pub fn inicio(&mut self) -> String {
        format!("{:016x}{:016x}", self.siguiente(), self.siguiente())
    }

    pub fn baraja<T>(&mut self, lista: &mut [T]) {
        for i in (1..lista.len()).rev() {
            let j = usize::try_from(self.siguiente() % (i as u64 + 1)).unwrap_or(0);
            lista.swap(i, j);
        }
    }
}
