/** Renovar el catálogo de NB Hub cambia la fecha y nada más, y solo si los paquetes cuadran. */
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';

const GUION = fileURLToPath(new URL('../scripts/renovar-catalogo-hub.mjs', import.meta.url));
const PAQUETES = [
  'nb-books_1.1.0_linux-x86_64.tar.gz',
  'nb-books_1.1.0_amd64.AppImage',
  'nb-books_1.1.0_amd64.deb',
  'nb-books-1.1.0-1.x86_64.rpm'
];

let carpeta = '';
const catalogo = () => JSON.parse(readFileSync(join(carpeta, 'hub-catalog.json'), 'utf8'));
const renovar = (version = '1.1.0') =>
  execFileSync('node', [GUION, carpeta, version], { encoding: 'utf8', stdio: 'pipe' });

beforeEach(() => {
  carpeta = mkdtempSync(join(tmpdir(), 'nb-catalogo-'));
  const artifacts = PAQUETES.map((filename) => {
    const bytes = Buffer.from(`contenido de ${filename}`);
    writeFileSync(join(carpeta, filename), bytes);
    return {
      filename,
      bytes: bytes.length,
      sha256: createHash('sha256').update(bytes).digest('hex'),
      signature: Buffer.from(`firma de ${filename}`).toString('base64')
    };
  });
  writeFileSync(
    join(carpeta, 'hub-catalog.json'),
    JSON.stringify({ version: '1.1.0', issued_at: 1000, expires_at: 2000, artifacts })
  );
});
afterEach(() => rmSync(carpeta, { recursive: true, force: true }));

describe('renovar el catálogo de NB Hub', () => {
  it('le da catorce días más con las mismas huellas y firmas', () => {
    const antes = catalogo();
    renovar();
    const ahora = catalogo();
    expect(ahora.expires_at - ahora.issued_at).toBe(14 * 86400);
    expect(ahora.expires_at).toBeGreaterThan(Date.now() / 1000);
    for (const [i, a] of ahora.artifacts.entries()) {
      expect(a).toMatchObject(antes.artifacts[i]);
      expect(readFileSync(join(carpeta, `${a.filename}.minisig`), 'utf8')).toBe(
        `firma de ${a.filename}`
      );
    }
  });

  it('se detiene si un paquete cambió o el catálogo es de otra versión', () => {
    expect(() => renovar('1.1.1')).toThrow(/el catálogo es de 1\.1\.0/);
    writeFileSync(join(carpeta, PAQUETES[1] ?? ''), 'otra cosa');
    expect(() => renovar()).toThrow(/no es el que se publicó/);
    expect(catalogo().issued_at).toBe(1000);
  });
});
