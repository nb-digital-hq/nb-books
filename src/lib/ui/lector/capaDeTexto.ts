/**
 * El texto invisible que va encima de la imagen de una página.
 *
 * Tiene que caer letra a letra sobre lo que se ve: es lo que se selecciona con el ratón,
 * donde se pintan las marcas y lo que se señala al leer en voz alta. La letra del documento
 * no está aquí, así que cada renglón se escribe con otra y se estira hasta su ancho.
 */
import type { TextSpan } from '$lib/bindings';

export const LETRA = 'sans-serif';
const PATRON = 100;

let lienzo: CanvasRenderingContext2D | null | undefined;

/** Lo que mide de ancho un texto por cada píxel de alto de letra. */
export function anchoPorAlto(texto: string): number {
  if (lienzo === undefined) {
    lienzo = document.createElement('canvas').getContext('2d');
    if (lienzo) lienzo.font = `${PATRON}px ${LETRA}`;
  }
  return (lienzo?.measureText(texto).width ?? 0) / PATRON;
}

/**
 * Cuánto hay que estirarlo a lo ancho, si se escribe con el alto de su renglón. No depende
 * del tamaño al que se vea la página: ampliarla no obliga a medir otra vez.
 */
export function estirar(
  renglon: Pick<TextSpan, 'text' | 'width' | 'height'>,
  pagina: { width: number; height: number } | null | undefined,
  medir: (texto: string) => number = anchoPorAlto
): number {
  const alto = renglon.height * (pagina?.height || Math.SQRT2);
  const natural = medir(renglon.text) * alto;
  const suyo = renglon.width * (pagina?.width || 1);
  return natural > 0 && suyo > 0 ? suyo / natural : 1;
}
