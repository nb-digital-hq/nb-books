/**
 * Qué hace quien narra en cada momento: mover la boca con lo que dice, respirar,
 * parpadear, acomodarse, pasar la página y, si la pausa es larga, beber agua.
 *
 * Es una función del tiempo y de lo que suena, sin dibujo ni azar de verdad: la
 * misma historia sale siempre igual, y así se puede probar.
 */
import { type Pose, QUIETO } from './muneco';
import { ruido } from './pixel';

export interface Momento {
  /** Segundos desde que se abrió. */
  t: number;
  /** Lo que se está diciendo, o vacío. */
  frase: string;
  /** Segundos desde que empezó esta frase. */
  enFrase: number;
  /** Lo que se calcula que dura la frase, en segundos. */
  dura: number;
  sonando: boolean;
  /** Segundos desde que se calló. */
  callado: number;
  /** Cuántas frases lleva: cada tantas pasa la página. */
  cuenta: number;
}

export type Vaso = 'mesa' | 'mano';

export interface Gesto {
  pose: Pose;
  vaso: Vaso;
  /** De 0 a 1 mientras la página pasa; `null`, quieta. */
  hoja: number | null;
  /** El libro, bajado al regazo. */
  baja: number;
  /** Se ha dormido esperando. */
  dormido: boolean;
}

type Punto = readonly [number, number];
const suave = (k: number) => k * k * (3 - 2 * k);
const entre = (a: number, b: number, k: number) => a + (b - a) * k;
const tramo = (t: number, desde: number, hasta: number) =>
  suave(Math.min(1, Math.max(0, (t - desde) / (hasta - desde))));
const hacia = (a: Punto, b: Punto, k: number): Punto => [
  entre(a[0], b[0], k),
  entre(a[1], b[1], k)
];

/** Letras que se dicen por segundo a velocidad normal. */
export const LETRAS_POR_SEGUNDO = 14.5;

/** Lo que tardará en decirse una frase. */
export const duracionDe = (frase: string, velocidad: number): number =>
  Math.max(0.6, frase.length / (LETRAS_POR_SEGUNDO * Math.max(0.25, velocidad)));

const ABRE: Record<string, number> = { a: 3, o: 3, e: 2, i: 1, u: 1 };

