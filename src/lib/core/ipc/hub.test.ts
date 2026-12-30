import { describe, expect, it, vi } from 'vitest';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));

const { interpretarRutaSuite } = await import('./hub');

const hex = (v: unknown) =>
  Array.from(new TextEncoder().encode(JSON.stringify(v)))
    .map((b) => b.toString(16).padStart(2, '0'))
    .join('');

describe('rutas internas de Spotlight NB y del tablero', () => {
  it('abre un archivo por su identificador', () => {
    expect(interpretarRutaSuite('nb-books://archivo/abc123')).toEqual({
      tipo: 'archivo',
      fileId: 'abc123'
    });
  });

  it('abre un pasaje con su Locator', () => {
    const locator = { href: 'cap1.xhtml', locations: { totalProgression: 0.5 } };
    expect(interpretarRutaSuite(`nb-books://pasaje/abc/${hex(locator)}`)).toEqual({
      tipo: 'pasaje',
      fileId: 'abc',
      locator
    });
  });

  it('rechaza esquemas ajenos, identificadores raros y locators que no son objetos', () => {
    expect(interpretarRutaSuite(null)).toBeNull();
    expect(interpretarRutaSuite('file:///etc/passwd')).toBeNull();
    expect(interpretarRutaSuite('nb-books://libro/abc123')).toEqual({
      tipo: 'archivo',
      fileId: 'abc123'
    });
    expect(interpretarRutaSuite('nb-books://archivo/../x')).toBeNull();
    expect(interpretarRutaSuite('nb-books://archivo/a/b')).toBeNull();
    expect(interpretarRutaSuite(`nb-books://pasaje/abc/${hex(3)}`)).toBeNull();
    expect(interpretarRutaSuite('nb-books://pasaje/abc/zz')).toBeNull();
    expect(interpretarRutaSuite(`nb-books://archivo/${'a'.repeat(1100)}`)).toBeNull();
  });
});
