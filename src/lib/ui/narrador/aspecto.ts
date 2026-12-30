/** Cómo quiere cada quien al narrador, y cómo se guarda. */
import { PELOS, PIELES, ROPAS } from './colores';
import {
  ASIENTOS,
  type Asiento,
  COLOCACIONES,
  type Colocacion,
  ELENCO,
  ESQUINAS,
  type Esquina,
  type NombreDelElenco,
  SALAS,
  type Sala,
  TAMANOS,
  type Tamano
} from './elenco';
import type { Look } from './muneco';

/** Lo que se cambia de alguien del elenco. */
export type Retoque = Partial<
  Pick<Look, 'piel' | 'pelo' | 'peinado' | 'gafas' | 'prenda' | 'arriba'>
>;

export interface Escenario {
  visible: boolean;
  colocacion: Colocacion;
  /** En un cuadro: en qué esquina y de qué tamaño. */
  esquina: Esquina;
  tamano: Tamano;
  quien: NombreDelElenco;
  retoque: Retoque;
  sala: Sala;
  asiento: Asiento;
  /** El globo con lo que va leyendo. */
  globo: boolean;
}

export const DE_PARTIDA: Escenario = {
  visible: false,
  colocacion: 'derecha',
  esquina: 'abajo-derecha',
  tamano: 'mediano',
  quien: 'ines',
  retoque: {},
  sala: 'biblioteca',
  asiento: 'sillon',
  globo: true
};

/** Cuántos peinados y prendas hay: `PEINADOS` y `PRENDAS`, sin traerse el dibujo. */
export const CUANTOS_PEINADOS = 24;
export const CUANTAS_PRENDAS = 10;

const deLista = <T>(lista: readonly T[], v: unknown, si: T): T => lista.find((x) => x === v) ?? si;
const enRango = (v: unknown, tope: number): number | undefined =>
  Number.isInteger(v) && (v as number) >= 0 && (v as number) < tope ? (v as number) : undefined;

function leerRetoque(v: unknown): Retoque {
  if (typeof v !== 'object' || v === null) return {};
  const o = v as Record<string, unknown>;
  const r: Retoque = {};
  const [piel, pelo, arriba] = [
    PIELES.find((c) => c === o.piel),
    PELOS.find((c) => c === o.pelo),
    ROPAS.find((c) => c === o.arriba)
  ];
  const [peinado, gafas, prenda] = [
    enRango(o.peinado, CUANTOS_PEINADOS),
    enRango(o.gafas, 3),
    enRango(o.prenda, CUANTAS_PRENDAS)
  ];
  if (piel) r.piel = piel;
  if (pelo) r.pelo = pelo;
  if (arriba) r.arriba = arriba;
  if (peinado !== undefined) r.peinado = peinado;
  if (gafas !== undefined) r.gafas = gafas;
  if (prenda !== undefined) r.prenda = prenda;
  return r;
}

/** Lee lo guardado; cada cosa que no se reconozca vuelve a la de partida. */
export function leerEscenario(guardado: string): Escenario {
  let o: Record<string, unknown> = {};
  try {
    const v: unknown = JSON.parse(guardado || '{}');
    if (typeof v === 'object' && v !== null) o = v as Record<string, unknown>;
  } catch {
    // Un ajuste ilegible no deja a nadie sin leer: vale el de partida.
  }
  const d = DE_PARTIDA;
  return {
    visible: o.visible === true,
    colocacion: deLista(COLOCACIONES, o.colocacion, d.colocacion),
    esquina: deLista(ESQUINAS, o.esquina, d.esquina),
    tamano: deLista(TAMANOS, o.tamano, d.tamano),
    quien: deLista(Object.keys(ELENCO) as NombreDelElenco[], o.quien, d.quien),
    retoque: leerRetoque(o.retoque),
    sala: deLista(SALAS, o.sala, d.sala),
    asiento: deLista(ASIENTOS, o.asiento, d.asiento),
    globo: o.globo !== false
  };
}

export const lookDe = (e: Pick<Escenario, 'quien' | 'retoque'>): Look => ({
  ...ELENCO[e.quien],
  ...e.retoque
});
