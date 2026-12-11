/**
 * Catálogo maestro de 100 temas de la suite NB Digital, ordenado para NB Books.
 *
 * Este módulo se carga a demanda (desde `paleta.ts` y Ajustes) para que los
 * 65 KB del catálogo JSON no entren en el paquete de arranque.
 */

import { GRUPOS_TEMAS, type GrupoDeTema } from './ordenTemas';
import catalogo from './temas_suite.json';

export { GRUPOS_TEMAS, type GrupoDeTema };

export interface ColoresDeTema {
  readonly fondo: string;
  readonly fondoElevado: string;
  readonly superficie: string;
  readonly superficieAlt: string;
  readonly borde: string;
  readonly texto: string;
  readonly textoSec: string;
  readonly textoMuted: string;
  readonly acento: string;
  readonly acentoFuerte: string;
  readonly hover: string;
  readonly seleccion: string;
  readonly exito: string;
  readonly peligro: string;
  readonly advertencia: string;
}

export interface TemaDelCatalogo {
  readonly id: string;
  readonly nombre: string;
  readonly colores: ColoresDeTema;
  readonly grupo: GrupoDeTema;
  readonly modo: 'oscuro' | 'claro';
  readonly papel: boolean;
  readonly semillaMarca: string;
}

export const TEMAS_SUITE: readonly TemaDelCatalogo[] = GRUPOS_TEMAS.flatMap((grupo) =>
  catalogo.temas
    .filter((t) => t.grupo === grupo)
    .map((t) => ({
      ...t,
      grupo,
      modo: t.modo === 'claro' ? ('claro' as const) : ('oscuro' as const),
      colores: {
        ...t.colores,
        hover: t.colores.superficieAlt,
        seleccion: t.colores.superficieAlt
      }
    }))
);

export const TEMA_POR_ID: ReadonlyMap<string, TemaDelCatalogo> = new Map(
  TEMAS_SUITE.map((t) => [t.id, t])
);
