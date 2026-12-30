/**
 * Quien narra, en píxeles: sentado de frente, con su cara, su pelo, su ropa y en la
 * postura que pida el momento. Se dibuja entero cada vez, así que las manos llegan a
 * donde estén el libro o el vaso.
 *
 * Es el personaje del concierto de NB Sound, sentado.
 */
import { MATERIAL } from './colores';
import { peinar } from './peinados';
import {
  BASE,
  BRILLO,
  CONTORNO,
  type Escala,
  escala,
  HONDA,
  LUZ,
  mezclar,
  type Pixeles,
  ruido,
  SOMBRA,
  type Tinta,
  tinta
} from './pixel';

/** Cómo es alguien: lo que no cambia de un fotograma a otro. */
export interface Look {
  mujer: boolean;
  piel: string;
  pelo: string;
  /** Posición en `PEINADOS`. */
  peinado: number;
  /** 0 sin barba; luego corta, cerrada, bigote y perilla. */
  barba: number;
  /** 0 sin gafas, 1 oscuras, 2 de ver. */
  gafas: number;
  /** 0 nada; luego gorra, gorro, sombrero, capucha y banda. */
  tocado: number;
  colorTocado: string;
  /** Posición en `PRENDAS`. */
  prenda: number;
  arriba: string;
  /** Lo que se ve bajo una prenda abierta. */
  dentro: string;
  /** Posición en `BAJOS`. */
  bajo: number;
  abajo: string;
  zapatos: string;
  labios: string | null;
  aretes: boolean;
  cadena: boolean;
  /** De 0,9 a 1,1. */
  altura: number;
}

export const PRENDAS = [
  'camiseta',
  'camisa',
  'chaqueta',
  'sudadera',
  'tirantes',
  'vestido',
  'corta',
  'traje',
  'cuero',
  'brillos'
] as const;
export const BAJOS = ['pantalon', 'ancho', 'falda', 'corto'] as const;

type Punto = readonly [number, number];

export interface Pose {
  /** Cuánto se hunde el cuerpo al flexionar, en píxeles. */
  hunde: number;
  /** Hacia dónde se inclina de cintura para arriba. */
  ladea: number;
  /** La cabeza, además de lo que se mueva el cuerpo. */
  cabeza: Punto;
  /** Hacia dónde mira, de -2 a 2. */
  gira: number;
  /** 0 cerrada, de 1 a 3 cada vez más abierta. */
  boca: number;
  cierra: boolean;
  /** Mira hacia abajo, al libro. */
  lee: boolean;
  /** Dónde van las manos, desde la mitad de los hombros. */
  manos: readonly [Punto, Punto];
  /** Las que pasan por delante de la cara. */
  delante: readonly [boolean, boolean];
}

export const QUIETO: Pose = {
  hunde: 0,
  ladea: 0,
  cabeza: [0, 0],
  gira: 0,
  boca: 0,
  cierra: false,
  lee: false,
  manos: [
    [-11, 17],
    [10, 17]
  ],
  delante: [false, false]
};

/** Lo que mide el dibujo de una persona, con sitio para los brazos y lo que toque. */
export const ANCHO = 96;
export const ALTO = 84;
/** Dónde pisa. */
export const PIE: Punto = [48, 78];

/** Las filas de la cara: cuánto se mete cada lado. */
const CARA_H = [5, 3, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 3, 5];
const CARA_M = [5, 3, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 3, 4, 6, 8];

const F = {
  ojo: tinta(MATERIAL.ojo),
  blanco: tinta(MATERIAL.blancoOjo),
  boca: tinta(MATERIAL.boca),
  diente: tinta(MATERIAL.diente),
  cristal: tinta(MATERIAL.cristal),
  reflejo: tinta(MATERIAL.reflejo),
  oro: escala(MATERIAL.laton),
  negro: escala(MATERIAL.cuero)
};

/** Dónde cae cada parte, según la postura. */
export interface Partes {
  /** La mitad de los hombros. */
  hombros: Punto;
  /** La esquina de arriba a la izquierda de la cara. */
  cara: Punto;
  cadera: number;
}

