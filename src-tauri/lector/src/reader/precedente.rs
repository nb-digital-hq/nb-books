//! Lo que va justo antes de una cita, para saber cuál de sus apariciones es.
//!
//! Se compara sin espacios ni caracteres invisibles: la página que se ve pega los
//! párrafos y el texto del documento los separa.

/// Cuánto se compara, como mucho. Con esto dos sitios distintos no se confunden.
const SIGNIFICATIVOS: usize = 48;

/// El final de lo que precede a una selección, del último carácter al primero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Precedente(Vec<char>);

impl Precedente {
    #[must_use]
    pub fn de(antes: &str) -> Self {
        Self(hacia_atras(antes).take(SIGNIFICATIVOS).collect())
    }

    /// Cuántos caracteres seguidos coinciden justo antes de una aparición.
    #[must_use]
    pub fn coincide(&self, previo: &str) -> usize {
        hacia_atras(previo)
            .zip(&self.0)
            .take_while(|(a, b)| a == *b)
            .count()
    }

    /// Si con esa coincidencia ya no hace falta mirar más.
    #[must_use]
    pub fn basta(&self, coincidencia: usize) -> bool {
        coincidencia >= self.0.len()
    }
}

fn hacia_atras(texto: &str) -> impl Iterator<Item = char> + '_ {
    texto
        .chars()
        .rev()
        .filter(|c| !c.is_whitespace() && !super::epub::es_invisible(*c))
}

#[cfg(test)]
mod pruebas {
    use super::Precedente;

    #[test]
    fn cuenta_lo_que_coincide_justo_antes_sin_mirar_espacios() {
        let antes = Precedente::de("la cena.\nAquella noche soñó ");
        assert_eq!(antes.coincide("Inés en"), 0);
        let bueno = antes.coincide("en la cena. Aquella noche so\u{ad}ñó ");
        assert!(antes.basta(bueno));
        assert!(!antes.basta(antes.coincide("y soñó ")));
    }

    #[test]
    fn sin_nada_antes_todas_las_apariciones_valen_igual() {
        let antes = Precedente::de("  ");
        assert_eq!(antes.coincide("lo que sea"), 0);
        assert!(antes.basta(0));
    }
}
