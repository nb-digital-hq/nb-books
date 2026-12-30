/**
 * Cómo se quiere el librero, y cómo se guarda. Aparte de lo demás porque la barra de
 * la biblioteca lo necesita al arrancar, y el mueble no.
 */
export const MADERAS = ['nogal', 'roble', 'cerezo', 'pino', 'ebano', 'blanca'] as const;
export type Madera = (typeof MADERAS)[number];

export const DECORACIONES = ['mixta', 'plantas', 'clasica', 'acogedora', 'ninguna'] as const;
export type Decoracion = (typeof DECORACIONES)[number];

export interface AspectoDelLibrero {
  madera: Madera;
  decoracion: Decoracion;
}

/** Lee `madera:decoracion`; lo que no se reconozca vuelve al de partida. */
export function leerAspecto(guardado: string): AspectoDelLibrero {
  const [m, d] = guardado.split(':');
  return {
    madera: MADERAS.find((x) => x === m) ?? 'nogal',
    decoracion: DECORACIONES.find((x) => x === d) ?? 'mixta'
  };
}

export const escribirAspecto = (a: AspectoDelLibrero) => `${a.madera}:${a.decoracion}`;