export function medir(l: Look, q: Pose): Partes {
  const crece = Math.round((l.altura - 1) * 24);
  // Sentado, las caderas no se mueven al respirar: lo hacen los hombros.
  const cadera = PIE[1] - 13;
  const y = cadera - 14 - (crece >> 1) + Math.round(q.hunde);
  const x = PIE[0] + Math.round(q.ladea);
  return {
    hombros: [x, y],
    cara: [x - 10 + Math.round(q.cabeza[0] + q.ladea * 0.4), y - 20 + Math.round(q.cabeza[1])],
    cadera
  };
}

/** Dobla un brazo de dos tramos iguales hasta la mano; el codo, hacia fuera. */
function codo([ax, ay]: Punto, [bx, by]: Punto, largo: number, fuera: number): [Punto, Punto] {
  let [dx, dy] = [bx - ax, by - ay];
  const d = Math.hypot(dx, dy) || 1;
  const cabe = Math.min(d, largo * 2 - 0.2);
  [dx, dy] = [(dx / d) * cabe, (dy / d) * cabe];
  const alza = Math.sqrt(Math.max(0, largo * largo - (cabe * cabe) / 4));
  const lado = Math.sign(-dy * fuera || fuera) * (dy >= 0 ? -1 : 1);
  const [nx, ny] = [(-dy / cabe) * lado, (dx / cabe) * lado];
  const signo = nx * fuera > 0 || (Math.abs(nx) < 0.2 && ny > 0) ? 1 : -1;
  // Muy doblado, como al sujetar un micrófono, el codo cuelga en vez de abrirse.
  const cuelga = Math.max(0, 1 - cabe / (largo * 1.3));
  const [ex, ey] = [
    nx * signo * (1 - cuelga) + fuera * 0.5 * cuelga,
    ny * signo * (1 - cuelga) + 0.9 * cuelga
  ];
  return [
    [ax + dx / 2 + ex * alza, ay + dy / 2 + ey * alza],
    [ax + dx, ay + dy]
  ];
}

/** Una línea gruesa con su borde, que solo se nota donde cruza otra cosa. */
function tramo(p: Pixeles, a: Punto, b: Punto, e: Escala, g: number) {
  const o = Math.floor((g - 1) / 2);
  const n = Math.max(1, Math.ceil(Math.max(Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1]))));
  const cada = (f: (x: number, y: number) => void) => {
    for (let i = 0; i <= n; i++)
      f(
        Math.round(a[0] + ((b[0] - a[0]) * i) / n) - o,
        Math.round(a[1] + ((b[1] - a[1]) * i) / n) - o
      );
  };
  const borde = (x: number, y: number) => {
    if (p.en(x, y)) p.punto(x, y, e[CONTORNO]);
  };
  cada((x, y) => {
    for (let i = 0; i < g; i++) {
      borde(x + i, y - 1);
      borde(x + i, y + g);
      borde(x - 1, y + i);
      borde(x + g, y + i);
    }
  });
  cada((x, y) => p.caja(x, y, g, g, e[SOMBRA]));
  cada((x, y) => p.caja(x, y, g - 1, g - 1, e[BASE]));
  cada((x, y) => p.punto(x, y, e[LUZ]));
}

const CON_MANGA_LARGA = new Set([1, 2, 3, 7, 8, 9]);
const SIN_MANGA = new Set([4, 5, 6]);

/** Hasta dónde baja lo que se lleva en la cabeza, sin nada, gorra, gorro, sombrero, capucha y banda. */
const TAPA_HASTA = [-99, 6, 6, 6, 1, -99] as const;

export class Muneco {
  readonly piel: Escala;
  readonly pelo: Escala;
  readonly arriba: Escala;
  readonly dentro: Escala;
  readonly abajo: Escala;
  readonly zapatos: Escala;
  readonly tocado: Escala;

  constructor(readonly look: Look) {
    this.piel = escala(look.piel);
    this.pelo = escala(look.pelo);
    this.arriba = escala(look.arriba);
    this.dentro = escala(look.dentro);
    this.abajo = escala(look.abajo);
    this.zapatos = escala(look.zapatos);
    this.tocado = escala(look.colorTocado);
  }

