/** Dónde está en el libro la frase que se está diciendo. */

const HUECO = /[\s\u00ad\u200b-\u200d\u2060\ufeff]/;
const HUECOS = /[\s\u00ad\u200b-\u200d\u2060\ufeff]+/g;

/**
 * El trozo del bloque que dice esa frase, buscado desde `desde` y, si no, desde el
 * principio. Se compara sin espacios: la voz y el marcado no siempre los llevan igual.
 *
 * `hasta` es por dónde seguir buscando la siguiente: dos frases iguales en un mismo
 * párrafo son dos sitios.
 */
export function rangoDeLaFrase(
  bloque: Node,
  frase: string,
  desde = 0
): { rango: Range; hasta: number } | null {
  const busca = frase.replace(HUECOS, '');
  if (!busca) return null;
  const letras: string[] = [];
  const sitios: [Text, number][] = [];
  const paseo = document.createTreeWalker(bloque, NodeFilter.SHOW_TEXT);
  while (paseo.nextNode()) {
    const nodo = paseo.currentNode as Text;
    for (let k = 0; k < nodo.data.length; k++) {
      const letra = nodo.data[k] as string;
      if (HUECO.test(letra)) continue;
      letras.push(letra);
      sitios.push([nodo, k]);
    }
  }
  const todo = letras.join('');
  let i = todo.indexOf(busca, desde);
  if (i < 0) i = todo.indexOf(busca);
  const [a, b] = [sitios[i], sitios[i + busca.length - 1]];
  if (i < 0 || !a || !b) return null;
  const rango = document.createRange();
  rango.setStart(a[0], a[1]);
  rango.setEnd(b[0], b[1] + 1);
  return { rango, hasta: i + busca.length };
}
