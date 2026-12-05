<!-- La marca conserva los colores del SVG oficial en todos los temas de la suite. -->
<script lang="ts">
  import { asset } from '$app/paths';
  interface Props {
    tamano?: string | number;
    etiqueta?: string;
  }
  let { tamano = '4.5rem', etiqueta = 'NB Books' }: Props = $props();
  const medida = $derived(typeof tamano === 'number' ? `${tamano}px` : tamano);
</script>

<img
  class="nb-logo"
  src={asset('NB_Books.svg')}
  alt={etiqueta}
  draggable="false"
  style:--nb-logo-tamano={medida}
/>

<style>
  .nb-logo {
    display: block;
    flex: 0 0 auto;
    width: var(--nb-logo-tamano);
    height: var(--nb-logo-tamano);
  }
</style>
