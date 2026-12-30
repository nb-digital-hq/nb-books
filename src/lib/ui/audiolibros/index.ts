/**
 * Los audiolibros, en un solo trozo que se carga al entrar o al volver a escuchar.
 *
 * Contrato: ADR-013 (enmienda del 2026-12-28). Ver `../diferidos.ts`.
 */

export { audiolibro } from '$lib/voz/audiolibro.svelte';
export { default as AudiolibrosView } from './AudiolibrosView.svelte';
export { default as BarraAudiolibro } from './BarraAudiolibro.svelte';
