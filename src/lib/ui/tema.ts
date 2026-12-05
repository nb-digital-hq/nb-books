/**
 * Apariencia de la interfaz: tema (100 temas de la suite + 7 base), lenguaje
 * visual (`material`, `cupertino`, `fluent`), tipografía empaquetada de UI,
 * contraste, movimiento y escala tipográfica.
 *
 * Contrato: `docs/architecture/ui-components.md`, sección 4, y ADR-010.
 *
 * La resolución está separada de la aplicación a propósito. El catálogo JSON
 * de 100 temas (~65 KB) y el generador M3 (~94 KB) se cargan únicamente a
 * demanda vía `./paleta.js` para mantener el paquete de arranque dentro de
 * presupuesto, usando la caché de variables de primer fotograma para evitar
 * cualquier destello.
 */

import type { SettingValue } from '$lib/bindings';
import {
  DEFAULT_DESIGN_STYLE,
  type DesignStyle,
  parseDesignStyle
} from './lenguajes/base/contrato';
import {
  interpretarTipografiaUi,
  pilaDeTipografiaUi,
  TIPOGRAFIA_UI_POR_DEFECTO,
  type TipografiaUi
} from './tipografias';

/** Los 7 temas clásicos con hoja estática en `src/paletas.css`. */
export type TemaBase =
  | 'grafito'
  | 'gabinete'
  | 'papel'
  | 'tinta'
  | 'pergamino'
  | 'vigilia'
  | 'musgo';

/** Identificador de cualquiera de los 100 temas oficiales de `temas_suite.json`. */
export type TemaDeSuite =
  | `books_${string}`
  | `sound_${string}`
  | `hub_${string}`
  | `selfcare_${string}`
  | `capital_${string}`
  | `vault_${string}`
  | `memory_${string}`
  | `personal_${string}`;

export type Tema = TemaBase | TemaDeSuite | 'system';

/** Los siete temas estáticos base, en el orden histórico. */
export const TEMAS: readonly TemaBase[] = [
  'grafito',
  'gabinete',
  'papel',
  'tinta',
  'pergamino',
  'vigilia',
  'musgo'
];

/** Semillas de Material 3 para cada tema base estático. */
export const SEMILLAS_POR_TEMA: Readonly<Record<TemaBase, string>> = {
  grafito: '#d97757',
  gabinete: '#d9a441',
  papel: '#8c2a20',
  tinta: '#4ec9b0',
  pergamino: '#7a4715',
  vigilia: '#8fa9dd',
  musgo: '#93c3a5'
};

/** Los temas cuyos grises no toman el matiz de la semilla. */
export const NEUTROS_GRISES: readonly TemaBase[] = ['grafito'];

const CLAROS: readonly TemaBase[] = ['papel', 'pergamino'];

/** Temas de la suite cuyo esquema es claro (para resolución síncrona sin cargar JSON). */
const PATRON_SUITE = /^(?:books|sound|hub|selfcare|capital|vault|memory|personal)_[a-z0-9_]+$/;
const PATRON_SUITE_CLARO =
  /(?:_claro$|_clara$|_marfil|_sepia|_pergamino|_papel_claro|_papel_sepia|_papel_perla|_papel_moneda|_papel_color|_lino|_niebla|_amanecer|_matcha|_lavanda|_solar|_folio|_album|_eink_alto_claro|_dia$)/;
const PATRON_SUITE_PAPEL =
  /^(?:books_papel_claro|books_papel_sepia|vault_papel_color|personal_papel_oscuro|personal_eink_alto_claro|personal_eink_alto_oscuro|personal_papel_perla)$/;

export type TemaResuelto = Exclude<Tema, 'system'>;
export type Esquema = 'light' | 'dark';

export interface Apariencia {
  tema: Tema;
  altoContraste: boolean;
  movimientoReducido: boolean;
  escalaTipografica: number;
  lenguaje?: DesignStyle;
  tipografiaUi?: TipografiaUi;
}

export const ESCALA_MINIMA = 0.75;
export const ESCALA_MAXIMA = 2;

export const APARIENCIA_POR_DEFECTO: Readonly<Apariencia> = {
  tema: 'system',
  altoContraste: false,
  movimientoReducido: false,
  escalaTipografica: 1,
  lenguaje: DEFAULT_DESIGN_STYLE,
  tipografiaUi: TIPOGRAFIA_UI_POR_DEFECTO
};

export function esTemaDeSuite(valor: unknown): valor is TemaDeSuite {
  return typeof valor === 'string' && PATRON_SUITE.test(valor);
}

export function esTemaBase(valor: unknown): valor is TemaBase {
  return typeof valor === 'string' && TEMAS.includes(valor as TemaBase);
}

function esTema(valor: unknown): valor is Tema {
  return valor === 'system' || esTemaBase(valor) || esTemaDeSuite(valor);
}

