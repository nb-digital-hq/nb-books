#!/usr/bin/env node
/**
 * Obtiene ONNX Runtime, la biblioteca que ejecuta las voces de los locutores.
 *
 * El repositorio **no versiona binarios**: se descarga la versión fijada, se comprueba
 * su huella antes de extraer nada y se deja donde el paquete la recoge. Sale del paquete
 * oficial de NuGet. Se usa la 1.32.0 y no la 1.31.1 de NB Sound porque abre estas voces
 * en 0,2-0,3 s en vez de 1,6 s (medido el 2026-12-28), y eso es lo que se espera al
 * pulsar «leer».
 *
 * La aplicación **funciona sin ejecutar esto**: sin la biblioteca, los locutores se
 * declaran no disponibles en este equipo. Lo mismo pasa en un Mac con Intel, para el que
 * ONNX Runtime ya no publica biblioteca: el paquete sale sin ella.
 *
 * Uso: node scripts/fetch-onnxruntime.mjs [--check]
 *   --check  solo dice si está y si es la fijada
 */

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const ROOT = resolve(import.meta.dirname, '..');
const DESTINO = join(ROOT, 'src-tauri', 'vendor', 'onnxruntime');

/** Tiene que ser una versión que admita el `ort` fijado en `src-tauri/Cargo.toml`. */
const VERSION = '1.32.0';
const SHA256 = 'a9150bc2992cbbb6722070da9910e1ffa989a8bfc67bdd5bb8e745ca755641db';
const URL_DEL_PAQUETE = `https://api.nuget.org/v3-flatcontainer/microsoft.ml.onnxruntime/${VERSION}/microsoft.ml.onnxruntime.${VERSION}.nupkg`;

/** Dónde está cada biblioteca dentro del paquete. */
const PLATAFORMAS = {
  'linux-x64': 'runtimes/linux-x64/native/libonnxruntime.so',
  'linux-arm64': 'runtimes/linux-arm64/native/libonnxruntime.so',
  'darwin-arm64': 'runtimes/osx-arm64/native/libonnxruntime.dylib',
  'win32-arm64': 'runtimes/win-arm64/native/onnxruntime.dll',
  'win32-x64': 'runtimes/win-x64/native/onnxruntime.dll'
};
/** Sus textos de licencia, que viajan con ella. */
const LICENCIAS = { LICENSE: 'LICENSE-onnxruntime', 'ThirdPartyNotices.txt': 'NOTICES-onnxruntime' };

const clave = `${process.platform}-${process.arch}`;
const dentro = PLATAFORMAS[clave];
const sello = join(DESTINO, 'version-onnxruntime.txt');
const selloEsperado = `${VERSION} ${SHA256}\n`;

// La carpeta existe siempre: `bundle.resources` la nombra, y sin ella no se empaqueta.
mkdirSync(DESTINO, { recursive: true });

if (!dentro) {
  writeFileSync(sello, `sin biblioteca para ${clave}\n`);
  console.log(`ONNX Runtime: no hay biblioteca para ${clave}. Los locutores no se ofrecerán.`);
  process.exit(0);
}

const biblioteca = join(DESTINO, dentro.split('/').pop());
const yaEsta =
  existsSync(biblioteca) &&
  existsSync(sello) &&
  Object.values(LICENCIAS).every((l) => existsSync(join(DESTINO, l))) &&
  readFileSync(sello, 'utf8') === selloEsperado;

if (yaEsta) {
  console.log(`ONNX Runtime: presente y al día (${VERSION}).`);
  process.exit(0);
}
if (process.argv.includes('--check')) {
  console.log('ONNX Runtime: ausente. La aplicación arranca igual, sin locutores.');
  console.log('Para tenerlo: pnpm onnxruntime');
  process.exit(0);
}

console.log(`Descargando ONNX Runtime ${VERSION}...`);
const respuesta = await fetch(URL_DEL_PAQUETE, { redirect: 'follow' });
if (!respuesta.ok) {
  console.error(`\nLa descarga falló con estado ${respuesta.status}.\n`);
  process.exit(1);
}
const bytes = Buffer.from(await respuesta.arrayBuffer());
const obtenido = createHash('sha256').update(bytes).digest('hex');
if (obtenido !== SHA256) {
  console.error(
    `\nLa huella no coincide. No se extrae nada.\n\n  esperada: ${SHA256}\n  obtenida: ${obtenido}\n`
  );
  process.exit(1);
}

const temporal = join(DESTINO, '.extraido');
rmSync(temporal, { recursive: true, force: true });
mkdirSync(temporal, { recursive: true });
const paquete = join(temporal, 'paquete.zip');
writeFileSync(paquete, bytes);
const archivos = [dentro, ...Object.keys(LICENCIAS)];
// Un .nupkg es un zip. En Windows no se cuenta con unzip: su tar (bsdtar) abre zips.
const extraccion =
  process.platform === 'win32'
    ? spawnSync('tar', ['-xf', paquete, '-C', temporal, ...archivos], { stdio: 'inherit' })
    : spawnSync('unzip', ['-q', '-o', paquete, ...archivos, '-d', temporal], { stdio: 'inherit' });
if (extraccion.status !== 0) {
  console.error('\nNo se pudo extraer el archivo descargado.\n');
  process.exit(1);
}
copyFileSync(join(temporal, dentro), biblioteca);
for (const [origen, destino] of Object.entries(LICENCIAS)) {
  copyFileSync(join(temporal, origen), join(DESTINO, destino));
}
rmSync(temporal, { recursive: true, force: true });
writeFileSync(sello, selloEsperado);
console.log(`ONNX Runtime instalado: ${biblioteca}`);
