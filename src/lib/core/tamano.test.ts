import { describe, expect, it } from 'vitest';

import { tamanoDe } from './tamano';

describe('lo que ocupa un archivo', () => {
  it('se dice en su unidad, y nunca «0 MB» de un archivo que existe', () => {
    expect(tamanoDe(3_000, 'es')).toBe('3 KB');
    expect(tamanoDe(40, 'es')).toBe('1 KB');
    expect(tamanoDe(0, 'es')).toBe('0 KB');
    expect(tamanoDe(1_300_000, 'es')).toBe('1,2 MB');
    expect(tamanoDe(1_300_000, 'en')).toBe('1.2 MB');
    expect(tamanoDe(48 * 1024 ** 2, 'es')).toBe('48 MB');
    expect(tamanoDe(2.5 * 1024 ** 3, 'pt')).toBe('2,5 GB');
  });
});
