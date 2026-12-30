/**
 * La imagen de «Tu año», dibujada en un lienzo con las letras y los colores del tema.
 *
 * Se compone aquí y no en Rust porque es la ventana quien tiene las dos cosas. No
 * sale del equipo: el lienzo se convierte en un PNG y se guarda donde se diga.
 *
 * El dibujo va de arriba abajo con un cursor, y cada bloque dice cuánto ocupa: así el
 * mismo código sirve para los dos formatos y una frase larga no pisa lo de abajo.
 */

import type { Casilla } from './calendario';

export type Formato = 'vertical' | 'cuadrada';

/** Lo que lleva la imagen, ya escrito en el idioma de la interfaz. */
export interface Contenido {
  titulo: string;
  /** La cifra grande y lo que cuenta. */
  cifra: string;
  cifraDetalle: string;
  /** Dos o tres datos más: el valor y su nombre. */
  datos: readonly { valor: string; nombre: string }[];
  casillas: readonly Casilla[];
  portadas: readonly ImageBitmap[];
  frase: { texto: string; de: string } | null;
}

/** Los colores y las letras, leídos del tema. */
export interface Aspecto {
  fondo: string;
  panel: string;
  texto: string;
  tenue: string;
  acento: string;
  /** La familia de la interfaz y la de los libros. */
  letra: string;
  letraDeLibro: string;
}

export const MEDIDAS: Record<Formato, { ancho: number; alto: number }> = {
  vertical: { ancho: 1080, alto: 1920 },
  cuadrada: { ancho: 1080, alto: 1080 }
};

const MARGEN = 84;

/** Parte un texto en renglones que quepan, con puntos suspensivos si sobran. */
export function renglones(
  texto: string,
  cabe: (renglon: string) => boolean,
  maximo: number
): string[] {
  const salida: string[] = [];
  let actual = '';
  const palabras = texto.split(/\s+/).filter(Boolean);
  for (const [i, palabra] of palabras.entries()) {
    const probado = actual ? `${actual} ${palabra}` : palabra;
    if (!actual || cabe(probado)) {
      actual = probado;
      continue;
    }
    if (salida.length === maximo - 1) {
      while (actual && !cabe(`${actual}…`)) actual = actual.replace(/\s*\S+$/, '');
      return [...salida, `${actual}…`];
    }
    salida.push(actual);
    actual = palabras[i] ?? '';
  }
  return actual ? [...salida, actual] : salida;
}

/** Lee del tema lo que hace falta para dibujar. */
export function aspectoDelTema(elemento: Element): Aspecto {
  const estilo = getComputedStyle(elemento);
  const de = (nombre: string) => estilo.getPropertyValue(nombre).trim();
  return {
    fondo: de('--m3c-surface'),
    panel: de('--m3c-primary-container'),
    texto: de('--m3c-on-surface'),
    tenue: de('--m3c-on-surface-variant'),
    acento: de('--m3c-primary'),
    letra: de('--nb-font-ui'),
    letraDeLibro: de('--nb-font-display')
  };
}

function letra(ctx: CanvasRenderingContext2D, peso: number, cuerpo: number, familia: string) {
  ctx.font = `${peso} ${cuerpo}px ${familia}`;
}

/** Baja el cuerpo hasta que el texto quepa en el ancho. */
function ajustada(
  ctx: CanvasRenderingContext2D,
  texto: string,
  peso: number,
  cuerpo: number,
  familia: string,
  ancho: number
): number {
  let actual = cuerpo;
  letra(ctx, peso, actual, familia);
  while (actual > 24 && ctx.measureText(texto).width > ancho) {
    actual -= 4;
    letra(ctx, peso, actual, familia);
  }
  return actual;
}

