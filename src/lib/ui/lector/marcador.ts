import { createBookmark } from '$lib/core/ipc/index.ts';

/**
 * Pone un marcador donde se está leyendo y dice si es nuevo.
 *
 * Si ya había uno en ese sitio, el motor devuelve el de antes: decir «puesto»
 * otra vez haría creer que ahora hay dos.
 */
export async function ponerMarcador(
  fileId: string
): Promise<'marcadorPuesto' | 'marcadorYaEstaba'> {
  const antes = Date.now();
  const { createdAt } = await createBookmark(fileId);
  return Date.parse(createdAt) < antes ? 'marcadorYaEstaba' : 'marcadorPuesto';
}
