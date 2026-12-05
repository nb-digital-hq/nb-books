/**
 * Título que el runtime pone a las páginas de un cómic o de un PDF sin índice.
 *
 * El runtime no conoce el idioma de la interfaz y las nombra siempre igual;
 * aquí se reconocen para traducirlas al pintarlas o para omitirlas donde la
 * barra ya dice la página.
 */
const TITULO_DE_PAGINA = /^Página (\d+)$/;

/** El título de una entrada del índice en el idioma de la interfaz. */
export function tituloDeEntrada(titulo: string, palabraPagina: string): string {
  const generico = TITULO_DE_PAGINA.exec(titulo);
  return generico ? `${palabraPagina} ${generico[1]}` : titulo;
}

/** Si un título no dice más que el número de página. */
export function esTituloDePagina(titulo: string | null): boolean {
  return titulo !== null && TITULO_DE_PAGINA.test(titulo);
}
