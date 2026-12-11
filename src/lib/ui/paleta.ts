/**
 * La paleta de Material 3 y tokens semánticos que corresponde a una apariencia
 * (los temas oficiales de la suite).
 *
 * **Nada del paquete de arranque puede importar este archivo de forma estática.**
 * `tema.ts` lo importa dinámicamente bajo demanda para mantener el arranque
 * dentro de su presupuesto de 250 KB.
 */

import { contrasteHex, interpretarHex, luminanciaRelativa } from './contraste';
import { generarVariablesM3 } from './generadorM3.js';
import {
  type Apariencia,
  type Esquema,
  esquemaDe,
  esTemaBase,
  NEUTROS_GRISES,
  SEMILLAS_POR_TEMA,
  temaBase
} from './tema.js';
import { TEMA_POR_ID, type TemaDelCatalogo } from './temas.js';

function textoSobre(hex: string, claro: string, oscuro: string): string {
  const opciones = [claro, oscuro, '#000000', '#ffffff'];
  return opciones.reduce(
    (mejor, candidato) =>
      contrasteHex(hex, candidato) > contrasteHex(hex, mejor) ? candidato : mejor,
    claro
  );
}

function acentoLegible(color: string, fondos: readonly string[]): string {
  const cumple = (valor: string) => fondos.every((fondo) => contrasteHex(valor, fondo) >= 4.5);
  if (cumple(color)) return color;
  const fondoBase = interpretarHex(fondos[0] ?? color);
  const extremo = fondoBase && luminanciaRelativa(fondoBase) > 0.4 ? 0 : 255;
  const rgb = interpretarHex(color);
  if (!rgb) return color;
  const canales = [rgb.r, rgb.g, rgb.b];
  for (let paso = 1; paso <= 100; paso += 1) {
    const candidato = `#${canales
      .map((c) =>
        Math.round(c + ((extremo - c) * paso) / 100)
          .toString(16)
          .padStart(2, '0')
      )
      .join('')}`;
    if (cumple(candidato)) return candidato;
  }
  return color;
}

/** Calcula las variables M3 + tokens `--nb-*` de un tema oficial del catálogo de 100 temas. */
export function variablesDeTemaSuite(
  tema: TemaDelCatalogo,
  altoContraste = false
): { variables: Record<string, string>; esquema: Esquema; papel: boolean } {
  const c = tema.colores;
  const fondoRgb = interpretarHex(c.fondo);
  const oscuro = fondoRgb ? luminanciaRelativa(fondoRgb) < 0.4 : tema.modo === 'oscuro';
  const esquema: Esquema = oscuro ? 'dark' : 'light';
  const semilla = tema.semillaMarca;
  const base = generarVariablesM3(semilla, oscuro, altoContraste ? 1 : 0);

  if (altoContraste) {
    return { variables: base, esquema, papel: tema.papel };
  }

  const acentoBase = c.acento;
  const acento = acentoLegible(acentoBase, [
    c.fondo,
    c.fondoElevado,
    c.superficie,
    c.superficieAlt,
    c.seleccion
  ]);
  const sobreAcento = textoSobre(acento, c.texto, c.fondo);
  const sobrePeligro = textoSobre(c.peligro, c.texto, c.fondo);

  const variables: Record<string, string> = {
    ...base,
    '--m3c-surface': c.fondo,
    '--m3c-surface-dim': c.fondo,
    '--m3c-surface-bright': c.superficieAlt,
    '--m3c-surface-container-lowest': c.fondo,
    '--m3c-surface-container-low': c.fondoElevado,
    '--m3c-surface-container': c.superficie,
    '--m3c-surface-container-high': c.superficieAlt,
    '--m3c-surface-container-highest': c.seleccion,
    '--m3c-on-surface': c.texto,
    '--m3c-on-surface-variant': c.textoSec,
    '--m3c-outline': c.textoMuted,
    '--m3c-outline-variant': c.borde,
    '--m3c-primary': acento,
    '--m3c-primary-dim': acento,
    '--m3c-on-primary': sobreAcento,
    '--m3c-primary-container': c.acentoFuerte,
    '--m3c-on-primary-container': textoSobre(c.acentoFuerte, c.texto, c.fondo),
    '--m3c-secondary-container': c.seleccion,
    '--m3c-on-secondary-container': c.texto,
    '--m3c-error': c.peligro,
    '--m3c-on-error': sobrePeligro,
    '--m3c-inverse-surface': c.texto,
    '--m3c-inverse-on-surface': c.fondo,
    // Sincronización con los tokens semánticos históricos de NB Books.
    '--nb-surface': c.fondo,
    '--nb-surface-raised': c.fondoElevado,
    '--nb-surface-sunken': c.fondo,
    '--nb-text': c.texto,
    '--nb-text-muted': c.textoSec,
    '--nb-text-subtle': c.textoMuted,
    '--nb-border': c.borde,
    '--nb-border-strong': c.textoMuted,
    '--nb-accent': acento,
    '--nb-accent-soft': c.seleccion,
    '--nb-on-accent': sobreAcento,
    '--nb-danger': c.peligro,
    '--nb-on-danger': sobrePeligro,
    '--nb-focus': acento,
    '--nb-exito': c.exito,
    '--nb-advertencia': c.advertencia
  };

  return { variables, esquema, papel: tema.papel };
}

export function paletaDeConMetadatos(
  apariencia: Apariencia,
  elSistemaPrefiereOscuro: boolean
): { variables: Record<string, string>; esquema: Esquema; papel: boolean } {
  const resuelto = temaBase(apariencia, elSistemaPrefiereOscuro);
  const deSuite = TEMA_POR_ID.get(resuelto);
  if (deSuite) {
    return variablesDeTemaSuite(deSuite, apariencia.altoContraste);
  }

  const base = esTemaBase(resuelto) ? resuelto : 'grafito';
  const oscuro = esquemaDe(base) === 'dark';
  const variables = generarVariablesM3(
    SEMILLAS_POR_TEMA[base],
    oscuro,
    apariencia.altoContraste ? 1 : 0,
    NEUTROS_GRISES.includes(base)
  );
  return { variables, esquema: oscuro ? 'dark' : 'light', papel: false };
}

export function paletaDe(
  apariencia: Apariencia,
  elSistemaPrefiereOscuro: boolean
): Record<string, string> {
  return paletaDeConMetadatos(apariencia, elSistemaPrefiereOscuro).variables;
}
