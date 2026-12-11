import { parseDesignStyle } from './base/contrato';

/** Los dos ejes son independientes: el papel pertenece al tema y la geometría al lenguaje. */
export function aplicarLenguaje(raiz: HTMLElement, lenguaje: unknown, papel?: boolean): void {
  raiz.setAttribute('data-style', parseDesignStyle(lenguaje));
  if (typeof papel === 'boolean') {
    if (papel) raiz.setAttribute('data-paper', 'true');
    else raiz.removeAttribute('data-paper');
  }
}