const HEREDADOS: Readonly<Record<string, Tema>> = {
  light: 'papel',
  dark: 'grafito',
  brasa: 'grafito'
};

export function leerApariencia(valores: Readonly<Record<string, SettingValue>>): Apariencia {
  const escalaCruda = valores.font_scale;
  const escala =
    typeof escalaCruda === 'number' && Number.isFinite(escalaCruda)
      ? Math.min(ESCALA_MAXIMA, Math.max(ESCALA_MINIMA, escalaCruda))
      : APARIENCIA_POR_DEFECTO.escalaTipografica;

  const temaCrudo = valores.theme;
  const tema = esTema(temaCrudo)
    ? temaCrudo
    : (typeof temaCrudo === 'string' && HEREDADOS[temaCrudo]) || APARIENCIA_POR_DEFECTO.tema;

  const lenguaje = parseDesignStyle(valores.design_style);
  const tipografiaUi = interpretarTipografiaUi(valores.ui_font_family);

  return {
    tema,
    altoContraste: valores.high_contrast === true,
    movimientoReducido: valores.reduced_motion === true,
    escalaTipografica: escala,
    // El selector individual de color de acento se retiró; cada tema conserva su propia paleta.
    lenguaje,
    tipografiaUi
  };
}

export function temaBase(apariencia: Apariencia, elSistemaPrefiereOscuro: boolean): TemaResuelto {
  return resolverTema(apariencia.tema, elSistemaPrefiereOscuro);
}

export function resolverTema(tema: Tema, elSistemaPrefiereOscuro: boolean): TemaResuelto {
  if (tema === 'system') return elSistemaPrefiereOscuro ? 'grafito' : 'papel';
  return tema;
}

export function esquemaDe(tema: TemaResuelto): Esquema {
  if (esTemaBase(tema)) {
    return CLAROS.includes(tema) ? 'light' : 'dark';
  }
  return PATRON_SUITE_CLARO.test(tema) ? 'light' : 'dark';
}

export interface AtributosDeApariencia {
  'data-theme': TemaResuelto;
  'data-resolved-scheme': Esquema;
  'data-style': DesignStyle;
  'data-paper': 'true' | null;
  'data-contrast': 'high' | null;
  'data-motion': 'reduced' | null;
  '--nb-font-scale': string;
  '--nb-font-ui': string;
  '--nb-accent': string | null;
  [key: string]: string | null;
}

export function atributosDeApariencia(
  apariencia: Apariencia,
  elSistemaPrefiereOscuro: boolean
): AtributosDeApariencia {
  const resuelto = temaBase(apariencia, elSistemaPrefiereOscuro);
  const esquema = esquemaDe(resuelto);
  const lenguaje = parseDesignStyle(apariencia.lenguaje);
  const tipografiaUi = interpretarTipografiaUi(apariencia.tipografiaUi);
  const esPapel = PATRON_SUITE_PAPEL.test(resuelto);

  return {
    'data-theme': resuelto,
    'data-resolved-scheme': esquema,
    'data-style': lenguaje,
    'data-paper': esPapel ? 'true' : null,
    'data-contrast': apariencia.altoContraste ? 'high' : null,
    'data-motion': apariencia.movimientoReducido ? 'reduced' : null,
    '--nb-font-scale': String(apariencia.escalaTipografica),
    '--nb-font-ui': pilaDeTipografiaUi(tipografiaUi),
    '--nb-accent': null
  };
}

/** Dónde se guarda la última paleta calculada (tema de suite). */
const CLAVE_PALETA = 'nb-books.paleta-del-tema.v2';

/** Qué variables de color hay escritas en línea sobre cada raíz. */
const EN_LINEA = new WeakMap<HTMLElement, string[]>();

/** La última apariencia pedida, para ignorar cálculos que lleguen tarde. */
let ultimaPedida = 0;

