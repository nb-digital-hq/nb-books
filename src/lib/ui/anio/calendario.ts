/**
 * El calendario del año: los días colocados por semanas, y lo intenso de cada uno.
 */

/** Una casilla: qué día del año es, y en qué columna y fila cae. */
export interface Casilla {
  /** `AAAA-MM-DD`. */
  fecha: string;
  minutos: number;
  semana: number;
  /** 0 = lunes. */
  dia: number;
  /** De 0 (nada) a 4 (de lo que más). */
  nivel: number;
}

const UN_DIA = 86_400_000;

/** `AAAA-MM-DD` como fecha UTC, para formatearla sin que la zona la mueva un día. */
export function comoFecha(iso: string): Date {
  return new Date(`${iso}T00:00:00Z`);
}

/**
 * Los niveles se reparten por cuartos de los días **leídos**, no del máximo: una
 * tarde de seis horas no puede dejar el resto del año del mismo color apagado.
 */
export function niveles(dias: readonly number[]): (minutos: number) => number {
  const leidos = dias.filter((m) => m > 0).sort((a, b) => a - b);
  const corte = (q: number) => leidos[Math.floor((leidos.length - 1) * q)] ?? 0;
  const [bajo, medio, alto] = [corte(0.25), corte(0.5), corte(0.75)];
  return (m) => (m <= 0 ? 0 : m > alto ? 4 : m > medio ? 3 : m > bajo ? 2 : 1);
}

/** Las casillas de un año, con el lunes arriba. */
export function casillas(anio: number, dias: readonly number[]): Casilla[] {
  const enero = Date.UTC(anio, 0, 1);
  const primero = (new Date(enero).getUTCDay() + 6) % 7;
  const nivel = niveles(dias);
  return dias.map((minutos, i) => ({
    fecha: new Date(enero + i * UN_DIA).toISOString().slice(0, 10),
    minutos,
    semana: Math.floor((primero + i) / 7),
    dia: (primero + i) % 7,
    nivel: nivel(minutos)
  }));
}

/** En qué columna empieza cada mes. */
export function meses(todas: readonly Casilla[]): { mes: number; semana: number }[] {
  return todas.filter((c) => c.fecha.endsWith('-01')).map((c, mes) => ({ mes, semana: c.semana }));
}
