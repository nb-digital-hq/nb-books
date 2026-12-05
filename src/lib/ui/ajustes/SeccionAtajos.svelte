<script lang="ts">
  import { idioma, textos } from '$lib/i18n';
  import { ETIQUETAS_DE_COMANDOS } from '$lib/i18n/locales/comandos';
  import { COMANDOS, atajoLegible } from '../lector/comandos';
  import Seccion from '../vistas/Seccion.svelte';
  let { texto }: { texto: (clave: string) => string } = $props();
  const generales = [
    ['Ctrl+K', 'atajoBuscar'],
    ['F11', 'atajoPantalla'],
    ['Escape', 'atajoSalir']
  ] as const;
  const etiquetas = $derived(ETIQUETAS_DE_COMANDOS[idioma()]);
</script>

<Seccion titulo={texto('atajos')}>
  <dl class="nb-atajos">
    {#each generales as [tecla, etiqueta] (tecla)}
      <div>
        <dt><kbd>{tecla}</kbd></dt>
        <dd>{texto(etiqueta)}</dd>
      </div>
    {/each}
  </dl>
</Seccion>
<Seccion titulo={texto('atajosLector')}>
  <dl class="nb-atajos">
    {#each COMANDOS as comando (comando.id)}
      <div>
        <dt><kbd>{atajoLegible(comando.atajo, textos().teclas)}</kbd></dt>
        <dd>{etiquetas[comando.id]}</dd>
      </div>
    {/each}
  </dl>
</Seccion>

<style>
  .nb-atajos {
    margin: 0;
  }
  .nb-atajos div {
    display: grid;
    grid-template-columns: 9rem minmax(0, 1fr);
    gap: var(--nb-space-4);
    padding: var(--nb-space-2);
  }
  .nb-atajos dd {
    margin: 0;
  }
</style>