/** Cuánto abre la boca para decir lo que va por esa letra. */
export function bocaDe(frase: string, avance: number): number {
  if (avance < 0 || avance >= 1) return 0;
  const i = Math.floor(avance * frase.length);
  const letra = (frase[i] ?? ' ').normalize('NFD').charAt(0).toLowerCase();
  if (/[mbp.,;:!?…\s—–"«»()-]/.test(letra)) return 0;
  return ABRE[letra] ?? 1;
}

/** Dónde van las manos al sostener el libro, y dónde está el vaso. */
const EN_LIBRO: readonly [Punto, Punto] = [
  [-13, 14],
  [12, 14]
];
const EN_VASO: Punto = [24, 8];
const EN_BOCA: Punto = [6, -1];
/** Lo que se inclina para alcanzar la mesa. */
const ALCANZA = 3;

/** Parpadeos: uno cada tres o cuatro segundos, a veces doble. */
function parpadea(t: number): boolean {
  const n = Math.floor(t / 3.6);
  const en = t - n * 3.6 - ruido(n, 3) * 2.2;
  return (en > 0 && en < 0.14) || (ruido(n, 5) > 0.75 && en > 0.3 && en < 0.42);
}

/** Se acomoda cada tanto: cambia el lado en que se apoya, despacio. */
function apoyo(t: number): number {
  const n = Math.floor(t / 17);
  const [antes, ahora] = [ruido(n, 11) * 4 - 2, ruido(n + 1, 11) * 4 - 2];
  return entre(antes, ahora, tramo(t - n * 17, 0, 1.4));
}

/** Los tiempos de una pausa: mira, bebe y, al rato, se duerme. */
const BEBE_A = 2.6;
const BEBE_HASTA = BEBE_A + 5.2;
const DUERME_A = 40;
/** Desde aquí ya no cambia nada y se puede dejar de dibujar. */
export const QUIETO_A = DUERME_A + 6;

export function gestoDe(m: Momento, calma = false): Gesto {
  if (calma) {
    return {
      pose: { ...QUIETO, manos: EN_LIBRO, delante: [true, true], lee: m.sonando },
      vaso: 'mesa',
      hoja: null,
      baja: 0,
      dormido: false
    };
  }
  const respira = Math.sin(m.t * (m.sonando ? 1.9 : 1.4));
  const base = {
    ...QUIETO,
    hunde: respira > 0.35 ? -1 : 0,
    ladea: apoyo(m.t),
    cierra: parpadea(m.t)
  };
  return m.sonando ? leyendo(m, base) : esperando(m, base);
}

function leyendo(m: Momento, base: Pose): Gesto {
  const avance = m.enFrase / m.dura;
  // Al cerrar una frase levanta la vista un momento, como quien lee para alguien.
  const mira = ruido(m.cuenta, 21) > 0.55 && avance > 0.72 && avance < 1.25;
  const lado = Math.sin(m.enFrase * 1.1 + m.cuenta) * 1.2;
  const exclama = /[!?]/.test(m.frase.slice(-2)) && avance > 0.5 && avance < 1;
  // Pasa la página cada nueve frases.
  const pasa = m.cuenta > 0 && m.cuenta % 9 === 0 && m.enFrase < 0.9 ? m.enFrase / 0.9 : null;
  const derecha: Punto =
    pasa === null ? EN_LIBRO[1] : [entre(12, -8, suave(pasa)), 14 - Math.sin(pasa * Math.PI) * 5];
  return {
    pose: {
      ...base,
      cabeza: [lado * 0.6, (mira ? 0 : 1) - (exclama ? 1 : 0)],
      gira: mira ? 0 : lado,
      boca: bocaDe(m.frase, avance),
      lee: !mira,
      manos: [EN_LIBRO[0], derecha],
      delante: [true, true]
    },
    vaso: 'mesa',
    hoja: pasa,
    baja: 0,
    dormido: false
  };
}

function esperando(m: Momento, base: Pose): Gesto {
  const c = m.callado;
  const baja = tramo(c, 0.8, 1.8);
  const manos: [Punto, Punto] = [
    [EN_LIBRO[0][0], EN_LIBRO[0][1] + baja * 3],
    [EN_LIBRO[1][0], EN_LIBRO[1][1] + baja * 3]
  ];
  const quieta = { hoja: null, baja, dormido: false } as const;
  if (c > BEBE_A && c < BEBE_HASTA) {
    const e = c - BEBE_A;
    let mano = hacia(manos[1], EN_VASO, tramo(e, 0, 0.7));
    if (e > 0.8) mano = hacia(EN_VASO, EN_BOCA, tramo(e, 0.8, 1.7));
    if (e > 3.4) mano = hacia(EN_BOCA, EN_VASO, tramo(e, 3.4, 4.3));
    if (e > 4.4) mano = hacia(EN_VASO, manos[1], tramo(e, 4.4, 5.1));
    const bebe = e > 1.7 && e < 3.4;
    return {
      pose: {
        ...base,
        cierra: bebe || base.cierra,
        cabeza: [0, bebe ? -1 : 0],
        gira: e < 0.8 || e > 4.3 ? 2 : 0,
        ladea: entre(base.ladea, ALCANZA, tramo(e, 0, 0.6) * (1 - tramo(e, 4.5, 5.2))),
        manos: [manos[0], mano],
        delante: [true, true]
      },
      vaso: e > 0.75 && e < 4.35 ? 'mano' : 'mesa',
      ...quieta
    };
  }
  const dormido = c > DUERME_A;
  return {
    pose: {
      ...base,
      // Mira alrededor mientras espera.
      gira: dormido ? 0 : Math.round(Math.sin(c * 0.45) * 2),
      cabeza: [0, dormido ? Math.round(tramo(c, DUERME_A, DUERME_A + 2) * 3) : 0],
      cierra: dormido || base.cierra,
      hunde: c > QUIETO_A ? 0 : base.hunde,
      ladea: dormido ? 0 : base.ladea,
      manos,
      delante: [true, true]
    },
    vaso: 'mesa',
    ...quieta,
    dormido
  };
}
