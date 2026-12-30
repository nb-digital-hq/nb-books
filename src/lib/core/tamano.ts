const KB = 1024;
const MB = KB ** 2;
const GB = KB ** 3;

/** Lo que ocupa un archivo, en la unidad en que se lee sin ceros: «340 KB», «1,2 MB», «48 MB». */
export function tamanoDe(bytes: number, idioma: string): string {
  const [valor, unidad] =
    bytes >= GB ? [bytes / GB, 'GB'] : bytes >= MB ? [bytes / MB, 'MB'] : [bytes / KB, 'KB'];
  const cifra = new Intl.NumberFormat(idioma, {
    maximumFractionDigits: unidad !== 'KB' && valor < 10 ? 1 : 0
  });
  // Un archivo con algo dentro nunca ocupa cero.
  return `${cifra.format(bytes > 0 ? Math.max(valor, 1) : 0)} ${unidad}`;
}
