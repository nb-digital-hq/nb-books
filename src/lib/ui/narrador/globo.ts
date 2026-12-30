/** Lo que va escribiendo el globo, por trozos que caben en él. */

/** Cuántas letras caben de una vez. */
export const TOPE_DEL_GLOBO = 130;

/** Parte una frase en trozos por sus pausas y, si no las hay, entre palabras. */
export function trozosDe(frase: string, tope = TOPE_DEL_GLOBO): string[] {
  const trozos: string[] = [];
  let queda = frase.replace(/\s+/g, ' ').trim();
  while (queda.length > tope) {
    const cabe = queda.slice(0, tope + 1);
    const pausa = Math.max(...[', ', '; ', ': ', '. ', ' —'].map((s) => cabe.lastIndexOf(s)));
    const espacio = cabe.lastIndexOf(' ');
    // Una pausa muy al principio dejaría un trozo de dos palabras.
    const corte = pausa > tope * 0.45 ? pausa + 1 : espacio > 0 ? espacio : tope;
    trozos.push(queda.slice(0, corte).trim());
    queda = queda.slice(corte).trim();
  }
  if (queda) trozos.push(queda);
  return trozos;
}

export interface EnElGlobo {
  /** El trozo entero, para que el globo no cambie de tamaño al escribirse. */
  texto: string;
  /** Cuántas letras suyas se ven ya. */
  vistas: number;
}

/** Qué se ve cuando va dicha esa parte de la frase, de 0 a 1. */
export function enElGlobo(frase: string, avance: number, tope = TOPE_DEL_GLOBO): EnElGlobo {
  const trozos = trozosDe(frase, tope);
  const total = trozos.reduce((n, t) => n + t.length, 0);
  // Las letras van un poco por delante de la voz: se lee antes de oírse.
  let dichas = Math.ceil(Math.min(1, Math.max(0, avance * 1.04 + 0.02)) * total);
  for (const [i, texto] of trozos.entries()) {
    if (dichas <= texto.length || i === trozos.length - 1)
      return { texto, vistas: Math.min(texto.length, dichas) };
    dichas -= texto.length;
  }
  return { texto: '', vistas: 0 };
}