  /** Lo dibuja. `entre`: lo que va sobre el cuerpo y bajo las manos, como el libro. */
  frente(p: Pixeles, q: Pose, entre?: (p: Pixeles, d: Partes) => void): Partes {
    const d = medir(this.look, q);
    const l = this.look;
    if (l.tocado !== 4) peinar(p, l.peinado, this.pelo, d.cara, 'detras');
    this.#piernas(p, d);
    this.#torso(p, d);
    entre?.(p, d);
    this.#brazo(p, q, d, 0, false);
    this.#brazo(p, q, d, 1, false);
    this.#cara(p, q, d);
    this.#brazo(p, q, d, 0, true);
    this.#brazo(p, q, d, 1, true);
    return d;
  }

  /**
   * Las piernas de alguien sentado de frente: los muslos vienen hacia quien mira y
   * se ven cortos, con luz arriba, y de la rodilla cae el resto.
   */
  #piernas(p: Pixeles, d: Partes) {
    const l = this.look;
    const corta = l.bajo >= 2 || l.prenda === 5;
    const [px, py] = PIE;
    const ancho = l.bajo === 1 ? 9 : 8;
    for (const s of [0, 1] as const) {
      const x = s ? px + 1 : px - 1 - ancho;
      const tela = this.abajo;
      // La pantorrilla y el zapato, algo hacia dentro.
      const cana = corta ? this.piel : tela;
      const cx = s ? x + 1 : x + 1;
      p.caja(cx, d.cadera + 6, ancho - 2, py - d.cadera - 8, cana[SOMBRA]);
      p.caja(cx + 1, d.cadera + 6, ancho - 4, py - d.cadera - 8, cana[BASE]);
      const z = this.zapatos;
      p.caja(cx - 1, py - 3, ancho, 4, z[BASE]);
      p.caja(cx - 1, py - 3, ancho, 1, z[LUZ]);
      p.caja(cx - 1, py, ancho, 1, z[HONDA]);
      // El muslo y la rodilla.
      p.caja(x, d.cadera, ancho, 7, tela[BASE]);
      p.caja(x, d.cadera, ancho, 2, tela[LUZ]);
      p.caja(x + (s ? ancho - 1 : 0), d.cadera + 1, 1, 6, tela[SOMBRA]);
      p.caja(x + 1, d.cadera + 6, ancho - 2, 1, tela[SOMBRA]);
      p.caja(x + 1, d.cadera + 7, ancho - 2, 1, tela[HONDA]);
    }
    p.caja(px - 1, d.cadera + 1, 2, 6, this.abajo[HONDA]);
    if (corta) this.#falda(p, px, d.cadera, l.prenda === 5);
  }

  #falda(p: Pixeles, x: number, y: number, vestido: boolean) {
    const e = vestido ? this.arriba : this.abajo;
    const largo = 8;
    for (let j = -1; j < largo; j++) {
      const a = 8 + Math.min(2, Math.floor((j + 1) * 0.5));
      for (let i = -a; i < a; i++) {
        const pliegue = (i + 40) % 4;
        p.punto(x + i, y + j, e[pliegue === 0 ? SOMBRA : i < -a + 3 ? LUZ : BASE]);
      }
    }
    p.caja(x - 10, y + largo - 1, 20, 1, e[SOMBRA]);
  }

  /** Cuánto se mete cada fila del torso. */
  #mete(j: number, alto: number): number {
    if (j === 0) return 2;
    if (j === 1) return 1;
    if (!this.look.mujer) return j > alto - 4 ? 1 : 0;
    const u = j / alto;
    return u > 0.4 && u < 0.85 ? 2 : 1;
  }

  #torso(p: Pixeles, d: Partes) {
    const l = this.look;
    const [x, y] = d.hombros;
    const medio = l.mujer ? 7 : 8;
    const alto = d.cadera - y + 1;
    const e = this.arriba;
    for (let j = 0; j < alto; j++) {
      const m = this.#mete(j, alto);
      const [a, b] = [x - medio + m, x + medio - m];
      p.caja(a, y + j, b - a, 1, e[BASE]);
      p.caja(a, y + j, 2, 1, e[LUZ]);
      p.caja(b - 2, y + j, 2, 1, e[SOMBRA]);
    }
    // El cuello y la sombra de la barbilla.
    p.caja(x - 3, y - 2, 6, 4, this.piel[SOMBRA]);
    this.#prenda(p, x, y, alto, medio);
    if (l.cadena) {
      for (const [i, j] of [
        [-3, 1],
        [-2, 3],
        [-1, 4],
        [0, 5],
        [1, 4],
        [2, 3]
      ] as const)
        p.punto(x + i, y + j, F.oro[j % 2 ? BRILLO : LUZ]);
      p.caja(x - 1, y + 5, 2, 2, F.oro[LUZ]);
    }
  }

  #escote(p: Pixeles, x: number, y: number, hondo: number) {
    for (let j = 0; j < hondo; j++)
      p.caja(x - 3 + (j >> 1), y + j, 6 - (j >> 1) * 2, 1, this.piel[BASE]);
  }

  /** Lo que se ve de debajo, con `a` de medio ancho. */
  #abierta(p: Pixeles, x: number, y: number, alto: number, a: number) {
    const [e, dentro] = [this.arriba, this.dentro];
    for (let j = 0; j < alto; j++) {
      p.caja(x - a, y + j, a * 2, 1, dentro[BASE]);
      p.punto(x + a - 1, y + j, dentro[SOMBRA]);
      p.punto(x - a - 1, y + j, e[HONDA]);
      p.punto(x + a, y + j, e[HONDA]);
    }
    p.caja(x - 3, y - 1, 6, 2, this.piel[BASE]);
  }

  /** Un trazo a cada lado del pecho, de `de` a `a`, a esas alturas. */
  #solapas(p: Pixeles, x: number, de: Punto, a: Punto, c: Tinta) {
    p.linea(x - de[0] - 1, de[1], x - a[0] - 1, a[1], c);
    p.linea(x + de[0], de[1], x + a[0], a[1], c);
  }

  #sinMangas(p: Pixeles, x: number, y: number, medio: number) {
    p.caja(x - medio, y, 4, 2, this.piel[BASE]);
    p.caja(x + medio - 4, y, 4, 2, this.piel[BASE]);
    this.#escote(p, x, y, 5);
  }

  #camisa(p: Pixeles, x: number, y: number, alto: number) {
    const e = this.arriba;
    for (let j = 0; j < alto; j++) p.punto(x, y + j, e[SOMBRA]);
    for (let j = 3; j < alto - 1; j += 3) p.punto(x + 1, y + j, e[BRILLO]);
    this.#escote(p, x, y, 3);
    this.#solapas(p, x, [3, y - 1], [1, y + 3], e[BRILLO]);
  }

  #lentejuelas(p: Pixeles, x: number, y: number, alto: number, medio: number) {
    for (let j = 0; j < alto; j++)
      for (let i = -medio + 2; i < medio - 2; i++)
        if (ruido(i, j) > 0.8) p.punto(x + i, y + j, this.arriba[BRILLO]);
    this.#escote(p, x, y, 4);
  }

  #prenda(p: Pixeles, x: number, y: number, alto: number, medio: number) {
    const [e, s] = [this.arriba, this.piel];
    switch (this.look.prenda) {
      case 1:
        return this.#camisa(p, x, y, alto);
      case 2:
        return this.#abierta(p, x, y, alto, 3);
      case 3:
        this.#solapas(p, x, [4, y - 1], [1, y + 3], e[SOMBRA]);
        for (const k of [-3, 2]) p.caja(x + k, y + 3, 1, 4, e[BRILLO]);
        return p.caja(x - 5, y + alto - 6, 10, 1, e[SOMBRA]);
      case 4:
        return this.#sinMangas(p, x, y, medio);
      case 5:
        this.#sinMangas(p, x, y, medio);
        return p.caja(x - medio + 2, y + alto - 4, medio * 2 - 4, 1, e[SOMBRA]);
      case 6:
        this.#sinMangas(p, x, y, medio);
        return p.caja(x - medio + 2, y + 9, medio * 2 - 4, alto - 9, s[BASE]);
      case 7:
        this.#abierta(p, x, y, alto, 2);
        this.#solapas(p, x, [4, y], [2, y + 7], e[LUZ]);
        return p.caja(x - 1, y + 1, 2, 7, F.negro[BASE]);
      case 8:
        this.#abierta(p, x, y, alto, 2);
        this.#solapas(p, x, [5, y], [2, y + 4], e[BRILLO]);
        for (const k of [-6, 4]) p.caja(x + k, y + alto - 5, 2, 1, F.oro[BRILLO]);
        return;
      case 9:
        return this.#lentejuelas(p, x, y, alto, medio);
      default:
        this.#escote(p, x, y, 3);
        p.caja(x - 3, y + 2, 6, 1, e[SOMBRA]);
    }
  }

  #brazo(p: Pixeles, q: Pose, d: Partes, lado: 0 | 1, delante: boolean) {
    if (q.delante[lado] !== delante) return;
    const l = this.look;
    const fuera = lado ? 1 : -1;
    const [x, y] = d.hombros;
    const hombro: Punto = [x + fuera * (l.mujer ? 7 : 8) - (lado ? 1 : 0), y + 2];
    const [mx, my] = q.manos[lado];
    const g = l.mujer ? 3 : 4;
    const [c, mano] = codo(hombro, [x + mx, y + my], 8.6, fuera);
    const manga = SIN_MANGA.has(l.prenda) ? this.piel : this.arriba;
    const antebrazo = CON_MANGA_LARGA.has(l.prenda) ? this.arriba : this.piel;
    tramo(p, hombro, c, manga, g);
    tramo(p, c, mano, antebrazo, l.mujer ? 3 : 3 + (antebrazo === this.arriba ? 1 : 0));
    const [hx, hy] = [Math.round(mano[0]) - 1, Math.round(mano[1]) - 1];
    p.caja(hx, hy, 3, 3, this.piel[BASE]);
    p.punto(hx, hy, this.piel[LUZ]);
    p.caja(hx + 2, hy + 1, 1, 2, this.piel[SOMBRA]);
  }

  #ovalo(p: Pixeles, x: number, y: number) {
    const e = this.piel;
    const mete = this.look.mujer ? CARA_M : CARA_H;
    mete.forEach((m, j) => {
      p.caja(x + m, y + j, 20 - m * 2, 1, e[BASE]);
      p.caja(x + 18 - m, y + j, 2, 1, e[SOMBRA]);
      if (j > 3 && j < 13) p.punto(x + m, y + j, e[LUZ]);
      if (j > 16) p.caja(x + m, y + j, 20 - m * 2, 1, e[SOMBRA]);
    });
    p.caja(x + 5, y + 4, 8, 1, e[LUZ]);
  }

  #cara(p: Pixeles, q: Pose, d: Partes) {
    const l = this.look;
    const [x, y] = d.cara;
    const g = Math.max(-2, Math.min(2, Math.round(q.gira)));
    this.#ovalo(p, x, y);
    this.#orejas(p, x, y + 9, 4, g, this.piel[BASE], this.piel[SOMBRA]);
    this.#barba(p, x + g, y);
    this.#ojos(p, x + g, y, q);
    p.caja(x + 9 + g + Math.sign(g), y + 12, 2, 1, this.piel[SOMBRA]);
    p.punto(x + 9 + g + Math.sign(g), y + 11, this.piel[LUZ]);
    this.#boca(p, x + g, y, q.boca);
    if (l.gafas) this.#gafas(p, x + g, y);
    if (l.aretes) this.#orejas(p, x, y + 13, 2, g, F.oro[LUZ], F.oro[LUZ]);
    peinar(p, l.peinado, this.pelo, d.cara, 'delante', TAPA_HASTA[l.tocado]);
    this.#sombrero(p, x, y, g);
  }

  /** Lo que va a los dos lados de la cara: al girar, lo del otro lado se esconde. */
  #orejas(p: Pixeles, x: number, y: number, alto: number, g: number, izq: Tinta, der: Tinta) {
    if (g > -2) p.caja(x - 1, y, 1, alto, izq);
    if (g < 2) p.caja(x + 20, y, 1, alto, der);
  }

  #ojos(p: Pixeles, x: number, y: number, q: Pose) {
    this.#ojo(p, x + 4, y, 0, q);
    this.#ojo(p, x + 13, y, 1, q);
    if (!this.look.mujer) return;
    const rubor = mezclar(this.piel[BASE], tinta(MATERIAL.rubor), 0.3);
    for (const k of [2, 16]) p.caja(x + k, y + 13, 2, 1, rubor);
  }

  /** El de la izquierda es el 0; el otro, su reflejo. */
  #ojo(p: Pixeles, x: number, y: number, k: 0 | 1, q: Pose) {
    const l = this.look;
    const ceja = this.pelo[l.pelo ? HONDA : SOMBRA];
    p.caja(x - 1 + k, y + 7, 4, 1, ceja);
    if (!l.mujer) p.caja(x + 1 - k, y + 8, 2, 1, mezclar(ceja, this.piel[BASE], 0.55));
    if (q.cierra) return p.caja(x, y + 11, 3, 1, F.ojo);
    if (q.lee) {
      // Al leer, el párpado baja y la pupila se va al libro.
      p.caja(x, y + 9, 3, 1, this.piel[SOMBRA]);
      p.caja(x, y + 10, 3, 1, F.ojo);
      p.caja(x, y + 11, 3, 1, F.blanco);
      return p.caja(x + 1 - k, y + 11, 2, 1, F.ojo);
    }
    p.caja(x, y + 9, 3, 1, F.ojo);
    p.caja(x, y + 10, 3, 2, F.blanco);
    p.caja(x + 1 - k, y + 10, 2, 2, F.ojo);
    p.punto(x + 2 - k, y + 10, F.blanco);
    if (l.mujer) p.punto(x + (k ? 3 : -1), y + 9, F.ojo);
    else p.caja(x, y + 12, 3, 1, this.piel[SOMBRA]);
  }

  #boca(p: Pixeles, x: number, y: number, abre: number) {
    const l = this.look;
    const labio = l.labios
      ? tinta(l.labios)
      : mezclar(this.piel[SOMBRA], tinta(MATERIAL.rubor), l.mujer ? 0.5 : 0.22);
    if (abre <= 0) {
      p.caja(x + 7, y + 15, 6, 1, mezclar(this.piel[HONDA], labio, 0.4));
      p.caja(x + 8, y + 16, 4, 1, labio);
      return;
    }
    const alto = Math.min(3, abre);
    p.caja(x + 7, y + 14, 6, alto + 2, labio);
    p.caja(x + 8, y + 15, 4, alto, F.boca);
    p.caja(x + 8, y + 15, 4, 1, F.diente);
  }

  /** Un punto de barba, encima de lo que ya hay; `k`, lo espesa que es. */
  #vello(p: Pixeles, x: number, y: number, i: number, j: number, k: number) {
    const c = p.en(x + i, y + j);
    if (!c) return;
    const lleno = this.pelo[(i + j) % 3 ? BASE : SOMBRA];
    p.punto(x + i, y + j, k >= 1 ? lleno : mezclar(c, this.pelo[BASE], k));
  }

  #barba(p: Pixeles, x: number, y: number) {
    const b = this.look.barba;
    if (b === 1 || b === 2) return this.#cerrada(p, x, y, b === 1 ? 0.34 : 1);
    if (b < 3) return;
    for (let i = 6; i < 14; i++) this.#vello(p, x, y, i, 13, 1);
    if (b === 3) for (const i of [5, 14]) this.#vello(p, x, y, i, 14, 1);
    else this.#perilla(p, x, y);
  }

  #cerrada(p: Pixeles, x: number, y: number, fuerza: number) {
    const vale = (i: number, j: number) => {
      const cae = (j - 10) * 0.35;
      return i < 3 + cae || i > 16 - cae || j > 16 || (j === 13 && i > 4 && i < 15);
    };
    for (let j = 10; j < 20; j++) {
      const m = CARA_H[j] as number;
      for (let i = m; i < 20 - m; i++) if (vale(i, j)) this.#vello(p, x, y, i, j, fuerza);
    }
  }

  #perilla(p: Pixeles, x: number, y: number) {
    for (let j = 17; j < 20; j++) for (let i = 7; i < 13; i++) this.#vello(p, x, y, i, j, 1);
    for (const i of [6, 13]) for (let j = 14; j < 18; j++) this.#vello(p, x, y, i, j, 1);
  }

  #gafas(p: Pixeles, x: number, y: number) {
    const oscuras = this.look.gafas === 1;
    p.caja(x + 1, y + 9, 18, 1, F.negro[HONDA]);
    for (const a of [2, 12]) {
      if (oscuras) {
        p.caja(x + a, y + 9, 7, 4, F.cristal);
        p.caja(x + a + 1, y + 13, 5, 1, F.cristal);
        p.linea(x + a + 1, y + 11, x + a + 3, y + 9, F.reflejo);
      } else {
        for (const j of [8, 13]) p.caja(x + a + 1, y + j, 5, 1, F.negro[BASE]);
        for (const i of [0, 6]) p.caja(x + a + i, y + 9, 1, 4, F.negro[BASE]);
      }
    }
  }

  /** Media bola sobre la cabeza, apoyada en `base`. */
  #copa(p: Pixeles, x: number, y: number, rx: number, ry: number, base: number) {
    const e = this.tocado;
    const tono = (u: number, j: number) => {
      if (u > 0.55) return SOMBRA;
      return u < -0.25 && j < base - ry * 0.5 ? LUZ : BASE;
    };
    for (let j = Math.floor(base - ry); j <= base; j++)
      for (let i = Math.floor(9.5 - rx); i <= 9.5 + rx; i++) {
        const u = (i - 9.5) / rx;
        if (u * u + ((j - base) / ry) ** 2 <= 1) p.punto(x + i, y + j, e[tono(u, j)]);
      }
  }

  #gorra(p: Pixeles, x: number, y: number, g: number) {
    const e = this.tocado;
    this.#copa(p, x, y, 11.4, 11, 6);
    p.linea(x + 9 + g, y - 5, x + 9 + g, y + 4, e[SOMBRA]);
    // La visera, hacia donde mira.
    [LUZ, BASE, HONDA].forEach((tono, j) => {
      p.caja(x - 1 + g * 2 + j, y + 5 + j, 21 - j * 2, 1, e[tono] as Tinta);
    });
    p.caja(x + 7 + g, y - 1, 5, 4, e[BRILLO]);
  }

  #alaAncha(p: Pixeles, x: number, y: number) {
    const e = this.tocado;
    this.#copa(p, x, y, 9.6, 13, 3);
    p.caja(x + 1, y + 1, 18, 2, e[HONDA]);
    for (let i = -8; i < 28; i++) {
      const sube = Math.round(((i - 9.5) / 18) ** 2 * 6);
      p.caja(x + i, y + 4 - sube, 1, 3, e[BASE]);
      p.punto(x + i, y + 4 - sube, e[LUZ]);
      p.punto(x + i, y + 6 - sube, e[HONDA]);
    }
  }

  #sombrero(p: Pixeles, x: number, y: number, g: number) {
    const e = this.tocado;
    switch (this.look.tocado) {
      case 1:
        return this.#gorra(p, x, y, g);
      case 2:
        this.#copa(p, x, y, 11.6, 12, 6);
        for (let i = -2; i < 22; i++) p.caja(x + i, y + 3, 1, 4, e[i % 2 ? SOMBRA : LUZ]);
        return;
      case 3:
        return this.#alaAncha(p, x, y);
      case 4:
        return this.#capucha(p, x, y);
      case 5:
        for (let i = -1; i < 21; i++)
          p.caja(x + i, y + 3, 1, 3, e[i % 5 === 0 ? SOMBRA : i < 5 ? LUZ : BASE]);
        return;
      default:
    }
  }

  #capucha(p: Pixeles, x: number, y: number) {
    const e = this.tocado;
    const dentro = (i: number, j: number, rx: number, ry: number) =>
      ((i - 9.5) / rx) ** 2 + ((j - 11) / ry) ** 2 < 1;
    const tono = (i: number, j: number) => {
      if (dentro(i, j, 10.8, 11)) return HONDA;
      const [u, v] = [(i - 9.5) / 13.4, (j - 9) / 14.4];
      if (u > 0.5) return SOMBRA;
      return u < -0.3 && v < -0.3 ? LUZ : BASE;
    };
    for (let j = -5; j < 24; j++)
      for (let i = -5; i < 25; i++) {
        const fuera = ((i - 9.5) / 13.4) ** 2 + ((j - 9) / 14.4) ** 2 > 1;
        // Por el hueco asoma la cara.
        if (!fuera && !dentro(i, j, 9.4, 9.6)) p.punto(x + i, y + j, e[tono(i, j)]);
      }
  }
}