export function aplicarApariencia(
  raiz: HTMLElement,
  apariencia: Apariencia,
  elSistemaPrefiereOscuro: boolean
): Promise<void> {
  const atributos = atributosDeApariencia(apariencia, elSistemaPrefiereOscuro);
  const resuelto = atributos['data-theme'];
  const turno = ++ultimaPedida;

  const aplicarAtributos = () => {
    raiz.setAttribute('data-tema-cambiando', '');

    for (const [clave, valor] of Object.entries(atributos)) {
      if (clave.startsWith('--')) {
        if (valor === null) raiz.style.removeProperty(clave);
        else raiz.style.setProperty(clave, String(valor));
      } else if (valor === null) {
        raiz.removeAttribute(clave);
      } else {
        raiz.setAttribute(clave, valor);
      }
    }
  };

  const requiereCalculo = esTemaDeSuite(resuelto);

  if (!requiereCalculo) {
    aplicarAtributos();
    quitarPaleta(raiz);
    devolverTransiciones(raiz, turno);
    return Promise.resolve();
  }

  const clave = claveDePaleta(apariencia, elSistemaPrefiereOscuro);
  const guardada = paletaGuardada(clave);
  if (guardada) {
    aplicarAtributos();
    ponerPaleta(raiz, guardada.variables);
    if (guardada.esquema) raiz.setAttribute('data-resolved-scheme', guardada.esquema);
    if (guardada.papel) raiz.setAttribute('data-paper', 'true');
    else raiz.removeAttribute('data-paper');
  }

  return import('./paleta.js')
    .then(({ paletaDeConMetadatos }) => {
      if (turno !== ultimaPedida) return;
      const calculada = paletaDeConMetadatos(apariencia, elSistemaPrefiereOscuro);
      aplicarAtributos();
      ponerPaleta(raiz, calculada.variables);
      raiz.setAttribute('data-resolved-scheme', calculada.esquema);
      if (calculada.papel) raiz.setAttribute('data-paper', 'true');
      else raiz.removeAttribute('data-paper');
      guardarPaleta(clave, calculada);
    })
    .finally(() => devolverTransiciones(raiz, turno));
}

function devolverTransiciones(raiz: HTMLElement, turno: number): void {
  const devolver = () => {
    if (turno === ultimaPedida) raiz.removeAttribute('data-tema-cambiando');
  };
  if (typeof requestAnimationFrame === 'function') {
    requestAnimationFrame(() => requestAnimationFrame(devolver));
  } else {
    devolver();
  }
}

function ponerPaleta(raiz: HTMLElement, variables: Readonly<Record<string, string>>): void {
  for (const nombre of EN_LINEA.get(raiz) ?? []) {
    if (!(nombre in variables)) raiz.style.removeProperty(nombre);
  }
  for (const [nombre, valor] of Object.entries(variables)) raiz.style.setProperty(nombre, valor);
  EN_LINEA.set(raiz, Object.keys(variables));
}

function quitarPaleta(raiz: HTMLElement): void {
  for (const nombre of EN_LINEA.get(raiz) ?? []) raiz.style.removeProperty(nombre);
  EN_LINEA.delete(raiz);
}

function almacen(): Storage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

interface PaletaCacheada {
  variables: Record<string, string>;
  esquema?: Esquema;
  papel?: boolean;
}

function esVariableDePaleta(nombre: string): boolean {
  return (
    nombre.startsWith('--m3c-') ||
    nombre === '--nb-surface' ||
    nombre === '--nb-surface-raised' ||
    nombre === '--nb-surface-sunken' ||
    nombre === '--nb-text' ||
    nombre === '--nb-text-muted' ||
    nombre === '--nb-text-subtle' ||
    nombre === '--nb-border' ||
    nombre === '--nb-border-strong' ||
    nombre === '--nb-accent' ||
    nombre === '--nb-accent-soft' ||
    nombre === '--nb-on-accent' ||
    nombre === '--nb-danger' ||
    nombre === '--nb-on-danger' ||
    nombre === '--nb-focus' ||
    nombre === '--nb-exito' ||
    nombre === '--nb-advertencia'
  );
}

function paletaGuardada(clave: string): PaletaCacheada | null {
  try {
    const crudo = almacen()?.getItem(CLAVE_PALETA);
    if (!crudo) return null;
    const leido: unknown = JSON.parse(crudo);
    if (typeof leido !== 'object' || leido === null) return null;
    const {
      clave: suya,
      variables,
      esquema,
      papel
    } = leido as {
      clave?: unknown;
      variables?: unknown;
      esquema?: unknown;
      papel?: unknown;
    };
    if (suya !== clave || typeof variables !== 'object' || variables === null) return null;

    const limpias: Record<string, string> = {};
    for (const [nombre, valor] of Object.entries(variables)) {
      if (esVariableDePaleta(nombre) && typeof valor === 'string') limpias[nombre] = valor;
    }
    return {
      variables: limpias,
      esquema: esquema === 'light' || esquema === 'dark' ? esquema : undefined,
      papel: typeof papel === 'boolean' ? papel : undefined
    };
  } catch {
    return null;
  }
}

function guardarPaleta(clave: string, datos: PaletaCacheada): void {
  try {
    almacen()?.setItem(
      CLAVE_PALETA,
      JSON.stringify({
        clave,
        variables: datos.variables,
        esquema: datos.esquema,
        papel: datos.papel
      })
    );
  } catch {
    // Cuota agotada o almacenamiento en solo lectura: no bloquea la interfaz.
  }
}

export function elSistemaPrefiereOscuro(): boolean {
  try {
    return globalThis.matchMedia?.('(prefers-color-scheme: dark)').matches ?? false;
  } catch {
    return false;
  }
}

function claveDePaleta(apariencia: Apariencia, oscuro: boolean): string {
  return [temaBase(apariencia, oscuro), apariencia.altoContraste].join('|');
}
