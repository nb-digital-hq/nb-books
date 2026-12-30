<!--
  @component
  Oír una voz. El mismo botón en todas: con su palabra, porque un triángulo suelto no
  dice que ahí se prueba la voz.
-->
<script lang="ts">
  import type { MuestraDeVoz } from '$lib/voz/muestra.svelte';

  import Icon from '../Icon.svelte';
  import Spinner from '../Spinner.svelte';

  interface Props {
    id: string;
    nombre: string;
    muestra: MuestraDeVoz;
    texto: (clave: string) => string;
    onclick: () => void;
    /** Lo que dice callado. De partida, «Oír». */
    etiqueta?: string;
  }

  let { id, nombre, muestra, texto, onclick, etiqueta }: Props = $props();

  const suya = $derived(muestra.suena === id);
  const preparando = $derived(suya && muestra.preparando);
</script>

<button
  type="button"
  class="nb-oir"
  aria-label={`${texto(suya ? 'locutorCallar' : 'locutorOir')} ${nombre}`}
  aria-pressed={suya}
  aria-busy={preparando}
  {onclick}
>
  {#if preparando}
    <Spinner etiqueta={texto('vozPreparando')} enLinea />
    {texto('vozPreparando')}
  {:else}
    <Icon nombre={suya ? 'pausa' : 'reproducir'} tamano={16} />
    {suya ? texto('vozCallar') : (etiqueta ?? texto('vozOir'))}
  {/if}
</button>

<style>
  .nb-oir {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--nb-space-2);
    min-width: 6rem;
    min-height: 2.5rem;
    padding: var(--nb-space-1) var(--nb-space-4);
    border: none;
    border-radius: var(--nb-radio-control);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-family: inherit;
    font-size: var(--nb-text-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .nb-oir[aria-pressed='true'] {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    /* El girador va sobre este fondo: con su color de siempre no se veía. */
    --nb-spinner-tinta: var(--m3c-on-primary);
  }
</style>
