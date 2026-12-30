/** Los títulos del índice, como se enseñan. */
import type { NavigationEntry } from '$lib/bindings';

/**
 * El título de un capítulo sin lo que se le pegó al índice.
 *
 * Muchos libros digitalizados llevan el pie de una ilustración delante del
 * capítulo («Piling up the fire. CHAPTER XI.»). Si acaba en el capítulo, sobra lo
 * de delante; si no, se deja como está: no se adivina.
 */
export function tituloDeCapitulo(titulo: string): string {
  const limpio = titulo.replace(/\s+/g, ' ').trim();
  const pegado = /^.+[.!?”"'’\])]\s+((?:chapter|cap[ií]tulo)\s+(?:[ivxlcdm]+|\d+))\.?$/i.exec(
    limpio
  );
  return pegado?.[1] ?? limpio;
}

/** El índice entero, con sus títulos limpios. */
export function indiceLimpio(entradas: readonly NavigationEntry[]): NavigationEntry[] {
  return entradas.map((e) => ({
    ...e,
    title: tituloDeCapitulo(e.title),
    children: indiceLimpio(e.children)
  }));
}
