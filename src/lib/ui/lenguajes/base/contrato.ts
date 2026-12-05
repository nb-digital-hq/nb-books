/**
 * Contrato canónico de lenguajes de diseño de la suite NB Digital.
 *
 * Independiente de marca y ortogonal a los 100 temas de `temas_suite.json`.
 */

/** Identificadores canónicos de los lenguajes visuales disponibles. */
export const DESIGN_STYLES = ['material', 'cupertino', 'fluent'] as const;

/** Lenguaje visual aplicado sobre `:root[data-style]`. */
export type DesignStyle = (typeof DESIGN_STYLES)[number];

/** Lenguaje predeterminado cuando no existe preferencia guardada o válida. */
export const DEFAULT_DESIGN_STYLE: DesignStyle = 'material';

/** Metadatos localizados sin referencias a marcas o empresas externas. */
export interface DesignStyleMeta {
  id: DesignStyle;
  labels: Record<'es' | 'en' | 'pt', string>;
  descriptions: Record<'es' | 'en' | 'pt', string>;
}

/** Catálogo ordenado de lenguajes visuales para selectores de Ajustes. */
export const DESIGN_STYLE_CATALOG: readonly DesignStyleMeta[] = [
  {
    id: 'material',
    labels: { es: 'Material', en: 'Material', pt: 'Material' },
    descriptions: {
      es: 'Píldoras, lienzo flotante y superficies tonales.',
      en: 'Pills, floating canvas, and tonal surfaces.',
      pt: 'Pílulas, tela flutuante e superfícies tonais.'
    }
  },
  {
    id: 'cupertino',
    labels: { es: 'Cupertino', en: 'Cupertino', pt: 'Cupertino' },
    descriptions: {
      es: 'Barra flotante, cápsulas suaves y tarjetas agrupadas.',
      en: 'Floating sidebar, soft capsules, and grouped cards.',
      pt: 'Barra flutuante, cápsulas suaves e cartões agrupados.'
    }
  },
  {
    id: 'fluent',
    labels: { es: 'Fluent', en: 'Fluent', pt: 'Fluent' },
    descriptions: {
      es: 'Fondo continuo, trazos rectos y barra de acento.',
      en: 'Seamless canvas, crisp lines, and accent indicator.',
      pt: 'Fundo contínuo, traços retos e barra de destaque.'
    }
  }
] as const;

/** Valida un valor arbitrario y devuelve un lenguaje permitido. */
export function parseDesignStyle(raw: unknown): DesignStyle {
  return typeof raw === 'string' && DESIGN_STYLES.includes(raw as DesignStyle)
    ? (raw as DesignStyle)
    : DEFAULT_DESIGN_STYLE;
}
