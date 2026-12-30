#!/usr/bin/env node
/**
 * Renueva el catálogo que NB Hub lee de una publicación: los mismos paquetes, con las
 * mismas firmas, y catorce días más de validez. Antes comprueba que cada paquete
 * descargado sigue siendo el que dice el catálogo.
 *
 * Uso: node scripts/renovar-catalogo-hub.mjs <carpeta> <versión>
 *
 * La carpeta lleva `hub-catalog.json` y los paquetes. Sale el catálogo renovado en su
 * sitio, sin firmar, y un `.minisig` por paquete. Lo firma y lo publica `catalogo-hub.yml`.
 */

import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

import { catalogoDelHub, formatosDelHub } from './procedencia.mjs';

/** El catálogo con otra fecha. Lanza si no es de esta versión o un paquete no coincide. */
export function renovar({ anterior, version, emitido, clavePublica, leer }) {
  if (anterior.version !== version) throw new Error(`el catálogo es de ${anterior.version}`);
  const artefactos = {};
  for (const { archivo } of formatosDelHub(version)) {
    const publicado = anterior.artifacts.find((a) => a.filename === archivo);
    if (!publicado) throw new Error(`falta ${archivo} en el catálogo`);
    const bytes = leer(archivo);
    const sha256 = createHash('sha256').update(bytes).digest('hex');
    if (bytes.length !== publicado.bytes || sha256 !== publicado.sha256) {
      throw new Error(`${archivo} no es el que se publicó`);
    }
    artefactos[archivo] = { bytes: bytes.length, sha256, firma: publicado.signature };
  }
  return catalogoDelHub({ version, emitido, clavePublica, artefactos });
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [carpeta, version] = process.argv.slice(2);
  const ruta = join(carpeta, 'hub-catalog.json');
  const catalogo = renovar({
    anterior: JSON.parse(readFileSync(ruta, 'utf8')),
    version,
    emitido: Math.floor(Date.now() / 1000),
    clavePublica: readFileSync(
      join(import.meta.dirname, '..', 'docs', 'architecture', 'api', 'clave-del-hub.pub'),
      'utf8'
    ).trim(),
    leer: (archivo) => readFileSync(join(carpeta, archivo))
  });
  writeFileSync(ruta, `${JSON.stringify(catalogo, null, 2)}\n`);
  for (const a of catalogo.artifacts) {
    writeFileSync(join(carpeta, `${a.filename}.minisig`), Buffer.from(a.signature, 'base64'));
  }
}
