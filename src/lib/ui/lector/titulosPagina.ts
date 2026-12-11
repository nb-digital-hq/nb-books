/**
 * Títulos que el runtime pone a las páginas de un cómic o de un PDF sin índice
 * («Página n») y a las secciones de un EPUB sin índice propio («Sección n»).
 *
 * El runtime no conoce el idioma de la interfaz y las nombra siempre igual;
 * aquí se reconocen para traducirlas al pintarlas o para omitirlas donde la
 * barra ya dice la página.
 */
const TITULO_DE_PAGINA = /^Página (\d+)$/;
const TITULO_DE_SECCION = /^Sección (\d+)$/;

/** El título de una entrada del índice en el idioma de la interfaz. */
export function tituloDeEntrada(
  titulo: string,
  palabraPagina: string,
  palabraSeccion = 'Sección'
): string {
  const pagina = TITULO_DE_PAGINA.exec(titulo);
  if (pagina) return `${palabraPagina} ${pagina[1]}`;
  const seccion = TITULO_DE_SECCION.exec(titulo);
  return seccion ? `${palabraSeccion} ${seccion[1]}` : titulo;
}

/** Si un título no dice más que el número de página. */
export function esTituloDePagina(titulo: string | null): boolean {
  return titulo !== null && TITULO_DE_PAGINA.test(titulo);
}