/** Dibuja la imagen entera. */
export function dibujar(
  ctx: CanvasRenderingContext2D,
  formato: Formato,
  c: Contenido,
  a: Aspecto
): void {
  const { ancho, alto } = MEDIDAS[formato];
  const util = ancho - MARGEN * 2;
  const alta = formato === 'vertical';

  ctx.fillStyle = a.fondo;
  ctx.fillRect(0, 0, ancho, alto);
  const luz = ctx.createLinearGradient(0, 0, 0, alto * 0.6);
  luz.addColorStop(0, a.panel);
  luz.addColorStop(1, a.fondo);
  ctx.fillStyle = luz;
  ctx.fillRect(0, 0, ancho, alto * 0.6);
  ctx.textBaseline = 'alphabetic';
  ctx.textAlign = 'left';

  // La marca, abajo; lo demás no puede pasar de aquí.
  ctx.fillStyle = a.tenue;
  letra(ctx, 600, 30, a.letra);
  ctx.fillText('NB Books', MARGEN, alto - MARGEN + 10);
  const suelo = alto - MARGEN - 50;

  let y = MARGEN + (alta ? 60 : 24);
  ctx.fillStyle = a.texto;
  ajustada(ctx, c.titulo, 600, alta ? 60 : 48, a.letraDeLibro, util);
  ctx.fillText(c.titulo, MARGEN, y);

  // La cifra grande con lo que cuenta al lado, o debajo si no cabe.
  y += alta ? 250 : 176;
  ctx.fillStyle = a.acento;
  letra(ctx, 700, alta ? 240 : 170, a.letraDeLibro);
  ctx.fillText(c.cifra, MARGEN - 6, y);
  const trasLaCifra = MARGEN + ctx.measureText(c.cifra).width + 24;
  ctx.fillStyle = a.texto;
  letra(ctx, 500, alta ? 46 : 38, a.letra);
  if (trasLaCifra + ctx.measureText(c.cifraDetalle).width <= ancho - MARGEN) {
    ctx.fillText(c.cifraDetalle, trasLaCifra, y);
  } else {
    y += alta ? 70 : 56;
    ctx.fillText(c.cifraDetalle, MARGEN, y);
  }

  y += alta ? 110 : 76;
  const columna = util / Math.max(1, c.datos.length);
  c.datos.forEach((dato, i) => {
    const x = MARGEN + i * columna;
    ctx.fillStyle = a.texto;
    ajustada(ctx, dato.valor, 700, alta ? 52 : 42, a.letra, columna - 20);
    ctx.fillText(dato.valor, x, y);
    ctx.fillStyle = a.tenue;
    ajustada(ctx, dato.nombre, 400, alta ? 28 : 26, a.letra, columna - 20);
    ctx.fillText(dato.nombre, x, y + (alta ? 44 : 38));
  });

  y += alta ? 120 : 84;
  y = dibujarCalendario(ctx, c.casillas, a, y, util) + (alta ? 70 : 48);

  // Lo que queda se reparte: la frase reserva lo suyo y las portadas usan el resto.
  const cuerpo = alta ? 40 : 32;
  let frase: string[] = [];
  if (c.frase) {
    letra(ctx, 400, cuerpo, a.letraDeLibro);
    frase = renglones(c.frase.texto, (r) => ctx.measureText(r).width <= util - 36, alta ? 5 : 3);
  }
  const altoDeFrase = frase.length > 0 ? frase.length * cuerpo * 1.4 + 56 : 0;
  const paraPortadas = suelo - y - altoDeFrase - (altoDeFrase > 0 ? 50 : 0);
  const hayPortadas = c.portadas.length > 0 && paraPortadas >= 110;
  const altoDePortadas = hayPortadas ? altoDeRejilla(c.portadas.length, util, paraPortadas) : 0;
  // Lo que sobre se reparte entre los huecos, para que no quede todo abajo.
  const sobra = paraPortadas - altoDePortadas;
  const aire = Math.max(0, Math.min(90, sobra / 3));
  y += aire;
  if (hayPortadas) {
    y = dibujarPortadas(ctx, c.portadas, y, util, paraPortadas) + 50 + aire;
  }
  if (c.frase && y + altoDeFrase <= suelo + 20) {
    ctx.fillStyle = a.acento;
    ctx.fillRect(MARGEN, y, 6, altoDeFrase - 8);
    ctx.fillStyle = a.texto;
    letra(ctx, 400, cuerpo, a.letraDeLibro);
    frase.forEach((renglon, i) => {
      ctx.fillText(renglon, MARGEN + 36, y + cuerpo + i * cuerpo * 1.4);
    });
    ctx.fillStyle = a.tenue;
    ajustada(ctx, c.frase.de, 500, 28, a.letra, util - 36);
    ctx.fillText(c.frase.de, MARGEN + 36, y + frase.length * cuerpo * 1.4 + 38);
  }
}

