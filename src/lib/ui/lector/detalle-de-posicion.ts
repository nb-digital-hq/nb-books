/**
 * La línea de la barra inferior de lectura: «Página 3 de 120 · 2 h» o
 * «Sección 4 de 30 · 25 min».
 *
 * Se dice «Sección» porque se cuentan las entradas del índice, también la portada o
 * el prólogo: el «Chapter XII» de un libro puede ser la 15.
 *
 * El lector entrega cifras y no la frase hecha. La barra la compone con los
 * textos del idioma de ahora, así que cambiar de idioma con un libro abierto la
 * traduce al momento aunque el lector esté oculto detrás de otra vista.
 */

import type { Queda } from './ritmo';

export interface DatosDePosicion {
  pagina: number | null;
  paginasTotales: number | null;
  capituloNumero: number | null;
  capitulosTotales: number | null;
  queda: Queda | null;
}

export interface EtiquetasDePosicion {
  pagina: string;
  seccion: string;
  de: string;
}

export function detalleDePosicion(
  datos: DatosDePosicion,
  t: EtiquetasDePosicion,
  // La frase de lo que queda la pone el lector, que se carga a demanda: así sus
  // textos no entran en el arranque.
  ritmo: (queda: Queda | null) => string | null
): string | null {
  const partes: string[] = [];
  if (datos.pagina !== null) {
    partes.push(
      datos.paginasTotales !== null
        ? `${t.pagina} ${datos.pagina} ${t.de} ${datos.paginasTotales}`
        : `${t.pagina} ${datos.pagina}`
    );
  } else if (datos.capituloNumero !== null && datos.capitulosTotales !== null) {
    partes.push(`${t.seccion} ${datos.capituloNumero} ${t.de} ${datos.capitulosTotales}`);
  }
  const resto = ritmo(datos.queda);
  if (resto) partes.push(resto);
  return partes.length > 0 ? partes.join(' · ') : null;
}
