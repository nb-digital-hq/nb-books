/**
 * macOS pide permiso de red local antes de que el servidor del teléfono pueda
 * anunciarse y recibir conexiones. Sin la explicación propia, el sistema
 * muestra un texto genérico; sin el servicio Bonjour declarado, el anuncio
 * puede quedarse sin permiso. Estas claves deben existir y en los tres idiomas.
 */
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const raiz = new URL('../src-tauri/', import.meta.url);

describe('permisos nativos del servidor del teléfono en macOS', () => {
  it('declara solo el servicio Bonjour propio y explica la red local', () => {
    const plist = readFileSync(new URL('Info.plist', raiz), 'utf8');
    expect(plist).toContain('<key>NSLocalNetworkUsageDescription</key>');
    expect(plist).toMatch(
      /<key>NSBonjourServices<\/key>\s*<array>\s*<string>_nbbooks\._tcp<\/string>\s*<\/array>/
    );
    const servidor = readFileSync(new URL('src/movil/mod.rs', raiz), 'utf8');
    expect(servidor).toContain('"_nbbooks._tcp.local."');
  });

  it('empaqueta la explicación en español, inglés y portugués, con prefijo NB', () => {
    const config = JSON.parse(readFileSync(new URL('tauri.conf.json', raiz), 'utf8'));
    for (const idioma of ['es', 'en', 'pt']) {
      const origen = `locales/${idioma}.lproj/InfoPlist.strings`;
      expect(config.bundle.resources[origen]).toBe(`${idioma}.lproj/InfoPlist.strings`);
      const texto = readFileSync(new URL(origen, raiz), 'utf8');
      expect(texto).toMatch(/^"NSLocalNetworkUsageDescription" = ".+";\s*$/);
      expect(texto).toContain('NB Books');
    }
  });

  it('el aviso del cortafuegos tiene texto en los tres idiomas', () => {
    const textos = readFileSync(
      new URL('../src/lib/i18n/locales/ajustes.ts', import.meta.url),
      'utf8'
    );
    for (const clave of [
      'movilCortafuegos:',
      'movilCortafuegosPermitir:',
      'movilCortafuegosPidiendo:'
    ]) {
      expect(textos.split(clave).length - 1).toBe(3);
    }
  });
});
