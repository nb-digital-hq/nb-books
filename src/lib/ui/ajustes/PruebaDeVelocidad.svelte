<!--
  @component
  Lo que dio la prueba de velocidad de un modelo en este equipo, y el botón que la
  repite. Se hace sola al instalarlo; no se vuelve a hacer si nadie lo pide.

  Contrato: docs/architecture/ai/local-models.md, sección 2.2.
-->
<script lang="ts">
  import type { SpeedTest } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { mensajeDeError } from '$lib/i18n/errores';

  import Button from '../Button.svelte';
  import Spinner from '../Spinner.svelte';

  interface Props {
    /** El modelo que se mide. */
    id: string;
    /** Para quien no ve a qué ficha pertenece el botón. */
    nombre: string;
    prueba: SpeedTest | null;
    /** Qué quiere decir lo medido, en una frase. */
    lectura: (valor: number) => string;
    texto: (clave: string) => string;
    /** La nueva, para que la guarde quien tiene la ficha. */
    alMedir: (prueba: SpeedTest) => void;
  }

  let { id, nombre, prueba, lectura, texto, alMedir }: Props = $props();

  let midiendo = $state(false);
  let fallo = $state<string | null>(null);

  const cuando = $derived(
    prueba
      ? new Intl.DateTimeFormat(idioma(), { dateStyle: 'medium', timeStyle: 'short' }).format(
          prueba.measuredAt
        )
      : ''
  );

  async function medir() {
    midiendo = true;
    fallo = null;
    try {
      const { runSpeedTest } = await import('$core/ipc/voz');
      alMedir(await runSpeedTest(id));
    } catch (e) {
      fallo = mensajeDeError(e);
    } finally {
      midiendo = false;
    }
  }
</script>

<div class="nb-prueba" role="group" aria-label={`${texto('velocidadTitulo')}: ${nombre}`}>
  <p class="nb-ayuda nb-prueba-dato" role="status">
    {#if midiendo}
      <Spinner etiqueta={texto('velocidadMidiendo')} enLinea />
      {texto('velocidadMidiendo')}
    {:else if prueba}
      <strong>{lectura(prueba.value)}</strong>
      {texto('velocidadMedida')}
      {cuando}.
      {#if !prueba.sameMachine}{texto('velocidadOtroEquipo')}{/if}
    {:else}
      {texto('velocidadSinMedir')}
    {/if}
  </p>
  <Button deshabilitado={midiendo} onclick={() => void medir()}>
    {texto(prueba ? 'velocidadRepetir' : 'velocidadHacer')}
  </Button>
  {#if fallo}<p class="nb-fallo" role="alert">{fallo}</p>{/if}
</div>

<style>
  .nb-prueba {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--nb-space-2) var(--nb-space-3);
  }

  .nb-prueba-dato {
    flex: 1 1 16rem;
  }

  .nb-fallo {
    flex-basis: 100%;
  }
</style>