function dibujarCalendario(
  ctx: CanvasRenderingContext2D,
  todas: readonly Casilla[],
  a: Aspecto,
  arriba: number,
  util: number
): number {
  const semanas = (todas.at(-1)?.semana ?? 52) + 1;
  const paso = util / semanas;
  const lado = paso - 3;
  for (const casilla of todas) {
    ctx.globalAlpha = [0.1, 0.35, 0.55, 0.78, 1][casilla.nivel] ?? 0.1;
    ctx.fillStyle = casilla.nivel === 0 ? a.texto : a.acento;
    ctx.fillRect(MARGEN + casilla.semana * paso, arriba + casilla.dia * paso, lado, lado);
  }
  ctx.globalAlpha = 1;
  return arriba + 7 * paso;
}

/**
 * Cuántas portadas van por fila para llenar el hueco sin deformarlas: la que deja las
 * portadas más grandes de entre las que caben todas, o la fila más ancha si no caben.
 */
export function rejilla(
  cuantas: number,
  ancho: number,
  alto: number
): { columnas: number; filas: number; lado: number } {
  const HUECO = 16;
  let mejor = { columnas: 1, filas: 1, lado: 0 };
  for (let columnas = 1; columnas <= 12; columnas += 1) {
    const filas = Math.ceil(cuantas / columnas);
    const porAncho = (ancho - HUECO * (columnas - 1)) / columnas;
    const porAlto = ((alto - HUECO * (filas - 1)) / filas) * (2 / 3);
    const lado = Math.floor(Math.min(porAncho, porAlto, 293));
    if (lado > mejor.lado) mejor = { columnas, filas, lado };
  }
  if (mejor.lado >= 72) return mejor;
  const columnas = 10;
  const lado = Math.floor((ancho - HUECO * (columnas - 1)) / columnas);
  const filas = Math.max(1, Math.floor((alto + HUECO) / (lado * 1.5 + HUECO)));
  return { columnas, filas, lado };
}

/** Lo que miden de alto las portadas ya colocadas. */
function altoDeRejilla(cuantas: number, ancho: number, alto: number): number {
  const { columnas, filas, lado } = rejilla(cuantas, ancho, alto);
  const usadas = Math.min(filas, Math.ceil(cuantas / columnas));
  return usadas * lado * 1.5 + (usadas - 1) * 16;
}

function dibujarPortadas(
  ctx: CanvasRenderingContext2D,
  portadas: readonly ImageBitmap[],
  arriba: number,
  util: number,
  alto: number
): number {
  const { columnas, filas, lado } = rejilla(portadas.length, util, alto);
  const altoDeUna = lado * 1.5;
  portadas.slice(0, columnas * filas).forEach((imagen, i) => {
    const x = MARGEN + (i % columnas) * (lado + 16);
    const y = arriba + Math.floor(i / columnas) * (altoDeUna + 16);
    ctx.save();
    ctx.beginPath();
    ctx.roundRect(x, y, lado, altoDeUna, 8);
    ctx.clip();
    // Llenar el hueco recortando lo que sobre, como `object-fit: cover`.
    const escala = Math.max(lado / imagen.width, altoDeUna / imagen.height);
    const [w, h] = [imagen.width * escala, imagen.height * escala];
    ctx.drawImage(imagen, x + (lado - w) / 2, y + (altoDeUna - h) / 2, w, h);
    ctx.restore();
  });
  return arriba + altoDeRejilla(portadas.length, util, alto);
}
