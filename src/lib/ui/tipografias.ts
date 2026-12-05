/**
 * Catálogo de tipografías empaquetadas de interfaz de NB Books.
 *
 * Las cinco familias viajan en `static/fuentes/` y se declaran en `src/fuentes.css`.
 */

export const TIPOGRAFIAS_UI = [
  { id: 'inter', nombre: 'Inter', pila: "'Inter', system-ui, -apple-system, sans-serif" },
  {
    id: 'fira-sans',
    nombre: 'Fira Sans',
    pila: "'Fira Sans', system-ui, -apple-system, sans-serif"
  },
  {
    id: 'ibm-plex-sans',
    nombre: 'IBM Plex Sans',
    pila: "'IBM Plex Sans', system-ui, -apple-system, sans-serif"
  },
  {
    id: 'atkinson-hyperlegible',
    nombre: 'Atkinson Hyperlegible',
    pila: "'Atkinson Hyperlegible', system-ui, -apple-system, sans-serif"
  },
  {
    id: 'source-sans-3',
    nombre: 'Source Sans 3',
    pila: "'Source Sans 3', system-ui, -apple-system, sans-serif"
  }
] as const;

export type TipografiaUi = (typeof TIPOGRAFIAS_UI)[number]['id'];

export const TIPOGRAFIA_UI_POR_DEFECTO: TipografiaUi = 'inter';

export function interpretarTipografiaUi(valor: unknown): TipografiaUi {
  return typeof valor === 'string' && TIPOGRAFIAS_UI.some((t) => t.id === valor)
    ? (valor as TipografiaUi)
    : TIPOGRAFIA_UI_POR_DEFECTO;
}

export function pilaDeTipografiaUi(id: TipografiaUi): string {
  return (
    TIPOGRAFIAS_UI.find((t) => t.id === id)?.pila ?? "'Inter', system-ui, -apple-system, sans-serif"
  );
}
